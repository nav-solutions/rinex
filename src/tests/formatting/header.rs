use crate::{
    hardware::{Antenna, Receiver},
    prelude::{Constellation, Header, Version, SV},
    tests::formatting::{generic_formatted_lines_test, Utf8Buffer},
};

use std::collections::HashMap;
use std::io::{BufReader, BufWriter};

#[test]
fn obs_header_formatting() {
    let mut buf = BufWriter::new(Utf8Buffer::new(1024));

    let header = Header::basic_obs()
        .with_version(Version::new(3, 5))
        .with_comment("test comment")
        .with_comment(
            "super long comment that needs to overflow the 60c limitation for testing purposes",
        )
        .with_general_information("TEST-PGM", "RUNBY", "AGENCY")
        .with_receiver(
            Receiver::default()
                .with_model("TEST RX")
                .with_serial_number("TEST SN-RX")
                .with_firmware("RX-FW"),
        )
        .with_receiver_antenna(
            Antenna::default()
                .with_model("TEST ANT")
                .with_serial_number("TEST SN-ANT"),
        )
        .with_constellation(Constellation::GPS);

    header.format(&mut buf).unwrap();

    let content = buf.into_inner().unwrap().to_ascii_utf8();

    generic_formatted_lines_test(
        &content,
        HashMap::from_iter([
            (
                0,
                "     3.05           OBSERVATION DATA    GPS                 RINEX VERSION / TYPE",
            ),
            (
                1,
                "TEST-PGM            RUNBY                                   PGM / RUN BY / DATE",
            ),
            (
                2,
                "                    AGENCY                                  OBSERVER / AGENCY",
            ),
            (
                3,
                "test comment                                                COMMENT",
            ),
            (
                4,
                "super long comment that needs to overflow the 60c limitationCOMMENT",
            ),
            (
                5,
                " for testing purposes                                       COMMENT",
            ),
            (
                6,
                "TEST SN-RX          TEST RX             RX-FW               REC # / TYPE / VERS",
            ),
            (
                7,
                "TEST SN-ANT         TEST ANT                                ANT # / TYPE",
            ),
            (
                8,
                "        0.0000        0.0000        0.0000                  ANTENNA: DELTA H/E/N",
            ),
            (
                9,
                "                                                            END OF HEADER",
            ),
        ]),
    );
}

#[test]
fn crinex_mixed_header_formatting() {
    let mut buf = BufWriter::new(Utf8Buffer::new(1024));

    let header = Header::basic_crinex();
    header.format(&mut buf).unwrap();

    let content = buf.into_inner().unwrap().to_ascii_utf8();

    generic_formatted_lines_test(
        &content,
        HashMap::from_iter([
            (
                0,
                "3.0                 COMPACT RINEX FORMAT                    CRINEX VERS   / TYPE",
            ),
            (
                2,
                "     4.00           OBSERVATION DATA    M (MIXED)           RINEX VERSION / TYPE",
            ),
            (
                4,
                "                                                            END OF HEADER",
            ),
        ]),
    );
}

#[test]
fn crinex_gps_v2_header_formatting() {
    let mut buf = BufWriter::new(Utf8Buffer::new(1024));

    let header = Header::basic_crinex()
        .with_version(Version::new(2, 0))
        .with_constellation(Constellation::GPS);

    header.format(&mut buf).unwrap();

    let content = buf.into_inner().unwrap().to_ascii_utf8();

    generic_formatted_lines_test(
        &content,
        HashMap::from_iter([
            (
                0,
                "1.0                 COMPACT RINEX FORMAT                    CRINEX VERS   / TYPE",
            ),
            (
                2,
                "     2.00           OBSERVATION DATA    GPS                 RINEX VERSION / TYPE",
            ),
            (
                4,
                "                                                            END OF HEADER",
            ),
        ]),
    );
}

#[test]
fn crinex_gps_v3_header_formatting() {
    let mut buf = BufWriter::new(Utf8Buffer::new(1024));

    let header = Header::basic_crinex()
        .with_version(Version::new(3, 0))
        .with_constellation(Constellation::GPS);

    header.format(&mut buf).unwrap();

    let content = buf.into_inner().unwrap().to_ascii_utf8();

    generic_formatted_lines_test(
        &content,
        HashMap::from_iter([
            (
                0,
                "3.0                 COMPACT RINEX FORMAT                    CRINEX VERS   / TYPE",
            ),
            (
                2,
                "     3.00           OBSERVATION DATA    GPS                 RINEX VERSION / TYPE",
            ),
            (
                4,
                "                                                            END OF HEADER",
            ),
        ]),
    );
}

#[test]
fn crinex_gps_v4_header_formatting() {
    let mut buf = BufWriter::new(Utf8Buffer::new(1024));

    let header = Header::basic_crinex()
        .with_version(Version::new(4, 0))
        .with_constellation(Constellation::GPS);

    header.format(&mut buf).unwrap();

    let content = buf.into_inner().unwrap().to_ascii_utf8();

    generic_formatted_lines_test(
        &content,
        HashMap::from_iter([
            (
                0,
                "3.0                 COMPACT RINEX FORMAT                    CRINEX VERS   / TYPE",
            ),
            (
                2,
                "     4.00           OBSERVATION DATA    GPS                 RINEX VERSION / TYPE",
            ),
            (
                4,
                "                                                            END OF HEADER",
            ),
        ]),
    );
}

