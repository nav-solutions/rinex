//! V3 (longer) file names allow to describe production context more accurately.

mod country;
mod interval;
mod rate;
mod sequence;
mod source;

pub use country::FileProdCountryCode;
pub use interval::FileSamplingInterval;
pub use rate::FileProdRate;
pub use source::FileDataSource;

/// Production details described by longer file names,
/// attached to every V3+ file that follow the naming conventions,
/// or used to compose a standardized V3 file name when originally
/// arriving from V2.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct FileProdV3Details {
    /// 3 letter Country Code
    pub country: FileProdCountryCode,

    /// Number incremeted when this file is part of a sequence (file batch).
    /// Defaults to 0 (first file in sequence).
    pub number: u8,

    /// [FileDataSource] describes the origin of the data points.
    pub source: FileDataSource,

    /// [FileProdRate] gives information about (RINEX collector) production rate
    pub rate: FileProdRate,

    /// [FileSamplingInterval] defines the symbol rate in all observation
    /// files, and remains undefined for Navigation files which don't have a symbol rate.
    pub sampling_interval: Option<FileSamplingInterval>,

    /// Hour (during production day) of first symbol (for sampled files) or first navigation frame
    /// for Navigation files (always defined).
    pub hh: u8,

    /// Minutes (during first production hours)
    /// of first symbol (for sampled files) or first navigation frame
    /// for Navigation files (always defined).
    pub mm: u8,
}

#[cfg(test)]
mod test {
    use crate::production::{
        FileDataSource, FileProdAttributes, FileProdRate, FileSamplingInterval,
    };

    use super::FileProdV3Details;

    use hifitime::Unit;
    use std::str::FromStr;

    #[test]
    fn obs_crinex_parsing() {
        for (filename, station, year, doy, detail) in [
            (
                "ACOR00ESP_R_20213550000_01D_30S_MO.crx",
                "ACOR",
                2021,
                355,
                FileProdV3Details {
                    country: "ESP".to_string(),
                    number: 0,
                    source: FileDataSource::Receiver,
                    rate: FileProdRate::Daily,
                    hh: 0,
                    mm: 0,
                    sampling_interval: Some(FileSamplingInterval {
                        value: 30,
                        unit: Unit::Second,
                    }),
                },
            ),
            (
                "KMS300DNK_R_20221591000_01H_30S_MO.crx",
                "KMS3",
                2022,
                159,
                FileProdV3Details {
                    country: "DNK".to_string(),
                    number: 0,
                    source: FileDataSource::Receiver,
                    rate: FileProdRate::Hourly,
                    hh: 10,
                    mm: 0,
                    sampling_interval: Some(FileSamplingInterval {
                        value: 30,
                        unit: Unit::Second,
                    }),
                },
            ),
            (
                "AMEL00NLD_R_20210010000_01D_MN.rnx",
                "AMEL",
                2021,
                1,
                DetailedProductionAttributes {
                    country: "NLD".to_string(),
                    batch: 0,
                    source: FileDataSource::Receiver,
                    hh: 0,
                    mm: 0,
                    rate: FileProdRate::Daily,
                    sampling_interval: None,
                },
            ),
            (
                "ESBC00DNK_R_20201770000_01D_30S_MO.crx.gz",
                "ESBC",
                2020,
                177,
                DetailedProductionAttributes {
                    country: "DNK".to_string(),
                    batch: 0,
                    source: FileDataSource::Receiver,
                    rate: FileProdRate::Daily,
                    hh: 0,
                    mm: 0,
                    sampling_interval: Some(FileSamplingInterval {
                        value: 30,
                        unit: Unit::Second,
                    }),
                },
            ),
            (
                "MOJN00DNK_R_20201770000_01D_30S_MO.crx.gz",
                "MOJN",
                2020,
                177,
                DetailedProductionAttributes {
                    country: "DNK".to_string(),
                    batch: 0,
                    source: FileDataSource::Receiver,
                    rate: FileProdRate::Daily,
                    hh: 0,
                    mm: 0,
                    sampling_interval: Some(FileSamplingInterval {
                        value: 30,
                        unit: Unit::Second,
                    }),
                },
            ),
            (
                "ESBC00DNK_R_20201772223_01D_30S_MO.crx.gz",
                "ESBC",
                2020,
                177,
                DetailedProductionAttributes {
                    country: "DNK".to_string(),
                    batch: 0,
                    source: FileDataSource::Receiver,
                    rate: FileProdRate::Daily,
                    hh: 22,
                    mm: 23,
                    sampling_interval: Some(FileSamplingInterval {
                        value: 30,
                        unit: Unit::Second,
                    }),
                },
            ),
            (
                "ESBC01DNK_R_20201772223_01D_30S_MO.crx.gz",
                "ESBC",
                2020,
                177,
                DetailedProductionAttributes {
                    country: "DNK".to_string(),
                    batch: 1,
                    source: FileDataSource::Receiver,
                    rate: FileProdRate::Daily,
                    hh: 22,
                    mm: 23,
                    sampling_interval: Some(FileSamplingInterval {
                        value: 30,
                        unit: Unit::Second,
                    }),
                },
            ),
            (
                "ESBC04DNK_R_20201772223_01D_30S_MO.crx.gz",
                "ESBC",
                2020,
                177,
                DetailedProductionAttributes {
                    country: "DNK".to_string(),
                    batch: 4,
                    source: FileDataSource::Receiver,
                    rate: FileProdRate::Daily,
                    hh: 22,
                    mm: 23,
                    sampling_interval: Some(FileSamplingInterval {
                        value: 30,
                        unit: Unit::Second,
                    }),
                },
            ),
        ] {
            println!("Testing RINEX filename \"{}\"", filename);
            let attrs = ProductionAttributes::from_str(filename).unwrap();
            assert_eq!(attrs.name, name);
            assert_eq!(attrs.year, year);
            assert_eq!(attrs.doy, doy);
            assert_eq!(attrs.v3_details, Some(detail));
        }
    }

