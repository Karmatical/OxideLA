use super::*;

/// The same byte vectors `ChannelTest.framesRoundTrip` checks on the plugin's side.
#[test]
fn frames_match_the_plugin() -> Result<()> {
    assert_eq!(hello("ab")?, [0, 0, 0, 5, 0x01, 0, 2, b'a', b'b']);
    assert_eq!(server::emote_stopped(7), [0, 0, 0, 5, 0x11, 0, 0, 0, 7]);
    assert_eq!(emote_stop(), [0, 0, 0, 1, 0x11]);
    assert_eq!(server::welcome(), [0, 0, 0, 1, 0x02]);
    Ok(())
}

#[test]
fn emotes_round_trip() -> Result<()> {
    let clip = r#"{"format":1,"name":"Wävé","length":10,"bones":{}}"#;
    let bytes = server::emote_played(42, 1500, "wave", clip)?;
    let frame = read_frame(&mut &bytes[..], MAX_FRAME)?.expect("a frame");
    assert_eq!(
        decode(&frame)?,
        Some(Event::EmotePlayed {
            entity: 42,
            elapsed: Duration::from_millis(1500),
            id: "wave".into(),
            clip: clip.into(),
        })
    );
    let bytes = emote_play("wave", clip)?;
    let frame = read_frame(&mut &bytes[..], MAX_FRAME)?.expect("a frame");
    assert_eq!(
        server::read_emote_play(&frame)?,
        ("wave".into(), clip.into())
    );
    let bytes = server::emote_stopped(-3);
    let frame = read_frame(&mut &bytes[..], MAX_FRAME)?.expect("a frame");
    assert_eq!(decode(&frame)?, Some(Event::EmoteStopped { entity: -3 }));
    Ok(())
}

#[test]
fn stream_of_frames_ends_cleanly() -> Result<()> {
    let mut bytes = server::welcome();
    bytes.extend(server::emote_stopped(1));
    let mut read = &bytes[..];
    assert_eq!(read_frame(&mut read, MAX_FRAME)?.unwrap().kind, WELCOME);
    assert_eq!(read_frame(&mut read, MAX_FRAME)?.unwrap().kind, EMOTE_STOP);
    assert!(read_frame(&mut read, MAX_FRAME)?.is_none());
    // A frame cut short is an error, not a clean end.
    let cut = &server::emote_stopped(1)[..6];
    assert!(read_frame(&mut &cut[..], MAX_FRAME).is_err());
    assert!(read_frame(&mut &[0u8, 0][..], MAX_FRAME).is_err());
    Ok(())
}

#[test]
fn bad_frames_are_rejected() -> Result<()> {
    assert!(
        read_frame(&mut &[0u8, 0, 0, 0][..], MAX_FRAME).is_err(),
        "empty"
    );
    assert!(
        read_frame(&mut &[0x7f, 0, 0, 0, 0x10][..], MAX_FRAME).is_err(),
        "huge"
    );
    // An EMOTE_PLAY whose clip runs past the frame.
    let frame = Frame {
        kind: EMOTE_PLAY,
        payload: vec![0, 0, 0, 1, 0, 0, 0, 0, 0, 1, b'x', 0, 0, 0x10, 0],
    };
    assert!(decode(&frame).is_err());
    let frame = Frame {
        kind: EMOTE_PLAY,
        payload: [0, 0, 0, 1]
            .into_iter()
            .chain((-1_i32).to_be_bytes())
            .collect(),
    };
    assert!(decode(&frame).is_err(), "negative elapsed");
    // Unknown messages are skipped.
    let frame = Frame {
        kind: 0x7e,
        payload: vec![1, 2, 3],
    };
    assert_eq!(decode(&frame)?, None);
    assert!(emote_play(&"x".repeat(MAX_EMOTE_ID + 1), "{}").is_err());
    assert!(emote_play("x", &" ".repeat(MAX_CLIP + 1)).is_err());
    Ok(())
}
