/// bug kindly reported by user right here: https://github.com/nav-solutions/issues/473
/// solved by RINEX v0.25-beta and on
use std::str::FromStr;

use crate::{
    observation::LliFlags,
    prelude::{Constellation, Epoch, Rinex},
};

#[test]
fn v1_flag_reset_gh_473() {
    let rinex = Rinex::from_file("data/CRNX/V1/g17.25d").unwrap_or_else(|e| {
        panic!("Failed to parse test data : {}", e);
    });

    let lli_epochs = ["2025-07-29T00:51:30 GPST", "2025-07-29T00:52:00 GPST"]
        .iter()
        .map(|s| Epoch::from_str(s).unwrap())
        .collect::<Vec<_>>();

    for (k, sig) in rinex.signal_observations_iter() {
        if sig.observable.to_string() == "L1" {
            assert_eq!(
                sig.sv.constellation,
                Constellation::GPS,
                "invalid constellation"
            );
            assert_eq!(sig.sv.prn, 17, "invalid PRN");

            println!(
                "{} {} L1 = {:.3} LLI = {:?}",
                k.epoch, sig.sv, sig.value, sig.lli
            );

            if k.epoch == lli_epochs[0] || k.epoch == lli_epochs[1] {
                let lli = sig.lli.unwrap_or_else(|| {
                    panic!("Missing LLI flags (should exist)");
                });

                assert_eq!(
                    lli,
                    LliFlags::LOCK_LOSS,
                    "decompressed invalid LLI indication"
                );
            } else {
                assert!(
                    sig.lli.is_none(),
                    "decompressed invalid G25 LLI flag at {}: should not exist",
                    k.epoch
                );
            }
        }
    }
}
