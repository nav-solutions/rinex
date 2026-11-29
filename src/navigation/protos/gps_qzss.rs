//! GPS/QZSS bitstream to RINEX serdes operation

use crate::{
    navigation::{
        ephemeris::protos::gps_qzss::Error, GpsQzssLnavCompositionOpts, GpsQzssLnavProto,
        NavMessageType, Record as NavRecord,
    },
    prelude::{Constellation, Header, Record, Rinex, SV},
    production::FileProdAttributes,
};

use itertools::Itertools;

use hifitime::prelude::{Epoch, TimeSeries};

use gnss_protos::gps::lnav::GpsQzssLnavSubframe4;

#[cfg(feature = "log")]
use log::{debug, error};

impl Rinex {
    /// Reconstructs a 1500-bit [GpsQzssLnavProto] burst at each point in time
    /// of the provided temporal arc for which a valid ephemeris frame
    /// applies for any given GPS or QZSS satellite.
    ///
    /// When reconstructing the burst, the first 18s composed of EPH-1, 2 and 3
    /// can be fully reconstructed. ALM-4 and ALM-5 depends where we are in the
    /// 12'30" GPS alamanch period, and depending on the information that needs
    /// to be reconstructed, it is not 100% feasible and this method will zero pad.
    ///
    /// For each burst we are about to synthesize, we give the user options to
    /// customize and compose the burst accurately. For example, you can
    /// provide ALM-4 and 5 yourself and they will be used.
    /// We are also able to deduce Satellite Almanach from the Ephemeris frame,
    /// so several pages will not be fully zero.
    /// Page 18 describes the GPST offset to UTC timescale, which is also
    /// available in RINEX and can be fully reconstructed.
    ///
    /// For each [GpsQzssFrame] being reconstructed, you have access to every single
    /// bit, which allows advanced users to compose very precise bursts.
    ///
    /// If you intend to forge a realistic signal, you should define a temporal
    /// arc which is aligned with GPS periods.
    ///
    /// If you intend to simulate a GPS/QZSS signal you still have to CDMA modulate
    /// the output burst.
    ///
    /// ## Input
    ///
    /// - Any valid NAV [Rinex] file
    ///
    /// - temporal arc, as [TimeSeries] which should be aligned with GPS period
    /// for realistic synthesis
    ///
    /// ## Output
    ///
    /// ```
    /// use rinex::{
    ///     prelude::{
    ///         SV,
    ///         Rinex,
    ///         Duration,
    ///         Constellation,
    ///     },
    ///     navigation::{
    ///         GpsQzssLnavCompositionOpts,
    ///     },
    /// };
    ///
    /// use gnss_protos::gps::lnav::{
    ///     GPS_LNAV_SUBFRAME_DURATION_S,
    ///     GPS_LNAV_FRAME_DURATION_S,
    ///     gps_temporal_arc,
    /// };
    ///
    /// // load GPS (only, v2)
    /// let rinex = Rinex::from_gzip_file("data/NAV/V2/cbw10010.21n.gz")
    ///     .unwrap();
    ///
    /// // example
    /// const G15 : SV = SV::new(Constellation::GPS, 15);
    ///
    /// // in this simple example, we will focus on G15 and others.
    /// // This demo composes a simple pattern in the bit stream
    /// let (mut g15_alert, g15_as) = (false, true);
    /// let (mut others_alert, others_as) = (true, false);
    ///
    /// // You can use the provided method to design a GPS synchronous temporal arc.
    /// // This is totally arbitrary. If you do that, the navigation bit stream
    /// // to be synthesized is compatible with the true physical signal.
    /// let arc = gps_temporal_arc(
    ///     // arbitrary starting point, all instants covered by
    ///     // ephemeris frames may generate a burst.
    ///     // Here we use the first instant described by this file, for simplicity.
    ///     // If you stretch this arc it will generate more data.
    ///     rinex.first_epoch().unwrap(),
    ///
    ///     // This method will generate a lot of data (1500bits per iteration)
    ///     Duration::from_hours(1.0),
    ///
    ///     // this is mandatory if you intend to generate a physically
    ///     // valid bit stream
    ///     Duration::from_seconds(GPS_LNAV_FRAME_DURATION_S as f64),
    /// );
    ///
    /// // This method reconstructs a 30s GPS/QZSS navigation bit stream (1500 bits)
    /// // at every point in the temporal arc where a valid ephemeris is found
    /// // for that satellite.
    /// for message in rinex.to_gps_qzss_lnav_proto(
    ///     arc,
    ///     |(satellite, t_tx)| {
    ///
    ///         // for any burst we are about to synthesize,
    ///         // you can compose and customize every single bits,
    ///         // which is particularly useful for reserved bits.
    ///         let opts = GpsQzssLnavCompositionOpts {
    ///             satellite,
    ///             epoch: t_tx,
    ///             alert: {
    ///                 if satellite == G15 {
    ///                     g15_alert // demo pattern
    ///                 } else {
    ///                     others_alert // demo pattern
    ///                 }
    ///             },
    ///             anti_spoofing: {
    ///                 if satellite == G15 {
    ///                     g15_as // demo pattern
    ///                 } else {
    ///                     others_as // demo pattern
    ///                 }
    ///             },
    ///
    ///             // TLM to be attached to EPH-1
    ///             tlm_1: Default::default(),
    ///
    ///             // TLM to be attached to EPH-2
    ///             tlm_2: Default::default(),
    ///
    ///             // TLM to be attached to EPH-3
    ///             tlm_3: Default::default(),
    ///
    ///             // TLM to be attached to ALM-4
    ///             tlm_4: Default::default(),
    ///
    ///             // ALM-4 composition options.
    ///             // If you have an external databse, you could provide it here.
    ///             // The following example will bypass the reconstruction logic, and
    ///             // simply insert zeros in the almanach page. The resulting bit stream
    ///             // remains compatible with real time navigation, because Almanach pages
    ///             // do not serve that purpose.
    ///             // If you pass no information here (by providing None),
    ///             // the method will try its best to compose a realistic almanach page.
    ///             alm_4: Some(Default::default()),
    ///
    ///             // TLM to be attached to ALM-5
    ///             tlm_5: Default::default(),
    ///
    ///             // ALM-5 composition options.
    ///             // If you have an external databse, you could provide it here.
    ///             // The following example will bypass the reconstruction logic, and
    ///             // simply insert zeros in the almanach page. The resulting bit stream
    ///             // remains compatible with real time navigation, because Almanach pages
    ///             // do not serve that purpose.
    ///             // If you pass no information here (by providing None),
    ///             // the method will try its best to compose a realistic almanach page.
    ///             // This is what this examples does.
    ///             alm_5: None,
    ///         };
    ///
    ///         opts
    ///     })
    /// {
    ///        // message can now be encoded to binary.
    ///        // If you are able to corretly CDMA modulate "message",
    ///        // you can then synthesize a realistic signal.
    /// }
    /// ```
    #[cfg(feature = "nav")]
    #[cfg_attr(docsrs, doc(cfg(feature = "nav")))]
    pub fn to_gps_qzss_lnav_proto<'a, C>(
        &'a self,
        temporal_arc: TimeSeries,
        mut composer: C,
    ) -> Box<dyn Iterator<Item = GpsQzssLnavProto> + 'a>
    where
        C: FnMut((SV, Epoch)) -> GpsQzssLnavCompositionOpts + 'a,
    {
        let gps_satellites = self
            .sv_iter()
            .filter(|sv| {
                sv.constellation == Constellation::GPS || sv.constellation == Constellation::QZSS
            })
            .collect::<Vec<_>>();

        Box::new(
            temporal_arc
                .into_iter()
                .cartesian_product(gps_satellites.into_iter())
                .filter_map(move |(t_arc, sv)| {
                    let sel = self.nav_ephemeris_selection(sv, t_arc)?;

                    match sel.message {
                        NavMessageType::LNAV => {
                            #[cfg(feature = "log")]
                            {
                                debug!("{} ({}) - selected ephemeris: {}", t_arc, sv, sel.toc);
                            }

                            let opts = composer((sv, t_arc));

                            match sel.eph.to_gps_qzss_lnav_proto(opts) {
                                Ok(msg) => {
                                    // Handles P18 special case
                                    // if user did not provide alm_4
                                    // we compose the burst of information from
                                    // other frames or file header, depending on file revision.
                                    if opts.alm_4.is_none() {
                                        match msg.frame.alm_4().subframe.as_alm4() {
                                            Some(GpsQzssLnavSubframe4::IonosphereUtc(iono_utc)) => {
                                                // iono_utc.alpha = f64 x4
                                                // iono_utc.beta = f64 x4
                                                // iono_utc.a0 = utc_bias
                                                // iono_utc.a1 = utc_drift
                                                //
                                                // iono.tot UTC data reference time
                                                // in seconds of week; multiple of 4096
                                                //
                                                // iono.wnt UTC data reference week
                                                // 8 LSB of the week number
                                                //
                                                // iono_utc.delta_t_ls current LS in seconds
                                                //
                                                // iono_utc.wn_ls: week of the next (or last) leap
                                                // second event (8 LSB of the week number)
                                                //
                                                // iono_utc.dn: day of week of the leap second
                                                // event 1: sunday,
                                                //
                                                // delta_t_lsf: number of leap seconds after
                                                // the leap second event (in seconds)
                                            },
                                            _ => {}, // untouched
                                        }
                                    }
                                    Some(msg)
                                },
                                Err(_e) => {
                                    #[cfg(feature = "log")]
                                    {
                                        error!(
                                            "failed to reconstruct GPS/QZSS burst: {} ({}@{})",
                                            _e, sv, t_arc
                                        );
                                    }
                                    None
                                },
                            }
                        },
                        _ => None, // non applicable
                    }
                }),
        )
    }

    /// Creates a complete Navigation RINEX from a stream of [GpsQzss30sMessage]s.
    /// Whether this describes a complete 12'30" rotation does not matter, but provided
    /// content obviously impacts the resulting RINEX.
    ///
    /// ## Input
    ///
    /// - header: provide the RINEX [Header] so you can compose
    /// the record as you will. In particular, the RINEX revision
    /// defines the formatting method and future behavior.
    /// For example you can define your receiver, and mark the amount
    /// of collected LNAV messages in header comments.
    ///
    /// - attributes: provude custom [ProductionAttributes] that will
    /// be attached to this RINEX file, mostly used when dumping into a text file.
    /// When not provided, this method will guess the best attributes that
    /// fit the actual data payload.
    ///
    /// ## Output
    ///
    /// - Navigation [Rinex] file.
    pub fn from_gps_qzss_messages(
        &self,
        header: Header,
        attributes: Option<FileProdAttributes>,
        iterator: impl Iterator<Item = GpsQzssLnavProto>,
    ) -> Result<Self, Error> {
        // let major = header.version.major;

        let record = NavRecord::default();

        // for item in iterator {
        //     match item.satellite.constellation {
        //         Constellation::GPS | Constellation::QZSS => {
        //             // proceed
        //             match Ephemeris::from_gps_qzss_lnav_proto(item) {
        //                 Ok((epoch, ephemeris)) => {
        //                     let key = NavKey {
        //                         epoch: item.epoch,
        //                         sv: item.satellite,
        //                         msgtype: NavMessageType::LNAV,
        //                         frmtype: NavFrameType::Ephemeris,
        //                         subtype: None,              // not applicable here
        //                         galileo_data_sources: None, // not applicable here
        //                         sto_identity: None,         // not applicable here
        //                         transmission_time: None,    // TODO
        //                     };
        //                     record.insert(key, NavFrame::EPH(ephemeris));
        //                 },
        //                 Err(_e) => {
        //                     // #[cfg(feature = "log")]
        //                     // error!("failed to decode ephemeris from {:?} ({}@{}): {}", item.eph123, item.satellite, item.epoch.clone(), _e);
        //                 },
        //             }
        //         },
        //         _ => {}, // drop: invalid API usage
        //     }
        // }

        let mut rinex = Rinex {
            header,
            comments: Default::default(),
            record: Record::NavRecord(record),
            file_attributes: FileProdAttributes::default(),
        };

        if let Some(attributes) = attributes {
            rinex.file_attributes = attributes;
        } else {
            rinex.file_attributes = rinex.guess_production_attributes();
        }

        Ok(rinex)
    }
}
