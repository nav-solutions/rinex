//! V3 (longer) file names allow to describe production context more accurately.

mod country;
mod interval;
mod rate;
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
