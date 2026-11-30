//! File production infrastructure.
//!
//! Provides helpers to store the information transported by the
//! file name itself, when arriving from files that follow the naming convention,
//! or helper functions to generate files that follow the conventions,
//! possibly even when arriving from files that originally did not.
use thiserror::Error;

use std::{ops::Deref, str::FromStr};

use crate::prelude::RinexType;

mod duration;
mod postponing;
mod snapshot;
mod v3;

pub use duration::{FileNumber, FileV2Duration};
pub use postponing::Postponing;
pub use snapshot::SnapshotMode;
pub use v3::*;

/// File Production [Error]s
#[derive(Error, Debug)]
pub enum Error {
    #[error("filename does not follow naming conventions")]
    NonStandardFileName,

    #[error("unknown RINEX format")]
    UnknownFileType,

    /// When parsing V2 short file names,
    /// last char of the filename (before extension),
    /// must be '0' or 'a', 'b', ... 'z' single ASCII.
    /// Digits (other than zero) are not allowed.
    #[error("invalid day subdivision")]
    FileDurationAlphabetic,

    /// When parsing V2 short file names,
    /// last char of the filename (before extension),
    /// Only '0' or 'a', 'b', ... 'x' single ASCII.
    /// Only 'a'..'x' tolerated in ASCII case.
    #[error("not a valid day subdivision")]
    FileDurationDaySubdivision,

    #[error("invalid sampling interval (3 ascii expected)")]
    SamplingIntervalLen,

    #[error("invalid sampling interval digits (02U)")]
    SamplingIntervalDigits,

    /// SSSXX_YYYYDOY...
    /// DOY are not digits
    #[error("invalid day of year digits")]
    DayofYearDigits,

    /// SSSXX_YYYYDOYHH...
    /// HH are not digits
    #[error("invalid daily hour digits")]
    DailyHoursDigits,

    /// SSSXX_YYYYDOYHHMM...
    /// MM are not digits
    #[error("invalid daily minutes digits")]
    DailyMinutesDigits,

    #[error("invalid sampling interval termination (02U=unit)")]
    SamplingIntervalUnit,

    #[error("invalid file prod rate")]
    ProductionRate,

    #[error("invalid country code length: expecting 3 letters")]
    CountryCodeLen,

    #[error("invalid country code: expecting alphabetic letters")]
    CountryCodeAlphabetic,
}

/// [FileProdAttributes] allows to store
/// information transported by the file name itself,
/// for files that following the standard conventions.
/// It also allows to generate or help generatel file names that follow
/// the standard name conventions for users interetesd in file generation,
/// possibly even when arriving from files that originally did not.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct FileProdAttributes {
    /// Readable name that serves different purposes depending
    /// on the context.
    ///
    /// - This is the station, GNSS receiver or Marker name for
    /// standardized Observation RINEX files.
    /// - It is the station or marker name for standardized Navigation
    /// RINEX files.
    /// - It is the name of the local clock or agency
    /// for standardized Clock RINEX files.
    pub name: String,

    /// Year of production
    pub year: u32,

    /// Production Day of Year (DOY)
    pub doy: u32,

    /// File number
    pub number: FileNumber,

    /// CRINEX is true when arriving from compressed observation files.
    /// When arriving from non-compressed files and dumping to crinex files
    /// (RNX2CRNX) we update this value conveniently.
    /// This value is private to avoid decoherence when using the RNX2CRX
    /// or CRX2RNX operations.
    pub(crate) crinex: bool,

    /// File format as [RinexType].
    /// When parsing we do not deduce the parsing logic from that.
    /// Which allows to parse files that do not follow the naming conventions,
    /// and we will patch this value to avoid a coherence problem
    /// and propose convenient helpers to the user.
    /// It is impossible to convert one RINEX format to the other,
    /// so it is illegal to make this value public.
    pub(crate) format: RinexType,

    /// Production details permitted by V3 (long) file names,
    /// for example production country code.
    /// This structure is defined when we arrive from a V3 (long) file name,
    /// or when user wants to compose a V3/longer file name.
    /// Whether it is zeroed or properly defined depends on the use case
    /// and current context.
    pub v3_details: Option<FileProdV3Details>,
}

impl FileProdAttributes {
    /// Compose or augment current [FileProdAttributes] with
    /// V3 [FileProdV3Details]. When arriving from V2 file names,
    /// this implcitly means you want to transition to V3 (longer) file names.
    pub fn with_v3_details(&self, details: FileProdV3Details) -> Self {
        let mut s = self.clone();
        s.v3_details = Some(details);
        s
    }