    #[test]
    fn parsing() {
        for (filename, name, year, doy, detail) in [
            (
                "ACOR00ESP_R_20213550000_01D_30S_MO.crx",
                "ACOR",
                2021,
                355,
                DetailedProductionAttributes {
                    hh: 0,
                    mm: 0,
                    batch: 0,
                    country: "ESP".to_string(),
                    rate: FileProdRate::Daily,
                    source: FileDataSource::Receiver,
                    sampling_interval: Some(FileSamplingInterval {
                        value: 30,
                        unit: Unit::Second,
                    }),
                },
            ),
            (
                "KMS300DNK_R_20221591000_01H_30S_MO.crx",
                "KMS3",
                2022,
                159,
                DetailedProductionAttributes {
                    mm: 0,
                    hh: 10,
                    batch: 0,
                    country: "DNK".to_string(),
                    rate: FileProdRate::Hourly,
                    source: FileDataSource::Receiver,
                    sampling_interval: Some(FileSamplingInterval {
                        value: 30,
                        unit: Unit::Second,
                    }),
                },
            ),
            (
                "AMEL00NLD_R_20210010000_01D_MN.rnx",
                "AMEL",
                2021,
                1,
                DetailedProductionAttributes {
                    hh: 0,
                    mm: 0,
                    batch: 0,
                    country: "NLD".to_string(),
                    rate: FileProdRate::Daily,
                    sampling_interval: None,
                    source: FileDataSource::Receiver,
                },
            ),
            (
                "ESBC00DNK_R_20201770000_01D_30S_MO.crx.gz",
                "ESBC",
                2020,
                177,
                DetailedProductionAttributes {
                    hh: 0,
                    mm: 0,
                    batch: 0,
                    country: "DNK".to_string(),
                    rate: FileProdRate::Daily,
                    source: FileDataSource::Receiver,
                    sampling_interval: Some(FileSamplingInterval {
                        value: 30,
                        unit: Unit::Second,
                    }),
                },
            ),
            (
                "MOJN00DNK_R_20201770000_01D_30S_MO.crx.gz",
                "MOJN",
                2020,
                177,
                DetailedProductionAttributes {
                    hh: 0,
                    mm: 0,
                    batch: 0,
                    country: "DNK".to_string(),
                    rate: FileProdRate::Daily,
                    source: FileDataSource::Receiver,
                    sampling_interval: Some(FileSamplingInterval {
                        value: 30,
                        unit: Unit::Second,
                    }),
                },
            ),
            (
                "ESBC00DNK_R_20201772223_01D_30S_MO.crx.gz",
                "ESBC",
                2020,
                177,
                DetailedProductionAttributes {
                    hh: 22,
                    mm: 23,
                    batch: 0,
                    country: "DNK".to_string(),
                    rate: FileProdRate::Daily,
                    source: FileDataSource::Receiver,
                    sampling_interval: Some(FileSamplingInterval {
                        value: 30,
                        unit: Unit::Second,
                    }),
                },
            ),
            (
                "ESBC01DNK_R_20201772223_01D_30S_MO.crx.gz",
                "ESBC",
                2020,
                177,
                DetailedProductionAttributes {
                    hh: 22,
                    mm: 23,
                    batch: 1,
                    rate: FileProdRate::Daily,
                    country: "DNK".to_string(),
                    source: FileDataSource::Receiver,
                    sampling_interval: Some(FileSamplingInterval {
                        value: 30,
                        unit: Unit::Second,
                    }),
                },
            ),
            (
                "ESBC04DNK_R_20201772223_01D_30S_MO.crx.gz",
                "ESBC",
                2020,
                177,
                DetailedProductionAttributes {
                    hh: 22,
                    mm: 23,
                    batch: 4,
                    country: "DNK".to_string(),
                    rate: FileProdRate::Daily,
                    source: FileDataSource::Receiver,
                    sampling_interval: Some(FileSamplingInterval {
                        value: 30,
                        unit: Unit::Second,
                    }),
                },
            ),
        ] {
            println!("Testing RINEX filename \"{}\"", filename);
            let attrs = ProductionAttributes::from_str(filename).unwrap();
            assert_eq!(attrs.name, name);
            assert_eq!(attrs.year, year);
            assert_eq!(attrs.doy, doy);
            assert_eq!(attrs.v3_details, Some(detail));
        }
    }
}
