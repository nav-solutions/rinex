use crate::production::Error;

#[cfg(feature = "serde")]
use serde::Serialize;

/// [FileDataSource] describes the physical origin of the symbols.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize))]
pub enum FileDataSource {
    /// GNSS receiver emphasized by letter 'R' in the file name,
    /// used by Observation/CRINEX files. This was later
    /// introduced to Meteo RINEX files to emphasize the
    /// data comes from sensor sampling.
    Receiver,

    /// Data comes from usually a non direct/physical source,
    /// like an RTCM stream or input socket, as opposed to [Self::Receiver].
    Stream,

    /// Unknown or undefined data source. Usually not used
    /// by proper RINEX file collectors, which have direct knowledge
    /// of the origin of the data points.
    #[default]
    Unknown,
}

impl std::str::FromStr for FileDataSource {
    type Err = Error;

    /// Parse [FileDataSource] from a normalized description (case sensitive).
    fn from_str(content: &str) -> Result<Self, Self::Err> {
        if content.eq("R") || content.eq("RCVR") {
            Ok(Self::Receiver)
        } else if content.eq("S") || content.eq("STREAM") {
            Ok(Self::Stream)
        } else {
            Ok(Self::Unknown)
        }
    }
}

impl std::fmt::Display for FileDataSource {
    /// Converts this [FileDataSource] (origin of data points) into
    /// a single conventianl later, as used in file names that follow
    /// the naming conventions.
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            Self::Stream => write!(f, "S"),
            Self::Unknown => write!(f, "U"),
            Self::Receiver => write!(f, "R"),
        }
    }
}
