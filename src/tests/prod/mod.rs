use crate::{
    prelude::Rinex,
    tests::toolkit::{generic_rinex_comparison, random_name},
};

use std::path::Path;

mod clk;
mod meteo;
mod nav;
mod obs;

#[cfg(feature = "log")]
use log::{debug, info};

/// Parses input RINEX file (must be valid and succeed),
// formats it without any modification,
// parses it back & runs the generic comparison method (will fail on data mismatch)
fn testbench(path: &str) {
    let path = Path::new(path);

    let file_name = path
        .file_name()
        .unwrap_or_else(|| {
            panic!(
                "Failed to determine '{}' file name (os error)",
                path.display()
            );
        })
        .to_string_lossy()
        .to_uppercase();

    #[cfg(feature = "log")]
    {
        debug!("(prod bench): parsing file {}", path.display());
    }

    let model = if path.ends_with(".gz") {
        Rinex::from_gzip_file(path)
    } else {
        Rinex::from_file(path)
    };

    let model = model.unwrap_or_else(|e| {
        panic!("Failed to parse file '{}': {}", path.display(), e);
    });

    // verifies the "file stem" we may generate
    // is as close from the original as it can be
    let major = model.header.version.major;
    let name = model.standard_filename(major == 2, None, None);

    assert_eq!(name, file_name);

    let tmp_path = format!("test-{}.rnx", random_name(5));
    model.to_file(&tmp_path).unwrap(); // test writer

    let dut = Rinex::from_file(&tmp_path).unwrap();

    // testbench
    generic_rinex_comparison(&dut, &model);

    #[cfg(feature = "log")]
    info!("Formatting test passed for \"{}\"", path.display());

    // clean up
    let _ = std::fs::remove_file(tmp_path);
}
