//! The envelope of R7.2 and the errors and close codes of R7.3. Expected
//! bytes are written out by hand from the rule.

use proptest::prelude::*;
use protocol::envelope::{
    CloseCode, DecodeError, HEADER_LEN, Header, MAGIC, PROTOCOL_VERSION, decode_header,
    encode_header,
};

#[test]
fn r7_2_header_bytes_are_magic_version_type_zero_length() {
    let header = Header {
        version: 1,
        message_type: 18,
        payload_len: 3,
    };
    assert_eq!(
        encode_header(header),
        [
            0x4D, 0x47, 0x44, 0x31, 0x01, 0x00, 0x12, 0x00, 0x03, 0x00, 0x00, 0x00
        ]
    );
}

#[test]
fn r7_2_version_and_length_are_little_endian() {
    let header = Header {
        version: 0x0302,
        message_type: 100,
        payload_len: 0x0A0B_0C0D,
    };
    assert_eq!(
        encode_header(header),
        [
            0x4D, 0x47, 0x44, 0x31, 0x02, 0x03, 100, 0x00, 0x0D, 0x0C, 0x0B, 0x0A
        ]
    );
}

#[test]
fn r7_2_header_round_trips() {
    let header = Header {
        version: PROTOCOL_VERSION,
        message_type: 7,
        payload_len: 65_536,
    };
    assert_eq!(decode_header(&encode_header(header)), Ok(header));
}

#[test]
fn r7_2_decode_header_leaves_version_type_and_length_to_the_caller() {
    // A version, a type and a length that no message has still read as a
    // header: decode_header checks only the fixed bytes and the zero byte.
    let bytes = [
        0x4D, 0x47, 0x44, 0x31, 0x09, 0x00, 0xFE, 0x00, 0xFF, 0xFF, 0xFF, 0xFF,
    ];
    assert_eq!(
        decode_header(&bytes),
        Ok(Header {
            version: 9,
            message_type: 0xFE,
            payload_len: u32::MAX,
        })
    );
}

#[test]
fn r7_3_wrong_first_four_bytes_are_an_error() {
    for position in 0..4 {
        let mut bytes = encode_header(Header {
            version: 1,
            message_type: 1,
            payload_len: 0,
        });
        bytes[position] ^= 0x01;
        assert_eq!(decode_header(&bytes), Err(DecodeError::Magic), "{position}");
    }
    assert_eq!(MAGIC, *b"MGD1");
}

#[test]
fn r7_3_reserved_byte_that_is_not_zero_is_an_error() {
    let mut bytes = encode_header(Header {
        version: 1,
        message_type: 1,
        payload_len: 0,
    });
    bytes[7] = 1;
    assert_eq!(decode_header(&bytes), Err(DecodeError::Reserved));
}

#[test]
fn r7_3_close_code_is_2_for_a_version_difference_and_1_otherwise() {
    assert_eq!(
        DecodeError::Version { found: 2 }.close_code(),
        CloseCode::Version
    );
    let others = [
        DecodeError::Truncated,
        DecodeError::Magic,
        DecodeError::Reserved,
        DecodeError::UnknownType { found: 0 },
        DecodeError::TooLong,
        DecodeError::Payload,
        DecodeError::Leftover,
        DecodeError::OutOfRange,
    ];
    for error in others {
        assert_eq!(error.close_code(), CloseCode::ProtocolError, "{error:?}");
        assert_eq!(error.close_code().number(), 1);
    }
    assert_eq!(CloseCode::Version.number(), 2);
}

/// Section 13.2: `detail` is a fixed phrase naming the check, one per check,
/// and never the message's contents: the found version or type is not in it.
#[test]
fn section_13_2_protocol_error_detail_is_a_fixed_phrase_per_check() {
    let errors = [
        DecodeError::Truncated,
        DecodeError::Magic,
        DecodeError::Version { found: 7 },
        DecodeError::Reserved,
        DecodeError::UnknownType { found: 99 },
        DecodeError::TooLong,
        DecodeError::Payload,
        DecodeError::Leftover,
        DecodeError::OutOfRange,
    ];
    let mut details: Vec<&str> = errors.iter().map(DecodeError::detail).collect();
    for detail in &details {
        assert!(!detail.is_empty());
        assert!(!detail.contains('7') && !detail.contains("99"), "{detail}");
    }
    assert_eq!(
        DecodeError::Version { found: 7 }.detail(),
        DecodeError::Version { found: 8 }.detail()
    );
    assert_eq!(
        DecodeError::UnknownType { found: 21 }.detail(),
        DecodeError::UnknownType { found: 200 }.detail()
    );
    details.sort_unstable();
    details.dedup();
    assert_eq!(details.len(), errors.len(), "one phrase per check");
}

#[test]
fn decode_errors_display_as_text() {
    assert!(!DecodeError::Payload.to_string().is_empty());
    assert!(!DecodeError::Version { found: 2 }.to_string().is_empty());
}

proptest! {
    /// R7.3 and CQ9: any 12 bytes give a header or an error, never a panic.
    #[test]
    fn random_header_bytes_never_panic(bytes in any::<[u8; HEADER_LEN]>()) {
        let result = decode_header(&bytes);
        if bytes[0..4] != MAGIC {
            prop_assert_eq!(result, Err(DecodeError::Magic));
        } else if bytes[7] != 0 {
            prop_assert_eq!(result, Err(DecodeError::Reserved));
        } else {
            prop_assert!(result.is_ok());
        }
    }

    #[test]
    fn any_header_round_trips(version: u16, message_type: u8, payload_len: u32) {
        let header = Header { version, message_type, payload_len };
        prop_assert_eq!(decode_header(&encode_header(header)), Ok(header));
    }
}
