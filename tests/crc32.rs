use mkv_element::io::blocking_impl::*;
use mkv_element::prelude::*;

// Reference CRCs calculated independently with Python's zlib.crc32.
#[test]
fn nested_crc_uses_normalized_bytes_without_caller_edits() {
    // SeekPosition = 1 stored as two bytes. Encoding reduces it to one.
    let input = [
        0xbf, 0x84, 0x38, 0x92, 0x21, 0x3c, 0x53, 0xab, 0x84, 0x15, 0x49, 0xa9, 0x66, 0x53, 0xac,
        0x82, 0, 1,
    ];
    let seek = Seek::decode_body(&mut input.as_slice()).unwrap();
    assert_eq!(seek.crc32, Some(Crc32(0x3c219238)));
    let head = SeekHead {
        crc32: Some(Crc32(0)),
        seek: vec![seek],
        ..Default::default()
    };
    let mut bytes = Vec::new();
    head.write_to(&mut bytes).unwrap();
    let result = SeekHead::read_from(&mut bytes.as_slice()).unwrap();
    assert_eq!(result.seek[0].crc32, Some(Crc32(0x7136fa56)));
    assert_eq!(result.crc32, Some(Crc32(0x3e7ccfca)));
}

#[test]
fn cluster_crc_includes_void_and_excludes_existing_buffer_contents() {
    let mut cluster = Cluster {
        timestamp: Timestamp(1),
        ..Default::default()
    };
    let mut bytes = Vec::new();
    cluster.encode_body(&mut bytes).unwrap();
    assert_eq!(bytes, [0xe7, 0x81, 1]);

    cluster.crc32 = Some(Crc32(0x067386ab));
    cluster.timestamp = Timestamp(2);
    cluster.void = Some(Void { size: 1 });
    cluster.encode_body(&mut bytes).unwrap();
    assert_eq!(
        &bytes[3..],
        [
            0xbf, 0x84, 0xfe, 0x5b, 0x6c, 0x1e, 0xe7, 0x81, 2, 0xec, 0x81, 0
        ]
    );
}

#[test]
fn checksum_only_body_preserves_presence() {
    let head = SeekHead {
        crc32: Some(Crc32(123)),
        ..Default::default()
    };
    let mut body = Vec::new();
    head.encode_body(&mut body).unwrap();
    assert_eq!(body, [0xbf, 0x84, 0, 0, 0, 0]);
    let decoded = SeekHead::decode_body(&mut body.as_slice()).unwrap();
    assert_eq!(decoded.crc32, Some(Crc32(0)));
}