    /// Parses [Self] from readable file name.
    /// In the parsing workflow, this is used when arriving from
    /// local files named with a V2-like format.
    ///
    /// Past century < J2000 files will incorrectly be interpreted
    pub fn from_v2_short_filename(filename: &str) -> Result<Self, Error> {
        let filename = filename.trim().to_uppercase();

        if filename.len() < 12 {
            // total name length
            return Err(Error::NonStandardFileName);
        }

        let duration = FileV2Duration::from_str(&filename[7..8])?;

        if !filename[8..9].eq(".") {
            // name length + extension length
            return Err(Error::NonStandardFileName);
        }

        let mut year = filename[9..11]
            .parse::<u32>()
            .map_err(|_| Error::NonStandardFileName)?;

        // will not work for past century
        // the parser will patch it when arriving from a local file
        year += 2000;

        let rtype = &filename[11..12];

        let format = match rtype {
            "N" | "G" => RinexType::NavigationData,
            "M" => RinexType::NavigationData,
            "O" | "D" => RinexType::ObservationData,
            _ => {
                return Err(Error::UnknownFileType);
            },
        };

        Ok(Self {
            format,
            year: year,
            v3_details: None,
            crinex: filename.ends_with('D'),
            name: filename[..4].to_string(),
            number: FileNumber::Duration(duration),
            doy: {
                filename[4..7]
                    .parse::<u32>()
                    .map_err(|_| Error::NonStandardFileName)?
            },
        })
    }

    /// Parses [Self] from readable file name.
    /// In the parsing workflow, this is used when arriving from
    /// local files named with a V3-like format.
    pub fn from_v3_long_filename(filename: &str) -> Result<Self, Error> {
        let filename = filename.to_uppercase();

        let offset = filename.find('.').unwrap_or(0);

        if offset < 30 {
            return Err(Error::NonStandardFileName);
        };

        let year = filename[12..16]
            .parse::<u32>()
            .map_err(|_| Error::NonStandardFileName)?;

        let batch = filename[5..6]
            .parse::<u8>()
            .map_err(|_| Error::NonStandardFileName)?;

        // determine type of RINEX first
        // because it determines how to parse the "name" field
        let format = match &filename[offset - 2..offset] {
            "MM" => RinexType::MeteoData,
            "MO" => RinexType::ObservationData,
            "MN" => RinexType::NavigationData,
            _ => {
                return Err(Error::UnknownFileType);
            },
        };

        let doy = filename[16..19]
            .parse::<u32>()
            .map_err(|_| Error::DayofYearDigits)?;

        let hh = filename[19..21]
            .parse::<u8>()
            .map_err(|_| Error::DailyHoursDigits)?;

        let mm = filename[21..23]
            .parse::<u8>()
            .map_err(|_| Error::DailyMinutesDigits)?;

        let sampling_interval = if format != RinexType::NavigationData {
            // sampling rate is expected
            Some(FileSamplingInterval::from_str(&filename[15..17])?)
        } else {
            None
        };

        Ok(Self {
            doy,
            year,
            format,
            number: FileNumber::BatchV3(batch),
            crinex: filename.contains(".CRX"),
            name: filename[..3].to_string(),
            v3_details: Some(FileProdV3Details {
                hh,
                mm,
                sampling_interval,
                rate: FileProdRate::from_str(&filename[24..27])?,
                country: FileProdCountryCode::new(&filename[6..9])?,
                source: FileDataSource::from_str(&filename[10..11])?,
            }),
        })
    }
}

impl std::str::FromStr for FileProdAttributes {
    type Err = Error;

    /// Parses [FileProdAttributes] from readable string.
    /// This is used when arriving from a local file, to identify
    /// information transported by file name itself.
    ///
    /// This method is case insensitive and latches upper case ASCII only.
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        if value.len() < 13 {
            Self::from_v2_short_filename(value)
        } else {
            Self::from_v3_long_filename(value)
        }
    }
}

impl std::fmt::Display for FileProdAttributes {
    /// Formats [FileProdAttributes] following standard naming conventions.
    /// Automatically adapts to either V2 (shorter) or V3 (longer) use cases,
    /// generating possibly longer results.
    /// This method only generates _upper case_ ASCII.
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match &self.v3_details {
            Some(details) => {
                // file extension is defined by the RINEX format.
                // For example ".rnx"
                let ext = if self.crinex { "crx" } else { "rnx" };

                let fmt = match self.format {
                    RinexType::MeteoData => "MM",
                    RinexType::ClockData => "CLK",
                    RinexType::ObservationData => "MO",
                    RinexType::NavigationData => "MN",
                    // TODO moved to separete crate
                    RinexType::AntennaData => "AT",
                };

                // formatting case depends on the definition of a sampling rate or not.
                // Which does not exist for NAVIGATION files.
                match details.sampling_interval {
                    Some(interval) => {
                        write!(
                            f,
                            "{}{:02}{}_{}_{:04}{:03}{}{}_{}_{}_{}.{}",
                            self.name,
                            details.number % 99,
                            details.country.deref(),
                            details.source,
                            self.year,
                            self.doy,
                            details.hh,
                            details.mm,
                            details.rate,
                            interval,
                            fmt,
                            ext,
                        )
                    },
                    _ => {
                        write!(
                            f,
                            "{}{:02}{}_{}_{:04}{:03}{}{}_{}_{}.{}",
                            self.name,
                            details.number % 99,
                            details.country.deref(),
                            details.source,
                            self.year,
                            self.doy,
                            details.hh,
                            details.mm,
                            details.rate,
                            fmt,
                            ext,
                        )
                    },
                }
            },
            _ => {
                // reformats to two digits correctly,
                // which is actually not needed when arriving from V2 files that do
                // not follow the naming conventions.
                let mut year = self.year;

                if year >= 2000 {
                    year -= 2000;
                } else {
                    year -= 1900;
                }

                write!(f, "{}{:03}0.{}O", self.name, self.doy, year)
            },
        }
    }
}

