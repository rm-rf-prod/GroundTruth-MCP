use super::*;
use flate2::{Compression, write::GzEncoder};

fn gzip(data: &[u8]) -> Vec<u8> {
    let mut enc = GzEncoder::new(Vec::new(), Compression::best());
    enc.write_all(data).expect("gzip write");
    enc.finish().expect("gzip finish")
}

fn decode_all(d: &mut Decoder, body: &[u8]) -> Result<Vec<u8>, FetchError> {
    let mut out = d.push(body)?;
    out.extend(d.finish()?);
    Ok(out)
}

#[test]
fn a_small_body_decodes_as_before() {
    let mut d = Decoder::for_encoding(Some("gzip"));
    assert_eq!(
        decode_all(&mut d, &gzip(b"hello")).expect("decodes"),
        b"hello"
    );
    let mut chain = Decoder::for_encoding(Some("gzip, gzip"));
    assert_eq!(
        decode_all(&mut chain, &gzip(&gzip(b"two"))).expect("decodes"),
        b"two"
    );
}

#[test]
fn gzip_members_and_padding_decode_as_node_does() {
    let multi = [gzip(b"first "), gzip(b"second")].concat();
    let mut d = Decoder::for_encoding(Some("gzip"));
    assert_eq!(
        decode_all(&mut d, &multi).expect("members"),
        b"first second"
    );
    let mut split = Decoder::for_encoding(Some("gzip"));
    let a = gzip(b"first ");
    let mut out = split.push(&a).expect("first member");
    out.extend(split.push(&gzip(b"second")).expect("second member"));
    out.extend(split.finish().expect("end"));
    assert_eq!(out, b"first second");
    let padded = [gzip(b"first "), vec![0u8; 16]].concat();
    let mut p = Decoder::for_encoding(Some("gzip"));
    assert_eq!(decode_all(&mut p, &padded).expect("padding"), b"first ");
    let junk = [gzip(b"first "), b"xyz".to_vec()].concat();
    let mut j = Decoder::for_encoding(Some("gzip"));
    assert!(decode_all(&mut j, &junk).is_err());
}

#[test]
fn a_cut_gzip_body_keeps_what_decoded_but_bad_checks_fail() {
    let a = gzip(b"first ");
    let mut cut = Decoder::for_encoding(Some("gzip"));
    assert_eq!(
        decode_all(&mut cut, &a[..a.len() - 4]).expect("no length"),
        b"first "
    );
    for n in [0, 1, 5, 12, 14] {
        let mut part = Decoder::for_encoding(Some("gzip"));
        let got = decode_all(&mut part, &a[..n]).expect("cut early");
        assert!(b"first ".starts_with(&got), "{n}: {got:?}");
    }
    let mut bad = a.clone();
    let at = bad.len() - 8;
    bad[at] ^= 1;
    let mut c = Decoder::for_encoding(Some("gzip"));
    assert!(
        format!("{:?}", decode_all(&mut c, &bad).expect_err("crc"))
            .contains("incorrect data check")
    );
    let mut len = a.clone();
    let at = len.len() - 1;
    len[at] ^= 1;
    let mut l = Decoder::for_encoding(Some("gzip"));
    assert!(decode_all(&mut l, &len).is_err());
}

#[test]
fn cut_deflate_and_br_bodies_decode_as_undici() {
    // Node's own deflateSync / deflateRawSync / brotliCompressSync of "first second third", cut short.
    let cases: [(&str, &[u8], &[u8]); 3] = [
        (
            "deflate",
            &[
                120, 156, 75, 203, 44, 42, 46, 81, 40, 78, 77, 206, 207, 75, 81, 40, 201, 200, 44,
                74, 1, 0,
            ],
            b"first second third",
        ),
        (
            "deflate",
            &[
                75, 203, 44, 42, 46, 81, 40, 78, 77, 206, 207, 75, 81, 40, 201, 200, 44,
            ],
            b"first second thi",
        ),
        (
            "br",
            &[27, 17, 0, 248, 37, 0, 106, 16, 66, 18, 2, 71, 246],
            b"",
        ),
    ];
    for (coding, body, want) in cases {
        let mut d = Decoder::for_encoding(Some(coding));
        assert_eq!(
            decode_all(&mut d, body).expect("cut body"),
            want,
            "{coding}"
        );
    }
}

#[test]
fn gzip_header_fields_are_skipped_byte_by_byte() {
    let mut enc = flate2::GzBuilder::new()
        .filename("name.txt")
        .comment("a comment")
        .extra(vec![1, 2, 3])
        .write(Vec::new(), Compression::fast());
    enc.write_all(b"with fields").expect("write");
    let body = enc.finish().expect("finish");
    let mut whole = Decoder::for_encoding(Some("gzip"));
    assert_eq!(
        decode_all(&mut whole, &body).expect("whole"),
        b"with fields"
    );
    let mut bytes = Decoder::for_encoding(Some("gzip"));
    let mut out = Vec::new();
    for b in &body {
        out.extend(bytes.push(std::slice::from_ref(b)).expect("byte"));
    }
    out.extend(bytes.finish().expect("end"));
    assert_eq!(out, b"with fields");
}

#[test]
fn a_gzip_bomb_stops_at_the_limit() {
    let bomb = gzip(&vec![0u8; 8 << 20]);
    assert!(bomb.len() < 64 * 1024);
    let mut d = Decoder::for_encoding(Some("gzip"));
    d.set_limit(1 << 20);
    assert!(decode_all(&mut d, &bomb).is_err());
    assert!(d.overflowed());
}

#[test]
fn a_zstd_bomb_stops_at_the_limit() {
    let bomb = zstd::encode_all(&vec![0u8; 8 << 20][..], 19).expect("zstd encode");
    let mut d = Decoder::for_encoding(Some("zstd"));
    d.set_limit(1 << 20);
    assert!(decode_all(&mut d, &bomb).is_err());
    assert!(d.overflowed());
}

#[test]
fn a_stacked_bomb_stops_at_every_stage() {
    let bomb = gzip(&gzip(&vec![0u8; 8 << 20]));
    let mut d = Decoder::for_encoding(Some("gzip,gzip"));
    d.set_limit(1 << 20);
    assert!(decode_all(&mut d, &bomb).is_err());
    assert!(d.overflowed());
}

#[test]
fn more_than_five_codings_are_refused() {
    let mut d = Decoder::for_encoding(Some("gzip,gzip,gzip,gzip,gzip,gzip"));
    let err = d.push(b"x").expect_err("refused");
    assert!(
        format!("{err:?}").contains("too many content-encodings in response: 6"),
        "{err}"
    );
    let mut five = Decoder::for_encoding(Some("identity-unknown"));
    assert_eq!(five.push(b"as is").expect("identity"), b"as is");
}