#[test]
fn crinex_gal_v2_header_formatting() {
    let mut buf = BufWriter::new(Utf8Buffer::new(1024));

    let header = Header::basic_crinex()
        .with_version(Version::new(2, 0))
        .with_constellation(Constellation::Galileo);

    header.format(&mut buf).unwrap();

    let content = buf.into_inner().unwrap().to_ascii_utf8();

    generic_formatted_lines_test(
        &content,
        HashMap::from_iter([
            (
                0,
                "1.0                 COMPACT RINEX FORMAT                    CRINEX VERS   / TYPE",
            ),
            (
                2,
                "     2.00           OBSERVATION DATA    GAL                 RINEX VERSION / TYPE",
            ),
            (
                4,
                "                                                            END OF HEADER",
            ),
        ]),
    );
}

#[test]
fn crinex_gal_v3_header_formatting() {
    let mut buf = BufWriter::new(Utf8Buffer::new(1024));

    let header = Header::basic_crinex()
        .with_version(Version::new(3, 0))
        .with_constellation(Constellation::Galileo);

    header.format(&mut buf).unwrap();

    let content = buf.into_inner().unwrap().to_ascii_utf8();

    generic_formatted_lines_test(
        &content,
        HashMap::from_iter([
            (
                0,
                "3.0                 COMPACT RINEX FORMAT                    CRINEX VERS   / TYPE",
            ),
            (
                2,
                "     3.00           OBSERVATION DATA    GAL                 RINEX VERSION / TYPE",
            ),
            (
                4,
                "                                                            END OF HEADER",
            ),
        ]),
    );
}

#[test]
fn crinex_gal_v4_header_formatting() {
    let mut buf = BufWriter::new(Utf8Buffer::new(1024));

    let header = Header::basic_crinex()
        .with_version(Version::new(4, 0))
        .with_constellation(Constellation::Galileo);

    header.format(&mut buf).unwrap();

    let content = buf.into_inner().unwrap().to_ascii_utf8();

    generic_formatted_lines_test(
        &content,
        HashMap::from_iter([
            (
                0,
                "3.0                 COMPACT RINEX FORMAT                    CRINEX VERS   / TYPE",
            ),
            (
                2,
                "     4.00           OBSERVATION DATA    GAL                 RINEX VERSION / TYPE",
            ),
            (
                4,
                "                                                            END OF HEADER",
            ),
        ]),
    );
}

#[test]
fn header_license_doi_formatting() {
    let mut buf = BufWriter::new(Utf8Buffer::new(1024));

    let mut header = Header::basic_obs()
        .with_version(Version::new(4, 0))
        .with_constellation(Constellation::GPS);

    header.license = Some("CC BY 4.0".to_string());
    header.doi = Some("https://doi.org/10.57677/BRD400DLR".to_string());

    header.format(&mut buf).unwrap();

    let content = buf.into_inner().unwrap().to_ascii_utf8();

    let lines = content.lines().collect::<Vec<_>>();
    assert!(lines
        .contains(&"CC BY 4.0                                                   LICENSE OF USE"));
    assert!(lines.contains(&"https://doi.org/10.57677/BRD400DLR                          DOI"));
}

/// Header lines of an Observation RINEX with `num` GLONASS frequency channels
fn glonass_channels_header(num: u8) -> (Header, String) {
    let mut header = Header::basic_obs()
        .with_version(Version::new(3, 5))
        .with_constellation(Constellation::Mixed);

    for prn in 1..=num {
        let sv = SV::new(Constellation::Glonass, prn);
        header.glo_channels.insert(sv, (prn % 14) as i8 - 7);
    }

    let mut buf = BufWriter::new(Utf8Buffer::new(1024));
    header.format(&mut buf).unwrap();

    (header, buf.into_inner().unwrap().to_ascii_utf8())
}

#[test]
fn glonass_channels_formatting() {
    let (_, content) = glonass_channels_header(10);

    let lines = content
        .lines()
        .filter(|line| line.contains("GLONASS"))
        .collect::<Vec<_>>();

    assert_eq!(
        lines,
        [
            " 10 R01 -6 R02 -5 R03 -4 R04 -3 R05 -2 R06 -1 R07  0 R08  1 GLONASS SLOT / FRQ #",
            "    R09  2 R10  3                                           GLONASS SLOT / FRQ #",
        ]
    );
}

/// Whatever the number of satellites, labels start at column 61 and the
/// channels are read back.
#[test]
fn glonass_channels_round_trip() {
    for num in 0..=27 {
        let (header, content) = glonass_channels_header(num);

        for line in content.lines() {
            let label = line.get(60..).unwrap_or_default();
            assert!(
                !label.is_empty() && !label.starts_with(' '),
                "{} channels: bad line \"{}\"",
                num,
                line
            );
        }

        let parsed = Header::parse(&mut BufReader::new(content.as_bytes())).unwrap();
        assert_eq!(parsed.glo_channels, header.glo_channels, "{} channels", num);
    }
}
