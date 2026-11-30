use crate::production::Error;

use hifitime::{Duration, Unit, SECONDS_PER_DAY, SECONDS_PER_HOUR, SECONDS_PER_MINUTE};

/// [FileSamplingInterval] defines the nomminal temporal duration between
/// two samples in the RINEX file.
#[derive(Debug, Copy, Clone, PartialEq)]
pub struct FileSamplingInterval {
    /// Interval value, scaling is the attached [Unit].
    pub value: u8,

    /// Interval [Unit] (temporal scaling)
    pub unit: Unit,
}

impl Into<Duration> for FileSamplingInterval {
    fn into(self) -> Duration {
        self.value as f64 * self.unit
    }
}

impl From<Duration> for FileSamplingInterval {
    fn from(dt: Duration) -> Self {
        let total_seconds = dt.to_seconds();
        if dt < SECONDS_PER_MINUTE * Unit::Second {
            Self {
                value: total_seconds.round() as u8,
                unit: Unit::Second,
            }
        } else if dt < 1.0 * Unit::Hour {
            Self {
                value: (total_seconds / SECONDS_PER_MINUTE).round() as u8,
                unit: Unit::Minute,
            }
        } else if dt < 1 * Unit::Day {
            Self {
                value: (total_seconds / SECONDS_PER_HOUR).round() as u8,
                unit: Unit::Hour,
            }
        } else {
            Self {
                value: (total_seconds / SECONDS_PER_DAY).round() as u8,
                unit: Unit::Day,
            }
        }
    }
}

impl Default for FileSamplingInterval {
    /// Defines a default 30s [FileSamplingInterval] which is most commonly used
    /// in RINEX files production.
    fn default() -> Self {
        Self {
            value: 30,
            unit: Unit::Second,
        }
    }
}

impl std::fmt::Display for FileSamplingInterval {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{:02}", self.value)?;
        match self.unit {
            Unit::Minute => f.write_str("M"),
            Unit::Hour => f.write_str("H"),
            Unit::Day => f.write_str("D"),
            Unit::Second | _ => f.write_str("S"),
        }
    }
}

impl std::str::FromStr for FileSamplingInterval {
    type Err = Error;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if s.len() < 3 {
            return Err(Error::SamplingIntervalLen);
        }

        let value = s[..2]
            .parse::<u8>()
            .map_err(|_| Error::SamplingIntervalDigits)?;

        let unit = match s.chars().nth(2) {
            Some('S') => Unit::Second,
            Some('M') => Unit::Minute,
            Some('H') => Unit::Hour,
            Some('D') => Unit::Day,
            _ => return Err(Error::SamplingIntervalUnit),
        };
        Ok(Self { value, unit })
    }
}

#[cfg(test)]
mod test {
    use super::FileSamplingInterval;
    use hifitime::{Duration, Unit, SECONDS_PER_DAY};
    use std::str::FromStr;

    #[test]
    fn test_parsing() {
        for (desc, expected, duration) in [
            (
                "30S",
                FileSamplingInterval {
                    value: 30,
                    unit: Unit::Second,
                },
                30.0 * Unit::Second,
            ),
            (
                "01M",
                FileSamplingInterval {
                    value: 1,
                    unit: Unit::Minute,
                },
                1.0 * Unit::Minute,
            ),
            (
                "15M",
                FileSamplingInterval {
                    value: 15,
                    unit: Unit::Minute,
                },
                15.0 * Unit::Minute,
            ),
            (
                "30M",
                FileSamplingInterval {
                    value: 30,
                    unit: Unit::Minute,
                },
                30.0 * Unit::Minute,
            ),
            (
                "01H",
                FileSamplingInterval {
                    value: 1,
                    unit: Unit::Hour,
                },
                1.0 * Unit::Hour,
            ),
            (
                "04H",
                FileSamplingInterval {
                    value: 4,
                    unit: Unit::Hour,
                },
                4.0 * Unit::Hour,
            ),
            (
                "08H",
                FileSamplingInterval {
                    value: 8,
                    unit: Unit::Hour,
                },
                8.0 * Unit::Hour,
            ),
            (
                "01D",
                FileSamplingInterval {
                    value: 1,
                    unit: Unit::Day,
                },
                1.0 * Unit::Day,
            ),
            (
                "07D",
                FileSamplingInterval {
                    value: 7,
                    unit: Unit::Day,
                },
                7.0 * Unit::Day,
            ),
        ] {
            let interval = FileSamplingInterval::from_str(desc).unwrap();
            assert_eq!(
                interval, expected,
                "parsed invalid interval from '{}'",
                desc
            );

            let dur: Duration = interval.into();
            assert_eq!(dur, duration, "{} returned invalid duration", interval);
        }
    }

    #[test]
    fn duration_roundtrip() {
        for (duration, expected) in [
            (
                Duration::from_seconds(30.0),
                FileSamplingInterval {
                    value: 30,
                    unit: Unit::Second,
                },
            ),
            (
                Duration::from_seconds(60.0),
                FileSamplingInterval {
                    value: 1,
                    unit: Unit::Minute,
                },
            ),
            (
                Duration::from_seconds(3600.0),
                FileSamplingInterval {
                    value: 1,
                    unit: Unit::Hour,
                },
            ),
            (
                Duration::from_seconds(SECONDS_PER_DAY),
                FileSamplingInterval {
                    value: 1,
                    unit: Unit::Day,
                },
            ),
        ] {
            let sampling = FileSamplingInterval::from(duration);

            assert_eq!(sampling, expected);

            let dur: Duration = sampling.into();
            assert_eq!(dur, duration);
        }
    }
}
