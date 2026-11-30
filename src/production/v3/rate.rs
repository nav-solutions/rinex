use hifitime::{Duration, Unit, DAYS_PER_YEAR};

use crate::production::Error;

#[cfg(feature = "serde")]
use serde::Serialize;

/// [FileProdRate] is given in file names that follow
/// the standard conventions, or can be used when designing
/// a RINEX file collector.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize))]
pub enum FileProdRate {
    /// [FileProdRate::Hourly] for 1 RINEX output every year.
    Yearly,

    /// [FileProdRate::Daily] for 1 RINEX output every 24 hours.
    #[default]
    Daily,

    /// [FileProdRate::Hourly] for 1 RINEX output every hour.
    Hourly,

    /// [FileProdRate::QuarterHour] for 1 RINEX output every 15 minutes.
    QuarterHour,
}

impl From<Duration> for FileProdRate {
    /// Conveniently deduce nearest lower [FileProdRate] from a [Duration].
    /// This is used when guessing the [FileProdRate] when post-processing
    /// the actual dataset.
    fn from(dt: Duration) -> Self {
        if dt >= DAYS_PER_YEAR * Unit::Day {
            Self::Yearly
        } else if dt > 1.0 * Unit::Hour && dt <= 24.0 * Unit::Hour {
            Self::Daily
        } else if dt > 15.0 * Unit::Minute && dt <= 1.0 * Unit::Hour {
            Self::Hourly
        } else {
            Self::QuarterHour
        }
    }
}

impl Into<Duration> for FileProdRate {
    /// Conveniently convert this [FileProdRate] into an exact [Duration].
    /// This is typically used when defining a RINEX file collector.
    fn into(self) -> Duration {
        match self {
            Self::QuarterHour => 15 * Unit::Minute,
            Self::Hourly => 1 * Unit::Hour,
            Self::Daily => 1 * Unit::Day,
            Self::Yearly => DAYS_PER_YEAR * Unit::Day,
        }
    }
}

impl std::fmt::Display for FileProdRate {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            Self::QuarterHour => write!(f, "15M"),
            Self::Hourly => write!(f, "01H"),
            Self::Daily => write!(f, "01D"),
            Self::Yearly => write!(f, "O1Y"),
        }
    }
}

impl std::str::FromStr for FileProdRate {
    type Err = Error;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "15M" => Ok(Self::QuarterHour),
            "01H" => Ok(Self::Hourly),
            "01D" => Ok(Self::Daily),
            "01Y" => Ok(Self::Yearly),
            _ => Err(Error::ProductionRate),
        }
    }
}

#[cfg(test)]
mod test {
    use super::FileProdRate;
    use hifitime::{Duration, Unit, DAYS_PER_YEAR};
    use std::str::FromStr;

    #[test]
    fn parsing() {
        for (c, expected, dur) in [
            ("15M", FileProdRate::QuarterHour, 15 * Unit::Minute),
            ("01H", FileProdRate::Hourly, 1 * Unit::Hour),
            ("01D", FileProdRate::Daily, 1 * Unit::Day),
            ("01Y", FileProdRate::Yearly, DAYS_PER_YEAR * Unit::Day),
        ] {
            let rate = FileProdRate::from_str(c).unwrap();
            assert_eq!(rate, expected);
            let duration: Duration = rate.into();
            assert_eq!(duration, dur, "invalid duration from {}", rate);
        }
    }
    #[test]
    fn duration_roundtrip() {
        for (duration, expected) in [
            (15.0 * Unit::Minute, FileProdRate::QuarterHour),
            (0.9 * Unit::Hour, FileProdRate::Hourly),
            (1.0 * Unit::Hour, FileProdRate::Hourly),
            (0.9 * Unit::Day, FileProdRate::Daily),
            (1.0 * Unit::Day, FileProdRate::Daily),
        ] {
            let rate = FileProdRate::from(duration);
            assert_eq!(rate, expected, "invalid file prod rate");
            let cast: Duration = rate.into();
            assert_eq!(cast, duration, "invalid duration from {}", rate);
        }
    }
}
