use super::ReadJavaExt;

#[test]
fn unpaired_surrogates_decode() {
    // "a", lone high surrogate, "b": an offline-mode name the server relays.
    let bytes = [0, 3, 0, 0x61, 0xd8, 0x3d, 0, 0x62];
    let text = (&bytes[..]).read_java_string16(16).unwrap();
    assert_eq!(text, "a\u{fffd}b");
}