#[cfg(test)]
mod test {
    use crate::{
        prelude::RinexType,
        production::{
            FileDataSource, FileProdAttributes, FileProdRate, FileProdV3Details,
            FileSamplingInterval,
        },
    };

    use hifitime::Unit;
    use std::str::FromStr;

    use log::debug;

    #[test]
    fn parsing_short_obs() {
        for (filename, name, year, doy, crinex) in [
            ("AJAC3550.21O", "AJAC", 2021, 355, false),
            ("KOSG0010.15O", "KOSG", 2015, 1, false),
            ("rovn0010.21o", "ROVN", 2021, 1, false),
            ("barq071q.19o", "BARQ", 2019, 71, false),
            ("VLNS0010.22D", "VLNS", 2022, 1, false),
        ] {
            debug!("Parsing short name: '{}'", filename);

            let attrs = FileProdAttributes::from_str(filename).unwrap();

            assert!(!attrs.crinex);
            assert_eq!(attrs.name, name);
            assert_eq!(attrs.year, year);
            assert_eq!(attrs.doy, doy);
            assert_eq!(attrs.crinex, crinex);
            assert!(
                attrs.v3_details.is_none(),
                "should not be defined for V2 files"
            );

            assert_eq!(attrs.to_string(), filename.to_uppercase());
        }
    }

    #[test]
    fn parsing_short_crinex() {
        for (filename, name, year, doy, crinex) in [
            ("AJAC3550.21D", "AJAC", 2021, 355, true),
            ("VLNS0010.22D", "VLNS", 2022, 1, false),
        ] {
            debug!("Parsing short name: '{}'", filename);
            let attrs = FileProdAttributes::from_str(filename).unwrap();
            assert!(attrs.crinex);
            assert_eq!(attrs.name, name);
            assert_eq!(attrs.year, year);
            assert_eq!(attrs.doy, doy);
            assert_eq!(attrs.crinex, crinex);
            assert!(
                attrs.v3_details.is_none(),
                "should not be defined for V2 files"
            );
        }
    }

    #[test]
    fn parsing_long_obs() {
        for (filename, name, year, doy, detail) in [
            (
                "ACOR00ESP_R_20213550000_01D_30S_MO.rnx",
                "ACOR",
                2021,
                355,
                FileProdV3Details {
                    country: "ESP".into(),
                    hh: 0,
                    mm: 0,
                    number: 0,
                    rate: FileProdRate::Daily,
                    source: FileDataSource::Receiver,
                    sampling_interval: Some(FileSamplingInterval {
                        value: 30,
                        unit: Unit::Second,
                    }),
                },
            ),
            (
                "ESBC50DNK_R_20201772223_01Y_30S_MO.rnx.gz",
                "ESBC",
                2020,
                177,
                FileProdV3Details {
                    number: 0,
                    country: "DNK".into(),
                    source: FileDataSource::Receiver,
                    rate: FileProdRate::Yearly,
                    hh: 22,
                    mm: 23,
                    sampling_interval: Some(FileSamplingInterval {
                        value: 30,
                        unit: Unit::Second,
                    }),
                },
            ),
        ] {
            debug!("Parsing filename \"{}\"", filename);
            let attrs = FileProdAttributes::from_str(filename).unwrap();
            assert_eq!(attrs.name, name);
            assert_eq!(attrs.year, year);
            assert_eq!(attrs.doy, doy);
            assert_eq!(attrs.v3_details, Some(detail));
        }
    }

