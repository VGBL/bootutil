use super::*;

#[test]
fn segment_round_trip_checks_payload_integrity() {
    let payload = [0, 0, 2, 0x20, 1, 0x02, 2, 8];
    let mut segment = encode(&payload, "test").unwrap();
    assert_eq!(&segment[ALIGNMENT..], payload);
    segment[ALIGNMENT] ^= 1;
    assert!(validate(&segment).is_err());
}

#[test]
fn rejects_missing_or_invalid_vectors() {
    assert!(encode(&[], "test").is_err());
    assert!(encode(&[0, 0, 0, 0, 1, 0x02, 2, 8], "test").is_err());
    assert!(encode(&[0, 0, 2, 0x20, 1, 0x03, 2, 8], "test").is_err());
}
