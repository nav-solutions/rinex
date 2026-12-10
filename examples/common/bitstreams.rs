use std::{fs::File, io::Write, str::FromStr};

use rinex::{
    navigation::GpsQzssLnavCompositionOpts,
    prelude::{Constellation, Duration, Rinex, SV},
};

use log::debug;

use hifitime::prelude::{TimeScale, TimeSeries};

use gnss_protos::{
    gps::lnav::{
        gps_temporal_arc, qzss_temporal_arc, GpsQzssLnavFrame, GpsQzssLnavSubframe,
        GpsQzssLnavTelemetry, GPS_LNAV_FRAME_DURATION_S,
    },
    Message,
};

const GPS_LNAV_FRAME_DURATION: Duration = Duration::from_seconds(GPS_LNAV_FRAME_DURATION_S as f64);

struct FileBuffer<const N: usize> {
    fd: File,
    buffer: [u8; N],
}

impl<const N: usize> FileBuffer<N> {
    pub fn new(path: &str) -> Self {
        Self {
            buffer: [0u8; N],
            fd: File::create(path).unwrap_or_else(|e| {
                panic!("failed to create file {}: {}", path, e);
            }),
        }
    }

    pub fn flush(&mut self) {
        self.fd.flush().unwrap();
    }

    /// Writes [GpsQzss30sMessage] to file
    pub fn write_gps_qzss_lnav_frame(&mut self, frame: GpsQzssLnavFrame) {
        self.write_gps_qzss_lnav_subframe(*frame.eph_1());
        self.write_gps_qzss_lnav_subframe(*frame.eph_2());
        self.write_gps_qzss_lnav_subframe(*frame.eph_3());
        self.write_gps_qzss_lnav_subframe(*frame.alm_4());
        self.write_gps_qzss_lnav_subframe(*frame.alm_5());
    }

    /// Writes [GpsQzssFrame] to file
    pub fn write_gps_qzss_lnav_subframe(&mut self, frame: GpsQzssLnavSubframe) {
        let size = frame.encode(&mut self.buffer).unwrap_or_else(|e| {
            panic!("failed to encode GPS frame: {}", e);
        });

        self.fd.write_all(&self.buffer[..size]).unwrap_or_else(|e| {
            panic!("failed to write GPS frame into file: {}", e);
        });
    }
}