    #[test]
    fn parsing_long_crinex() {
        for (filename, name, year, doy, detail) in [
            (
                "KMS301DNK_R_20221591000_01H_30S_MO.crx",
                "KMS3",
                2022,
                159,
                FileProdV3Details {
                    hh: 10,
                    mm: 0,
                    number: 1,
                    country: "DNK".into(),
                    source: FileDataSource::Receiver,
                    rate: FileProdRate::Daily,
                    sampling_interval: Some(FileSamplingInterval {
                        value: 30,
                        unit: Unit::Second,
                    }),
                },
            ),
            (
                "ACOR02ESP_R_20213550000_01D_30S_MO.crx",
                "ACOR",
                2021,
                355,
                FileProdV3Details {
                    hh: 0,
                    mm: 0,
                    number: 2,
                    country: "ESP".into(),
                    source: FileDataSource::Receiver,
                    rate: FileProdRate::Daily,
                    sampling_interval: Some(FileSamplingInterval {
                        value: 30,
                        unit: Unit::Second,
                    }),
                },
            ),
            (
                "ESBC04DNK_R_20201770000_01D_30S_MO.crx.gz",
                "ESBC",
                2020,
                177,
                FileProdV3Details {
                    hh: 0,
                    mm: 0,
                    number: 0,
                    country: "DNK".into(),
                    rate: FileProdRate::Daily,
                    source: FileDataSource::Receiver,
                    sampling_interval: Some(FileSamplingInterval {
                        value: 30,
                        unit: Unit::Second,
                    }),
                },
            ),
            (
                "MOJN40DNK_R_20201770000_01D_30S_MO.crx.gz",
                "MOJN",
                2020,
                177,
                FileProdV3Details {
                    hh: 0,
                    mm: 0,
                    number: 40,
                    country: "DNK".into(),
                    rate: FileProdRate::Daily,
                    source: FileDataSource::Receiver,
                    sampling_interval: Some(FileSamplingInterval {
                        value: 30,
                        unit: Unit::Second,
                    }),
                },
            ),
        ] {
            debug!("Parsing filename \"{}\"", filename);

            let attrs = FileProdAttributes::from_str(filename).unwrap();

            assert!(attrs.crinex);
            assert_eq!(attrs.name, name);
            assert_eq!(attrs.year, year);
            assert_eq!(attrs.doy, doy);
            assert_eq!(attrs.v3_details, Some(detail));
        }
    }

    #[test]
    fn parsing_long_nav() {
        for (filename, name, year, doy, detail) in [
            (
                "AMEL00NLD_R_20210010000_01D_MN.rnx",
                "AMEL",
                2021,
                1,
                FileProdV3Details {
                    hh: 0,
                    mm: 0,
                    number: 20,
                    country: "NLD".into(),
                    source: FileDataSource::Receiver,
                    rate: FileProdRate::Daily,
                    sampling_interval: None,
                },
            ),
            (
                "AMEL20NLD_R_20210010000_01D_MN.rnx",
                "AMEL",
                2021,
                1,
                FileProdV3Details {
                    hh: 0,
                    mm: 0,
                    number: 20,
                    country: "NLD".into(),
                    source: FileDataSource::Receiver,
                    rate: FileProdRate::Daily,
                    sampling_interval: None,
                },
            ),
        ] {
            debug!("parsing name '{}'", filename);
            let attrs = FileProdAttributes::from_str(filename).unwrap();
            assert_eq!(attrs.name, name);
            assert_eq!(attrs.year, year);
            assert_eq!(attrs.doy, doy);
            assert!(!attrs.crinex);
            assert_eq!(attrs.v3_details, Some(detail));
        }
    }

    #[test]
    fn parsing_long_meteo() {
        for (filename, name, year, doy, detail) in [
            (
                "POTS00DEU_R_20232540000_01D_05M_MM.rnx.gz",
                "POTS00",
                2023,
                254,
                FileProdV3Details {
                    country: "DEU".into(),
                    hh: 0,
                    mm: 0,
                    number: 0,
                    rate: FileProdRate::Daily,
                    source: FileDataSource::Receiver,
                    sampling_interval: Some(FileSamplingInterval {
                        value: 5,
                        unit: Unit::Minute,
                    }),
                },
            ),
            (
                "ESBC00DNK_S_20201772344_01H_15M_MN.rnx.gz",
                "ESBC00",
                2020,
                177,
                FileProdV3Details {
                    country: "DEU".into(),
                    hh: 23,
                    mm: 44,
                    number: 0,
                    rate: FileProdRate::Hourly,
                    source: FileDataSource::Stream,
                    sampling_interval: Some(FileSamplingInterval {
                        value: 5,
                        unit: Unit::Minute,
                    }),
                },
            ),
        ] {
            debug!("Parsing filename \"{}\"", filename);
            let attrs = FileProdAttributes::from_str(filename).unwrap();
            assert_eq!(attrs.name, name);
            assert_eq!(attrs.year, year);
            assert_eq!(attrs.doy, doy);
            assert_eq!(attrs.crinex, false);
            assert_eq!(attrs.format, RinexType::MeteoData);
            assert_eq!(attrs.v3_details, Some(detail));
        }
    }
}
