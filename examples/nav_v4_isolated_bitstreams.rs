mod common;

use common::bitstreams::isolate_gps_qzss_lnav_bitstreams;

/// Reconstructs several hours of navigation messages
/// as observed by NAV/V4/KMS300DNK, for a few satellites and both GPS/QZSS constellations.
pub fn main() {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("debug")).init();

    isolate_gps_qzss_lnav_bitstreams(
        "data/NAV/V4/KMS300DNK_R_20221591000_01H_MN.rnx.gz",
        "G15",
        true,
        true,
        "data/GPS/SYNC/KMS300DNK",
    );
    isolate_gps_qzss_lnav_bitstreams(
        "data/NAV/V4/KMS300DNK_R_20221591000_01H_MN.rnx.gz",
        "G15",
        true,
        false,
        "data/GPS/UNSYNC/KMS300DNK",
    );

    isolate_gps_qzss_lnav_bitstreams(
        "data/NAV/V4/KMS300DNK_R_20221591000_01H_MN.rnx.gz",
        "G24",
        false,
        true,
        "data/GPS/SYNC/KMS300DNK",
    );
    isolate_gps_qzss_lnav_bitstreams(
        "data/NAV/V4/KMS300DNK_R_20221591000_01H_MN.rnx.gz",
        "G24",
        false,
        false,
        "data/GPS/UNSYNC/KMS300DNK",
    );
    isolate_gps_qzss_lnav_bitstreams(
        "data/NAV/V4/KMS300DNK_R_20221591000_01H_MN.rnx.gz",
        "G31",
        false,
        true,
        "data/GPS/SYNC/KMS300DNK",
    );
    isolate_gps_qzss_lnav_bitstreams(
        "data/NAV/V4/KMS300DNK_R_20221591000_01H_MN.rnx.gz",
        "G31",
        false,
        false,
        "data/GPS/UNSYNC/KMS300DNK",
    );
    isolate_gps_qzss_lnav_bitstreams(
        "data/NAV/V4/KMS300DNK_R_20221591000_01H_MN.rnx.gz",
        "J02",
        false,
        true,
        "data/GPS/SYNC/KMS300DNK",
    );
    isolate_gps_qzss_lnav_bitstreams(
        "data/NAV/V4/KMS300DNK_R_20221591000_01H_MN.rnx.gz",
        "J02",
        false,
        false,
        "data/GPS/UNSYNC/KMS300DNK",
    );
    isolate_gps_qzss_lnav_bitstreams(
        "data/NAV/V4/KMS300DNK_R_20221591000_01H_MN.rnx.gz",
        "J03",
        false,
        true,
        "data/GPS/SYNC/KMS300DNK",
    );
    isolate_gps_qzss_lnav_bitstreams(
        "data/NAV/V4/KMS300DNK_R_20221591000_01H_MN.rnx.gz",
        "J03",
        false,
        false,
        "data/GPS/UNSYNC/KMS300DNK",
    );
}
