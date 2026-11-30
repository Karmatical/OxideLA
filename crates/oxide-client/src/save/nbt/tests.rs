use super::*;
#[test]
fn tags_round_trip_java_strings() -> Result<()> {
    let root = Tag::Compound(vec![(
        "Data".into(),
        Tag::Compound(vec![
            ("RandomSeed".into(), Tag::Long(-173)),
            ("LevelName".into(), Tag::String("Wörld\0\u{1f600}".into())),
            (
                "Pos".into(),
                Tag::List(6, vec![Tag::Double(0.5), Tag::Double(64.)]),
            ),
            ("Empty".into(), Tag::List(1, vec![])),
            ("Blocks".into(), Tag::ByteArray(vec![1, 2, 3])),
            ("Health".into(), Tag::Short(20)),
        ]),
    )]);
    let mut bytes = Vec::new();
    write(&mut bytes, &root)?;
    // NUL is the two-byte C0 80 form, as in DataOutputStream.writeUTF.
    assert!(bytes.windows(2).any(|w| w == [0xc0, 0x80]));
    assert_eq!(read(&mut &bytes[..])?, root);
    assert_eq!(read_gzip(&write_gzip(&root)?)?, root);
    let data = root.compound("Data").unwrap();
    assert_eq!(
        (
            data.long("RandomSeed"),
            data.short("Health"),
            data.int("Missing")
        ),
        (-173, 20, 0)
    );
    assert_eq!(data.doubles("Pos"), [0.5, 64.]);
    Ok(())
}
