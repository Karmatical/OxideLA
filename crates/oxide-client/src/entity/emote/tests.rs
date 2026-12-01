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
    assert_eq!(arm.bend, Some([0.; 3]));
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

const EMOTECRAFT: &str = r#"{
    "version": 3, "name": "Imported", "author": "someone",
    "emote": {
        "beginTick": 2, "endTick": 20, "stopTick": 26, "degrees": true,
        "moves": [
            {"tick": 0, "rightArm": {"pitch": 0, "x": -5, "y": 2}},
            {"tick": 10, "easing": "EASEINOUTQUAD", "turn": 0,
             "rightArm": {"pitch": -90, "bend": 45, "axis": 90, "y": 1},
             "rightLeg": {"bend": 30, "x": -1.9, "y": 12, "z": 0.1},
             "torso": {"bend": 20},
             "body": {"y": 0.5, "yaw": 10},
             "head": {"pitch": 10},
             "rightItem": {"pitch": 50}},
            {"tick": 20, "rightArm": {"pitch": 0}}
        ]
    }
}"#;

#[test]
fn emotecraft_files_load_as_clips() {
    let clip = Clip::parse("imported", EMOTECRAFT).unwrap();
    assert_eq!(clip.name, "Imported");
    // It plays to stopTick, easing back to the vanilla pose from endTick.
    assert!(!clip.looping);
    assert_eq!((clip.length, clip.fade_in, clip.fade_out), (26., 2., 6.));
    // Its head angles are where the head points, not an addition to the player's look.
    assert!(!clip.head_follows_look);
    let near = |a: f32, b: f32| (a - b).abs() < 1e-3;
    let degrees = |a: f32| a.to_degrees();
    let at = clip.sample(10.);
    let arm = at[Bone::RightArm as usize];
    assert!(near(degrees(arm.rot.unwrap()[0]), -90.));
    // Positions there are the pivot itself: only the arm's rise of a pixel is an offset.
    assert_eq!(arm.pos, Some([0., -1., 0.]));
    let bend = arm.bend.unwrap();
    assert!(near(degrees(bend[0]), 45.) && near(degrees(bend[1]), 90.));
    // A leg folds the other way round here, and its resting pivot is no offset.
    let leg = at[Bone::RightLeg as usize];
    assert!(near(degrees(leg.bend.unwrap()[0]), -30.));
    assert!(leg.pos.unwrap().iter().all(|v| near(*v, 0.)));
    assert!(near(
        degrees(at[Bone::Torso as usize].bend.unwrap()[0]),
        20.
    ));
    // The whole player's moves are in blocks with Y up; here in pixels with Y down.
    let root = at[Bone::Root as usize];
    assert_eq!(root.pos, Some([0., -8., 0.]));
    assert!(near(degrees(root.rot.unwrap()[1]), -10.));
    // A keyframe's easing shapes the way out of it: linear into tick 10, eased after.
    let pitch = |ticks: f32| degrees(clip.sample(ticks)[Bone::RightArm as usize].rot.unwrap()[0]);
    assert!(near(pitch(5.), -45.));
    assert!(near(pitch(12.), -82.8));
    assert!(near(pitch(15.), -45.));
}

#[test]
fn emotecraft_loops_radians_and_old_versions() {
    let looped = EMOTECRAFT
        .replace("\"stopTick\": 26", "\"isLoop\": true, \"returnTick\": 10")
        .replace("\"degrees\": true", "\"degrees\": false")
        .replace("\"pitch\": -90", "\"pitch\": -1.5707964");
    let clip = Clip::parse("looped", &looped).unwrap();
    assert!(clip.looping);
    // endTick is the last tick played; the tick after it goes back to returnTick.
    assert_eq!((clip.length, clip.loop_start), (21., 10.));
    let pitch = |ticks: f32| clip.sample(ticks)[Bone::RightArm as usize].rot.unwrap()[0];
    assert!((pitch(10.).to_degrees() + 90.).abs() < 1e-3);
    assert!(
        (pitch(20.999) - pitch(10.)).abs() < 1e-2,
        "the loop must close"
    );
    assert!((pitch(31.) - pitch(20.)).abs() < 1e-4);
    // Before version 3 the torso was the whole player.
    let old = EMOTECRAFT
        .replace("\"version\": 3", "\"version\": 1")
        .replace("\"torso\": {\"bend\": 20}", "\"torso\": {\"roll\": 30}")
        .replace("\"body\": {\"y\": 0.5, \"yaw\": 10},", "");
    let clip = Clip::parse("old", &old).unwrap();
    let at = clip.sample(10.);
    assert_eq!(at[Bone::Torso as usize], BonePose::default());
    assert!((at[Bone::Root as usize].rot.unwrap()[2].to_degrees() - 30.).abs() < 1e-3);
    // A file with nothing this client can show is refused, with the reason.
    let error = Clip::parse("empty", r#"{"emote": {"endTick": 5, "moves": []}}"#).unwrap_err();
    assert!(format!("{error:#}").contains("moves no part"));
}

#[test]
fn scale_and_torso_channels_load() {
    let clip = Clip::parse(
        "big",
        r#"{"format": 1, "length": 10, "bones": {
            "head": {"scale": [{"t": 0, "v": 1}, {"t": 10, "v": [2, 3, 4]}]},
            "torso": {"bend": [{"t": 0, "v": [40, 90, 20]}], "scale": [{"t": 0, "v": 2}]},
            "root": {"scale": [{"t": 0, "v": 900}], "bend": [{"t": 0, "v": 5}]}
        }}"#,
    )
    .unwrap();
    let at = clip.sample(5.);
    assert_eq!(at[Bone::Head as usize].scale, Some([1.5, 2., 2.5]));
    let torso = at[Bone::Torso as usize];
    assert_eq!(torso.bend, Some([40_f32, 90., 20.].map(f32::to_radians)));
    // The torso has no scale and the root no bend; a scale is held within reason.
    assert_eq!(torso.scale, None);
    assert_eq!(at[Bone::Root as usize].bend, None);
    assert_eq!(at[Bone::Root as usize].scale, Some([8.; 3]));
}
