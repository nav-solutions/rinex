use crate::{
    prelude::{
        qc::{Merge, MergeError},
        Duration,
    },
    production::{
        FileDataSource, FileNumber, FileProdAttributes, FileProdV3Details, FileV2Duration,
    },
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

                /// Daily degrades Hourly
                if rhs.duration == FileDuration::Day || lhs.duration == FileDuration::Day {
                    lhs.duration = FileDuration::Day;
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

impl qc_traits::Merge for FileNumber {
    fn merge(&self, rhs: &Self) -> Result<Self, MergeError> {
        let mut s = self.clone();
        s.merge_mut(rhs)?;
        Ok(())
    }

    fn merge_mut(&mut self, rhs: &Self) -> Result<(), MergeError> {
        if self == Self::Undefined || rhs == Self::Undefined {
            self = Self::Undefined;
        } else {
        }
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
    /// - lower file number (in number) is preferred (=oldest file)
    /// - fastest data rate is kept
    /// - fastest sampling rate is kept
    /// - unknown data source corrupts any other option
    /// - receiver (hardware) data source superceeds any other
    fn merge_mut(&mut self, rhs: &Self) -> Result<(), MergeError> {
        // hardware source superceeds any other value
        if self.source == FileDataSource::Receiver || self.source == FileDataSource::Receiver {
            self.source = FileDataSource::Receiver;
        }

        // Unknown source corrupts any other value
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

    use crate::qc_traits::Merge;

    use hifitime::Unit;

    #[test]
    fn merge() {
        for (lhs_str, rhs_str, merged_str) in [(
            "ESBC00DNK_R_20201770000_01D_30S_MO.crx.gz",
            "ESBC00DNK_R_20201760000_01D_30S_MO.crx.gz",
            "ESBC00DNK_R_20201760000_01D_30S_MO.crx.gz",
        )] {
            let lhs = FileProdAttributes::from_str(lhs_str).unwrap_or_else(|e| {
                panic!("failed to parse attributes from '{}': {}", lhs_str, e);
            });

            let rhs = FileProdAttributes::from_str(rhs_str).unwrap_or_else(|e| {
                panic!("failed to parse attributes from '{}': {}", rhs_str, e);
            });

            // merge
            let merged = lhs.merge(&rhs).unwrap_or_else(|e| {
                panic!("failed to merge {:?} into {:?}", rhs, lhs);
            });

            // parse expectancy
            let expected = FileProdAttributes::from_str(merged_str).unwrap_or_else(|e| {
                panic!("failed to parse attributes from '{}': {}", merged_str, e);
            });

            // run test
            assert_eq!(merged, expected);
        }
    }

    #[test]
    fn merge_v3() {
        for (lhs, rhs, merged) in [(
            FileProdV3Details {
                hh: 0,
                mm: 0,
                country: "ABC".into(),
                rate: FileProdRate::Daily,
                source: FileDataSource::Receiver,
                sampling_interval: None,
                number: FileNumber::Duration(FileDuration::Day),
            },
            FileProdV3Details {
                hh: 0,
                mm: 0,
                country: "BCD".into(),
                source: FileDataSource::Receiver,
                rate: FileProdRate::Daily,
                sampling_interval: Some(FileSamplingInterval {
                    value: 30,
                    unit: Unit::Second,
                }),
                number: FileNumber::Duration(FileDuration::Hour(0)),
            },
            FileProdV3Details {
                hh: 0,
                mm: 0,
                country: "ABC".into(),
                rate: FileProdRate::Daily,
                source: FileDataSource::Receiver,
                sampling_interval: Some(FileSamplingInterval {
                    value: 30,
                    unit: Unit::Second,
                }),
                number: FileNumber::Duration(FileDuration::Day),
            },
        )] {
            let value = lhs
                .merge(&rhs)
                .unwrap_or_else(|e| panic!("failed to merge {:?} into {:?}: {}", rhs, lhs, e));

            assert_eq!(value, merged, "invalid merge output");
        }
    }
}
