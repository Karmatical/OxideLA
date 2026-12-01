use super::*;
use web_time::Duration;

const CLIP: &str = r#"{
    "format": 1, "name": "Test", "length": 20, "fade_in": 4, "fade_out": 4,
    "bones": {
        "right_arm": {
            "rot": [{"t": 0, "v": [0, 0, 0]}, {"t": 10, "v": [-90, 0, 40]}, {"t": 20, "v": [0, 0, 0]}],
            "bend": [{"t": 0, "v": 0}, {"t": 10, "v": [60, 90], "ease": "step"}]
        },
        "tail": {"rot": [{"t": 0, "v": [1, 2, 3]}]},
        "head": {"bend": [{"t": 0, "v": 10}], "glow": [{"t": 0, "v": [1, 2, 3]}]}
    }
}"#;

#[test]
fn built_in_emotes_load() {
    let library = Library::built_in();
    assert_eq!(library.clips.len(), BUILT_IN.len());
    for clip in &library.clips {
        assert!(!clip.name.is_empty());
        // A looping clip must come round to the pose it loops back to.
        if clip.looping {
            let (start, end) = (
                clip.sample(clip.loop_start),
                clip.sample(clip.length - 1e-3),
            );
            for (from, to) in start.iter().zip(&end) {
                for (a, b) in [(from.rot, to.rot), (from.pos, to.pos)] {
                    let (a, b) = (a.unwrap_or_default(), b.unwrap_or_default());
                    assert!(
                        a.iter().zip(b).all(|(a, b)| (a - b).abs() < 0.02),
                        "{} jumps where it loops",
                        clip.id
                    );
                }
            }
        }
    }
    assert_eq!(library.clips[0].id, "wave");
}

#[test]
fn keys_interpolate_and_unknown_names_are_skipped() {
    let clip = Clip::parse("test", CLIP).unwrap();
    // The tail bone, the head's bend and its glow channel belong to no version this one knows.
    assert_eq!(clip.tracks.len(), 2);
    let arm = clip.sample(5.)[Bone::RightArm as usize];
    let rot = arm.rot.unwrap();
    assert!((rot[0] - (-45_f32).to_radians()).abs() < 1e-5);
    assert!((rot[2] - 20_f32.to_radians()).abs() < 1e-5);
    // A step key holds the one before it until its own time.
    assert_eq!(arm.bend, Some([0., 0.]));
    let bend = clip.sample(10.)[Bone::RightArm as usize].bend.unwrap();
    assert!((bend[0] - 60_f32.to_radians()).abs() < 1e-5);
    assert!((bend[1] - 90_f32.to_radians()).abs() < 1e-5);
    assert_eq!(clip.sample(5.)[Bone::LeftArm as usize], BonePose::default());
    // Past its end a one-shot clip holds its last pose.
    assert_eq!(clip.sample(99.), clip.sample(20.));
}

#[test]
fn looping_clip_returns_to_its_loop_start() {
    let text = CLIP.replace(
        "\"length\": 20",
        "\"length\": 20, \"loop\": true, \"loop_start\": 10",
    );
    let clip = Clip::parse("test", &text).unwrap();
    assert_eq!(clip.sample(27.), clip.sample(17.));
    assert_eq!(
        clip.sample(5.),
        Clip::parse("test", CLIP).unwrap().sample(5.)
    );
}

#[test]
fn playing_fades_in_and_out() {
    let clip = Arc::new(Clip::parse("test", CLIP).unwrap());
    let start = Instant::now();
    let at = |ticks: f32| start + Duration::from_secs_f32(ticks / TICKS_PER_SECOND);
    let mut playing = Playing::new(clip, start);
    assert_eq!(playing.pose(at(0.)).weight, 0.);
    assert!((playing.pose(at(2.)).weight - 0.5).abs() < 1e-3);
    assert!((playing.pose(at(10.)).weight - 1.).abs() < 1e-6);
    // A one-shot clip is back at the vanilla pose as it ends.
    assert!(playing.pose(at(19.)).weight < 0.2);
    assert!(!playing.finished(at(19.)));
    assert!(playing.finished(at(20.)));
    // Stopped early, it fades over fade_out and then is done.
    playing.stop(at(10.));
    assert!((playing.pose(at(12.)).weight - 0.5).abs() < 1e-3);
    assert!(!playing.finished(at(13.)));
    assert!(playing.finished(at(14.1)));
}

#[test]
fn bad_clips_are_refused() {
    for (text, reason) in [
        ("{", "not valid JSON"),
        (r#"{"bones": {}}"#, "no format"),
        (r#"{"format": 2, "bones": {}}"#, "not supported"),
        (r#"{"format": 1, "bones": {"tail": {}}}"#, "moves no bone"),
        (
            r#"{"format": 1, "bones": {"head": {"rot": [{"t": 3, "v": [0, 0, 0]}, {"t": 1, "v": [0, 0, 0]}]}}}"#,
            "time order",
        ),
        (
            r#"{"format": 1, "bones": {"head": {"rot": [{"t": 0, "v": [0, 0]}]}}}"#,
            "needs 3 numbers",
        ),
        (
            r#"{"format": 1, "loop": true, "loop_start": 9, "length": 5, "bones": {"head": {"rot": [{"t": 0, "v": [0, 0, 0]}]}}}"#,
            "loop_start",
        ),
    ] {
        let error = format!("{:#}", Clip::parse("bad", text).unwrap_err());
        assert!(error.contains(reason), "{error} lacks {reason}");
    }
}
