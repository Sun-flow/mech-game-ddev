//! The invite code (R7.5). Expected texts are worked out by hand from RFC
//! 4648's base32 alphabet (`a` to `z`, then `2` to `7`, in lower case).

use proptest::prelude::*;
use protocol::invite::{
    INVITE_PREFIX, Invite, InviteError, MAX_RELAY_BYTES, encode_invite, parse_invite,
};

fn without_relay(endpoint_id: [u8; 32]) -> Invite {
    Invite {
        endpoint_id,
        relay: None,
    }
}

#[test]
fn r7_5_invite_without_relay_is_55_characters() {
    // 256 zero bits: 51 full groups of five, then one bit padded with
    // zeros: 52 times `a`.
    let text = encode_invite(&without_relay([0; 32]));
    assert_eq!(text, format!("MG1{}", "a".repeat(52)));
    assert_eq!(text.len(), 55);
    assert_eq!(INVITE_PREFIX, "MG1");
}

#[test]
fn r7_5_all_ones_endpoint() {
    // 51 groups of 11111 (`7`), then 1 followed by four zero bits: 10000
    // is 16, `q`.
    let text = encode_invite(&without_relay([0xFF; 32]));
    assert_eq!(text, format!("MG1{}q", "7".repeat(51)));
}

#[test]
fn r7_5_relay_follows_the_endpoint_id() {
    // 256 zero bits then `f` (0110 0110): 51 times `a` for 255 bits; then
    // 0 + 0110 = 00110 (6, `g`); then 0110 + one zero bit = 01100 (12, `m`).
    let invite = Invite {
        endpoint_id: [0; 32],
        relay: Some("f".to_string()),
    };
    let text = encode_invite(&invite);
    assert_eq!(text, format!("MG1{}gm", "a".repeat(51)));
    assert_eq!(parse_invite(&text), Ok(invite));
}

#[test]
fn rfc_4648_alphabet_in_lower_case() {
    // The endpoint ID holds bytes whose groups of five walk the alphabet:
    // 00000 00001 00010 ... 11111 is 32 groups, 160 bits, 20 bytes.
    let mut bits: Vec<bool> = Vec::new();
    for value in 0_u8..32 {
        for shift in (0..5).rev() {
            bits.push((value >> shift) & 1 == 1);
        }
    }
    let mut endpoint_id = [0_u8; 32];
    for (index, bit) in bits.iter().enumerate() {
        if *bit {
            endpoint_id[index / 8] |= 0x80 >> (index % 8);
        }
    }
    let text = encode_invite(&without_relay(endpoint_id));
    assert_eq!(
        &text[3..35],
        "abcdefghijklmnopqrstuvwxyz234567",
        "the first 32 characters"
    );
    assert_eq!(&text[35..], "a".repeat(20));
}

#[test]
fn r7_5_parse_is_case_blind_and_ignores_white_space() {
    let invite = without_relay([0xFF; 32]);
    let text = encode_invite(&invite);
    assert_eq!(parse_invite(&text), Ok(invite.clone()));
    assert_eq!(parse_invite(&text.to_uppercase()), Ok(invite.clone()));
    assert_eq!(parse_invite(&text.to_lowercase()), Ok(invite.clone()));

    let spaced: String = text
        .chars()
        .enumerate()
        .flat_map(|(index, c)| {
            let gap = match index % 4 {
                0 => " ",
                1 => "\n",
                2 => "\t\r\n",
                _ => "\u{a0}",
            };
            [c.to_string(), gap.to_string()]
        })
        .collect();
    assert_eq!(parse_invite(&format!("  {spaced}  ")), Ok(invite.clone()));
    assert_eq!(parse_invite(&format!("M G 1{}", &text[3..])), Ok(invite));
}

#[test]
fn r7_5_prefix_is_required() {
    let body = &encode_invite(&without_relay([1; 32]))[3..];
    assert_eq!(parse_invite(body), Err(InviteError::Prefix));
    assert_eq!(parse_invite(""), Err(InviteError::Prefix));
    assert_eq!(parse_invite("MG"), Err(InviteError::Prefix));
    assert_eq!(
        parse_invite(&format!("MG2{body}")),
        Err(InviteError::Prefix)
    );
    assert_eq!(
        parse_invite(&format!("xMG1{body}")),
        Err(InviteError::Prefix)
    );
    // A multi-byte character where the prefix should be.
    assert_eq!(parse_invite("MGé"), Err(InviteError::Prefix));
}