/// Reconstructs the GPS (or QZSS when that applies) navigation bitstream
/// along the provided temporal arc, not necessarily aligned to GPS (or QZSS) production
/// periods. Dumps the EPH-1.2.3 ALM4.5 rotation into a single binary file.
///
/// ## Input
///
/// - fullpath: valid NAV RINEX fullpath
///
/// - satellites: satellites to select. Time scale will adapt automatically.
///
/// - isolate_subframes: bool.
///   - False: only the rotation is to be generated.
///   - True: isolates each subframes into individual files as well (generates 6 files).
///
/// - GPS bursts for G15, G24 and G31
/// - isolates EPH-1, EPH-2, EPH-3, ALM-4 and ALM-5 as well
/// - QZSS bursts for J02 and J03
/// - isolates EPH-1, EPH-2, EPH-3, ALM-4 and ALM-5 as well
/// using ESBC00DNK_R_20201770000_01D_MN.rnx.gz (profesionnal file)
/// and dumps them to individual binary files.
pub fn isolate_gps_qzss_lnav_bitstreams(
    fullpath: &str,
    satellite: &str,
    isolate_subframes: bool,
    synchronized_arc: bool,
    output_prefix: &str,
) {
    let rinex = if fullpath.ends_with(".gz") {
        Rinex::from_gzip_file(fullpath)
    } else {
        Rinex::from_file(fullpath)
    };

    let rinex = rinex.unwrap_or_else(|e| {
        panic!("Failed to parse '{}': {}", fullpath, e);
    });

    // identify satellite
    let sv = SV::from_str(satellite).unwrap_or_else(|e| {
        panic!("invalid satellite: '{}': {}", satellite, e);
    });

    // design temporal arc
    let t0 = rinex
        .first_epoch()
        .unwrap_or_else(|| panic!("failed to design temporal arc t0"));

    let tlast = rinex
        .last_epoch()
        .unwrap_or_else(|| panic!("failed to design temporal arc t_last"));

    let duration = tlast - t0;

    let arc = if synchronized_arc {
        if sv.constellation == Constellation::GPS {
            gps_temporal_arc(t0, duration, GPS_LNAV_FRAME_DURATION)
        } else {
            qzss_temporal_arc(t0, duration, GPS_LNAV_FRAME_DURATION)
        }
    } else {
        if sv.constellation == Constellation::GPS {
            let t0 = t0.to_time_scale(TimeScale::GPST);
            let tlast = tlast.to_time_scale(TimeScale::GPST);
            TimeSeries::inclusive(t0, tlast, GPS_LNAV_FRAME_DURATION)
        } else {
            let t0 = t0.to_time_scale(TimeScale::QZSST);
            let tlast = tlast.to_time_scale(TimeScale::QZSST);
            TimeSeries::inclusive(t0, tlast, GPS_LNAV_FRAME_DURATION)
        }
    };

    // frame buffer
    let mut buffer = FileBuffer::<1024>::new(&format!("{}_{}.bin", output_prefix, satellite));

    // subf buffers
    let mut eph1_buf = if isolate_subframes {
        Some(FileBuffer::<128>::new(&format!(
            "{}_{}_eph1.bin",
            output_prefix, satellite
        )))
    } else {
        None
    };
    let mut eph2_buf = if isolate_subframes {
        Some(FileBuffer::<128>::new(&format!(
            "{}_{}_eph2.bin",
            output_prefix, satellite
        )))
    } else {
        None
    };
    let mut eph3_buf = if isolate_subframes {
        Some(FileBuffer::<128>::new(&format!(
            "{}_{}_eph3.bin",
            output_prefix, satellite
        )))
    } else {
        None
    };
    let mut alm4_buf = if isolate_subframes {
        Some(FileBuffer::<128>::new(&format!(
            "{}_{}_alm4.bin",
            output_prefix, satellite
        )))
    } else {
        None
    };
    let mut alm5_buf = if isolate_subframes {
        Some(FileBuffer::<128>::new(&format!(
            "{}_{}_alm5.bin",
            output_prefix, satellite
        )))
    } else {
        None
    };

    for message in
        rinex.to_gps_qzss_lnav_proto(arc, |(satellite, t_tx)| GpsQzssLnavCompositionOpts {
            satellite,
            epoch: t_tx,
            alert: false,
            anti_spoofing: false,
            tlm_1: GpsQzssLnavTelemetry {
                message: 1,
                integrity: false,
                reserved_bit: false,
            },
            tlm_2: GpsQzssLnavTelemetry {
                message: 2,
                integrity: false,
                reserved_bit: false,
            },
            tlm_3: GpsQzssLnavTelemetry {
                message: 3,
                integrity: false,
                reserved_bit: false,
            },
            tlm_4: GpsQzssLnavTelemetry {
                message: 4,
                integrity: false,
                reserved_bit: false,
            },
            tlm_5: GpsQzssLnavTelemetry {
                message: 5,
                integrity: false,
                reserved_bit: false,
            },
            alm_4: None,
            alm_5: None,
        })
    {
        debug!("encoded {:?}", message.frame);

        if message.satellite.constellation == sv.constellation {
            if message.satellite.prn == sv.prn {
                buffer.write_gps_qzss_lnav_frame(message.frame);
                if let Some(ref mut buffer) = eph1_buf {
                    buffer.write_gps_qzss_lnav_subframe(*message.frame.eph_1());
                }
                if let Some(ref mut buffer) = eph2_buf {
                    buffer.write_gps_qzss_lnav_subframe(*message.frame.eph_2());
                }
                if let Some(ref mut buffer) = eph3_buf {
                    buffer.write_gps_qzss_lnav_subframe(*message.frame.eph_3());
                }
                if let Some(ref mut buffer) = alm4_buf {
                    buffer.write_gps_qzss_lnav_subframe(*message.frame.alm_4());
                }
                if let Some(ref mut buffer) = alm5_buf {
                    buffer.write_gps_qzss_lnav_subframe(*message.frame.alm_5());
                }
            }
        }
    }
    buffer.flush();

    if let Some(ref mut buffer) = eph1_buf {
        buffer.flush();
    }
    if let Some(ref mut buffer) = eph2_buf {
        buffer.flush();
    }
    if let Some(ref mut buffer) = eph3_buf {
        buffer.flush();
    }
    if let Some(ref mut buffer) = alm4_buf {
        buffer.flush();
    }
    if let Some(ref mut buffer) = alm5_buf {
        buffer.flush();
    }
}
