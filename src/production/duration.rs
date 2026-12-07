//! File duration number
use crate::production::Error;

use hifitime::{Duration, Unit};

#[cfg(feature = "serde")]
use serde::Serialize;

/// 1 (V2) or 2 (V3) number describing either total
/// file duration of file batch serie.
#[derive(Clone, Default, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize))]
pub enum FileNumber {
    #[default]
    Undefined,

    /// Single ASCII to describe which hour during that day
    /// or a complete day (24h file)
    Duration(FileV2Duration),

    /// V3: Up to 2 digit number.
    /// 00 when this file is unique.
    /// xx when this file is part of a file serie.
    BatchV3(u8),
}

impl Into<u8> for FileNumber {
    fn into(self) -> u8 {
        match self {
            Self::Undefined => 0,
            Self::BatchV3(value) => value,
            Self::Duration(value) => match value {
                FileV2Duration::Hour(value) => value,
                FileV2Duration::Day => 0,
            },
        }
    }
}

/// [FileV2Duration] describes the total duration covered by this RINEX file.
#[derive(Clone, Debug, Default, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize))]
pub enum FileV2Duration {
    /// This file represents a specific time frame of that day.
    /// 0 means midnight to midnight +1h.
    /// 10 means midnight past 10h to +11h.
    /// And so forth.
    Hour(u8),

    /// This file represents an entire day, 24h duration is epxected.
    /// Number of samples depends on sample rate & file format.
    #[default]
    Day,
}

impl std::str::FromStr for FileV2Duration {
    type Err = Error;
    fn from_str(content: &str) -> Result<Self, Self::Err> {
        let chars = content.chars().nth(0).unwrap();

        // "0" means entire day
        if chars == '0' {
            Ok(Self::Day)
        } else {
            if chars.is_ascii_alphabetic() {
                let value = chars as u32 - 97;
                if value < 24 {
                    Ok(Self::Hour(value as u8))
                } else {
                    Err(Error::FileDurationDaySubdivision)
                }
            } else {
                Err(Error::FileDurationAlphabetic)
            }
        }
    }
}

impl Into<Duration> for FileV2Duration {
    fn into(self) -> Duration {
        match self {
            Self::Day => 24.0 * Unit::Hour,
            Self::Hour(_) => 1.0 * Unit::Hour,
        }
    }
}

impl std::fmt::Display for FileV2Duration {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            Self::Day => write!(f, "0"),
            Self::Hour(value) => {
                let value = (*value as u8) % 97;
                let c = char::from_u32(value as u32).unwrap_or('0');
                write!(f, "{}", c)
            },
        }
    }
}

#[cfg(test)]
mod test {
    use super::FileV2Duration;
    use hifitime::{Duration, Unit};
    use std::str::FromStr;

    #[test]
    fn parsing() {
        for (desc, expected, hours) in [
            ("a", FileV2Duration::Hour(0), 1.0),
            ("b", FileV2Duration::Hour(1), 1.0),
            ("c", FileV2Duration::Hour(2), 1.0),
            ("d", FileV2Duration::Hour(3), 1.0),
            ("e", FileV2Duration::Hour(4), 1.0),
            ("q", FileV2Duration::Hour(16), 1.0),
            ("u", FileV2Duration::Hour(20), 1.0),
            ("v", FileV2Duration::Hour(21), 1.0),
            ("w", FileV2Duration::Hour(22), 1.0),
            ("x", FileV2Duration::Hour(23), 1.0),
            ("0", FileV2Duration::Day, 24.0),
        ] {
            let duration = FileV2Duration::from_str(desc).unwrap_or_else(|_| {
                panic!("failed to parse \"{}\"", desc);
            });

            assert_eq!(duration, expected);

            let dur: Duration = duration.clone().into();
            assert_eq!(dur, hours * Unit::Hour, "invalid duration");

            assert_eq!(duration.to_string(), desc);
        }
        assert!(
            FileV2Duration::from_str("z").is_err(),
            "this file sequence is invalid"
        );
    }
}