#[test]
fn r7_5_text_that_is_not_base32() {
    let text = encode_invite(&without_relay([1; 32]));
    for bad in ['0', '1', '8', '9', '=', '-', 'é', '!'] {
        let mut broken = text.clone();
        broken.push(bad);
        broken.push('a');
        assert_eq!(parse_invite(&broken), Err(InviteError::Encoding), "{bad}");
    }
    // A length no byte string has: 1, 3 or 6 characters past a group of 8.
    let one_extra = format!("MG1{}", "a".repeat(57));
    assert_eq!(parse_invite(&one_extra), Err(InviteError::Encoding));
    assert_eq!(parse_invite("MG1a"), Err(InviteError::Encoding));
    assert_eq!(parse_invite("MG1aaa"), Err(InviteError::Encoding));
    assert_eq!(parse_invite("MG1aaaaaa"), Err(InviteError::Encoding));
}

#[test]
fn r7_5_unused_final_bits_must_be_zero() {
    // The last character of a 52-character body carries one bit and four
    // unused ones: `q` (10000) is canonical, `r` (10001) is not.
    let good = format!("MG1{}q", "7".repeat(51));
    assert!(parse_invite(&good).is_ok());
    let bad = format!("MG1{}r", "7".repeat(51));
    assert_eq!(parse_invite(&bad), Err(InviteError::Encoding));
}

#[test]
fn r7_5_fewer_than_32_bytes() {
    assert_eq!(parse_invite("MG1"), Err(InviteError::TooShort));
    // 30 bytes: 240 bits, 48 characters.
    assert_eq!(
        parse_invite(&format!("MG1{}", "a".repeat(48))),
        Err(InviteError::TooShort)
    );
}

#[test]
fn r7_5_relay_of_255_bytes_is_valid_and_256_is_not() {
    let longest = Invite {
        endpoint_id: [3; 32],
        relay: Some(format!("https://{}", "r".repeat(MAX_RELAY_BYTES - 8))),
    };
    assert_eq!(MAX_RELAY_BYTES, 255);
    assert_eq!(parse_invite(&encode_invite(&longest)), Ok(longest));

    let too_long = Invite {
        endpoint_id: [3; 32],
        relay: Some(format!("https://{}", "r".repeat(MAX_RELAY_BYTES - 7))),
    };
    assert_eq!(
        parse_invite(&encode_invite(&too_long)),
        Err(InviteError::RelayTooLong)
    );
}

#[test]
fn r7_5_relay_must_be_utf8() {
    // 32 zero bytes then the single byte FF: 264 bits, 53 characters.
    // Bits 255..260: 0 + 1111 = 01111 (15, `p`); bits 260..265: 1111 + 0 =
    // 11110 (30, `6`).
    let text = format!("MG1{}p6", "a".repeat(51));
    assert_eq!(parse_invite(&text), Err(InviteError::RelayNotText));
}

#[test]
fn invite_errors_display_as_text() {
    for error in [
        InviteError::Prefix,
        InviteError::Encoding,
        InviteError::TooShort,
        InviteError::RelayTooLong,
        InviteError::RelayNotText,
    ] {
        assert!(!error.to_string().is_empty());
    }
}

proptest! {
    #[test]
    fn any_invite_round_trips(
        endpoint_id: [u8; 32],
        relay in proptest::option::of("[a-z]{1,8}://[\\PC]{1,40}"),
    ) {
        let invite = Invite { endpoint_id, relay };
        let text = encode_invite(&invite);
        prop_assert!(text.starts_with("MG1"));
        prop_assert!(text[3..].chars().all(|c| matches!(c, 'a'..='z' | '2'..='7')));
        prop_assert_eq!(parse_invite(&text), Ok(invite));
    }

    /// CQ9: an invite is pasted from the clipboard; any text gives an
    /// invite or an error, never a panic.
    #[test]
    fn random_text_never_panics(text in "\\PC{0,120}") {
        let _ = parse_invite(&text);
    }

    #[test]
    fn random_base32_after_the_prefix_never_panics(body in "[a-z2-7 =]{0,520}") {
        if let Ok(invite) = parse_invite(&format!("mg1{body}")) {
            prop_assert_eq!(parse_invite(&encode_invite(&invite)), Ok(invite));
        }
    }
}
