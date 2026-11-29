use crate::{
    prelude::{
        qc::{Merge, MergeError},
        Duration,
    },
    production::{FileDataSource, FileProdAttributes, FileProdV3Details},
};

use super::merge_mut_option;

impl Merge for FileProdAttributes {
    /// Merge two [FileProdAttributes] together into a new [FileProdAttributes]
    fn merge(&self, rhs: &Self) -> Result<Self, MergeError> {
        let mut lhs = self.clone();
        lhs.merge_mut(rhs)?;
        Ok(lhs)
    }

    /// Merges proposed [FileProdAttributes] into mutable [FileProdAttributes]
    ///
    /// - (lhs) name is preserved
    /// - retains oldest production date & time
    /// - plain RINEX superceeds compressed CRINEX when that applies
    /// - format must match
    /// - V3 format superceeds V2 format
    fn merge_mut(&mut self, rhs: &Self) -> Result<(), MergeError> {
        // format must match correctly
        if self.format != rhs.format {
            return Err(MergeError::FileTypeMismatch);
        }

        if !rhs.crinex {
            // plain RINEX superceeds CRINEX (when that applies)
            self.crinex = false;
        }

        // merge V3 details when that applies
        merge_mut_option(&mut self.v3_details, &rhs.v3_details);

        if let Some(lhs) = &mut self.v3_details {
            if let Some(rhs) = &rhs.v3_details {
                lhs.merge_mut(rhs)?;

                // Data source is downgraded to "Unknown"
                // in case we wind up cross mixing data sources
                if lhs.source != rhs.source {
                    lhs.source = FileDataSource::Unknown;
                }
            }
        }

        // retain oldest year of production
        if rhs.year < self.year {
            self.year = rhs.year;
            // adapt DOY accordingly
            self.doy = rhs.doy;

            // adapt HH:MM in V3 accordingly, when that applies
            if let Some(lhs) = &mut self.v3_details {
                if let Some(rhs) = &rhs.v3_details {}
            }
        }

        Ok(())
    }
}

impl Merge for FileProdV3Details {
    fn merge(&self, rhs: &Self) -> Result<Self, MergeError> {
        let mut lhs = self.clone();
        lhs.merge_mut(rhs)?;
        Ok(lhs)
    }

    /// Merges provided [FileProdV3Details] into mutable [Self].
    ///
    /// - country code is preserved
    /// - lower file number (in batch) is preferred (=oldest file)
    /// - fastest data rate is kept
    /// - fastest sampling rate is kept
    /// - unknown data source corrupts any other option
    /// - receiver (hardware) data source superceeds any other
    fn merge_mut(&mut self, rhs: &Self) -> Result<(), MergeError> {
        // hardware source superceeds any other
        if self.source == FileDataSource::Receiver || self.source == FileDataSource::Receiver {
            self.source = FileDataSource::Receiver;
        }

        // Unknown source corrupts any other
        if self.source == FileDataSource::Unknown || rhs.source == FileDataSource::Unknown {
            self.source = FileDataSource::Unknown;
        }

        // lowest prod rate is kept
        if Into::<Duration>::into(rhs.rate) < Into::<Duration>::into(self.rate) {
            self.rate = rhs.rate;
        }

        merge_mut_option(&mut self.sampling_interval, &rhs.sampling_interval);

        // fastest sampling rate is kept
        if let Some(lhs) = &mut self.sampling_interval {
            if let Some(rhs) = &rhs.sampling_interval {
                if Into::<Duration>::into(*rhs) < Into::<Duration>::into(*lhs) {
                    *lhs = *rhs;
                }
            }
        }

        Ok(())
    }
}

#[cfg(test)]
mod test {

    use std::str::FromStr;

    use crate::production::{
        FileDataSource, FileProdAttributes, FileProdRate, FileProdV3Details, FileSamplingInterval,
    };

    #[test]
    fn merge() {
        for (lhs_str, rhs_str, merged_str) in [(
            "ESBC00DNK_R_20201770000_01D_30S_MO.crx.gz",
            "ESBC00DNK_R_20201760000_01D_30S_MO.crx.gz",
            "ESBC00DNK_R_20201760000_01D_30S_MO.crx.gz",
        )] {
            let lhs = FileProdAttributes::from_str(lhs_str).unwrap_or_else(|e| {
                panic!("failed to parse attributes from '{}': e", lhs_str, e);
            });

            let rhs = FileProdAttributes::from_str(rhs_str).unwrap_or_else(|e| {
                panic!("failed to parse attributes from '{}': e", rhs_str, e);
            });

            // merge
            let merged = lhs.merge(&rhs);

            // parse expectancy
            let expected = FileProdAttributes::from_str(merged_str).unwrap_or_else(|e| {
                panic!("failed to parse attributes from '{}': e", merged_str, e);
            });

            // run test
            assert_eq!(merged, expected);
        }
    }

    #[test]
    fn merge_v3() {
        for (lhs, rhs, merged) in [
            FileProdV3Details {
                country: "ABC".to_string(),
                batch: 1,
                source: FileDataSource::Receiver,
                rate: FileProdRate::Daily,
                hh: 0,
                mm: 0,
                sampling_interval: None,
            },
            FileProdV3Details {
                country: "BCD".to_string(),
                batch: 0,
                source: FileDataSource::Receiver,
                rate: FileProdRate::Daily,
                hh: 0,
                mm: 0,
                sampling_interval: Some(FileSamplingInterval {
                    value: 30.0,
                    unit: Unit::Second,
                }),
            },
            FileProdV3Details {
                country: "ABC".to_string(),
                batch: 0,
                source: FileDataSource::Receiver,
                rate: FileProdRate::Daily,
                hh: 0,
                mm: 0,
                sampling_interval: Some(FileSamplingInterval {
                    value: 30.0,
                    unit: Unit::Second,
                }),
            },
        ] {
            assert_eq!(lhs.merge(&rhs), merged, "invalid merge output");
        }
    }
}
