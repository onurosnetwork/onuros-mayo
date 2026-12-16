//! Parser smoke test for NIST-style response files.
//!
//! This fixture is synthetic. It is NOT an official MAYO KAT and does not
//! establish conformance with any NIST submission or specification.

use mayo_core::MAYO3_SECRET_KEY_BYTES;

#[derive(Debug, Clone, PartialEq, Eq)]
struct ResponseEntry {
    count: usize,
    seed: [u8; MAYO3_SECRET_KEY_BYTES],
    mlen: usize,
    msg: Vec<u8>,
    pk: Vec<u8>,
    sk: [u8; MAYO3_SECRET_KEY_BYTES],
}

fn parse_response_file(input: &str) -> Result<Vec<ResponseEntry>, &'static str> {
    let mut entries = Vec::new();
    let mut count = None;
    let mut seed = None;
    let mut mlen = None;
    let mut msg = None;
    let mut pk = None;
    let mut sk = None;

    for line in input.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let (key, value) = line.split_once('=').ok_or("malformed response line")?;
        let value = value.trim();
        match key.trim() {
            "count" => count = Some(value.parse().map_err(|_| "invalid count")?),
            "seed" => {
                let bytes = hex::decode(value).map_err(|_| "invalid seed hex")?;
                let seed_bytes: [u8; MAYO3_SECRET_KEY_BYTES] =
                    bytes.try_into().map_err(|_| "invalid seed length")?;
                seed = Some(seed_bytes);
            }
            "mlen" => mlen = Some(value.parse().map_err(|_| "invalid message length")?),
            "msg" => msg = Some(hex::decode(value).map_err(|_| "invalid message hex")?),
            "pk" => pk = Some(hex::decode(value).map_err(|_| "invalid public key hex")?),
            "sk" => {
                let bytes = hex::decode(value).map_err(|_| "invalid secret seed hex")?;
                sk = Some(bytes.try_into().map_err(|_| "invalid secret seed length")?);
            }
            "smlen" => {},
            "sm" => {
                let entry = ResponseEntry {
                    count: count.take().ok_or("missing count")?,
                    seed: seed.take().ok_or("missing seed")?,
                    mlen: mlen.take().ok_or("missing message length")?,
                    msg: msg.take().ok_or("missing message")?,
                    pk: pk.take().ok_or("missing public key")?,
                    sk: sk.take().ok_or("missing secret seed")?,
                };
                if entry.msg.len() != entry.mlen {
                    return Err("message length does not match mlen");
                }
                entries.push(entry);
            }
            _ => {}
        }
    }

    Ok(entries)
}

#[test]
fn parses_synthetic_rsp_metadata_without_claiming_kat_verification() {
    let seed = "42".repeat(MAYO3_SECRET_KEY_BYTES);
    let fixture = format!(
        "count = 0\nseed = {seed}\nmlen = 2\nmsg = aabb\npk = 0102\nsk = {seed}\nsmlen = 714\nsm = 00\n"
    );

    let entries = parse_response_file(&fixture).expect("synthetic parser fixture");
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].count, 0);
    assert_eq!(entries[0].seed, [0x42; MAYO3_SECRET_KEY_BYTES]);
    assert_eq!(entries[0].mlen, 2);
    assert_eq!(entries[0].msg, [0xaa, 0xbb]);
    assert_eq!(entries[0].pk, [0x01, 0x02]);
    assert_eq!(entries[0].sk, [0x42; MAYO3_SECRET_KEY_BYTES]);
}

#[test]
fn rejects_malformed_or_truncated_response_entries() {
    let fixture = format!(
        "count = 0\nseed = {}\nmlen = 3\nmsg = aabb\npk = 0102\nsk = {}\nsm = 00\n",
        "42".repeat(MAYO3_SECRET_KEY_BYTES),
        "42".repeat(MAYO3_SECRET_KEY_BYTES),
    );
    assert_eq!(
        parse_response_file(&fixture),
        Err("message length does not match mlen")
    );
}
