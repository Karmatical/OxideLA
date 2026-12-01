use super::*;

/// Converts the file named by OXIDE_EMOTE_IMPORT and writes the clip to OXIDE_EMOTE_OUT.
#[test]
#[ignore = "a developer tool: converts an animation file named in the environment"]
fn convert_from_environment() {
    let from = std::env::var("OXIDE_EMOTE_IMPORT").expect("OXIDE_EMOTE_IMPORT");
    let to = std::env::var("OXIDE_EMOTE_OUT").expect("OXIDE_EMOTE_OUT");
    let name = std::env::var("OXIDE_EMOTE_NAME").unwrap_or_else(|_| "Imported".into());
    let bytes = std::fs::read(&from).unwrap();
    let mut clip = crate::emote::import("imported", &name, &bytes).unwrap();
    // OXIDE_EMOTE_LOOP is how many ticks at the end are blended back to the start.
    if let Ok(blend) = std::env::var("OXIDE_EMOTE_LOOP") {
        clip.close_loop(
            blend
                .parse()
                .expect("OXIDE_EMOTE_LOOP is a number of ticks"),
        );
    }
    println!(
        "{} ticks, loops: {}, {} tracks, {} keys",
        clip.length,
        clip.looping,
        clip.tracks().len(),
        clip.tracks()
            .iter()
            .map(|track| track.keys().len())
            .sum::<usize>()
    );
    std::fs::write(to, clip.to_json(false)).unwrap();
}

#[test]
fn joints_are_known_by_the_names_rigs_give_them() {
    use Part::*;
    use Side::*;
    for (name, expected) in [
        ("upperarm_l", Some(Role::Arm(Left, Upper))),
        ("lowerarm_r", Some(Role::Arm(Right, Lower))),
        ("hand_l", Some(Role::Arm(Left, End))),
        ("thigh_r", Some(Role::Leg(Right, Upper))),
        ("calf_l", Some(Role::Leg(Left, Lower))),
        ("foot_r", Some(Role::Leg(Right, End))),
        ("mixamorig:LeftArm", Some(Role::Arm(Left, Upper))),
        ("mixamorig:RightForeArm", Some(Role::Arm(Right, Lower))),
        ("mixamorig:LeftUpLeg", Some(Role::Leg(Left, Upper))),
        ("mixamorig:RightLeg", Some(Role::Leg(Right, Lower))),
        ("LeftFoot", Some(Role::Leg(Left, End))),
        ("upper_arm.L", Some(Role::Arm(Left, Upper))),
        ("forearm.R", Some(Role::Arm(Right, Lower))),
        ("shin.L", Some(Role::Leg(Left, Lower))),
        ("Head", Some(Role::Head)),
        ("mixamorig:Head", Some(Role::Head)),
        // Helpers and the bones the player has none of.
        ("upperarm_twist_01_l", None),
        ("ik_hand_l", None),
        ("HeadTop_End", None),
        ("clavicle_l", None),
        ("mixamorig:LeftShoulder", None),
        ("index_01_l", None),
        ("spine_03", None),
        ("pelvis", None),
        // An arm with no side is nobody's.
        ("arm", None),
    ] {
        assert_eq!(role(name), expected, "{name}");
    }
}

/// A stick figure at rest in a T: Y up, facing +Z, so its left is +X. Legs are 10 long (5
/// and 5), arms 6 (3 and 3). Returns the joints and each one's place.
fn figure() -> (Vec<Joint>, Vec<Vec3>) {
    let listed: [(&str, Option<usize>, [f32; 3]); 15] = [
        ("mixamorig:Hips", None, [0., 10., 0.]),
        ("mixamorig:Spine", Some(0), [0., 15., 0.]),
        ("mixamorig:Head", Some(1), [0., 17., 0.]),
        ("mixamorig:LeftArm", Some(1), [2., 15., 0.]),
        ("mixamorig:LeftForeArm", Some(3), [5., 15., 0.]),
        ("mixamorig:LeftHand", Some(4), [8., 15., 0.]),
        ("mixamorig:RightArm", Some(1), [-2., 15., 0.]),
        ("mixamorig:RightForeArm", Some(6), [-5., 15., 0.]),
        ("mixamorig:RightHand", Some(7), [-8., 15., 0.]),
        ("mixamorig:LeftUpLeg", Some(0), [1., 10., 0.]),
        ("mixamorig:LeftLeg", Some(9), [1., 5., 0.]),
        ("mixamorig:LeftFoot", Some(10), [1., 0., 0.]),
        ("mixamorig:RightUpLeg", Some(0), [-1., 10., 0.]),
        ("mixamorig:RightLeg", Some(12), [-1., 5., 0.]),
        ("mixamorig:RightFoot", Some(13), [-1., 0., 0.]),
    ];
    (
        listed
            .iter()
            .map(|(name, parent, _)| Joint {
                name: (*name).to_owned(),
                parent: *parent,
            })
            .collect(),
        listed.iter().map(|(_, _, at)| Vec3::from(*at)).collect(),
    )
}

const LEFT_ARM: usize = 3;
const LEFT_ELBOW: usize = 4;
const LEFT_HAND: usize = 5;

fn pose(places: &[Vec3]) -> Vec<Mat4> {
    places
        .iter()
        .map(|at| Mat4::from_translation(*at))
        .collect()
}

/// The figure's motion over these poses, then the clip made of it.
fn clip_of(frames: Vec<Vec<Mat4>>) -> Clip {
    let (joints, rest) = figure();
    let motion = Motion {
        joints,
        rest: pose(&rest),
        frames,
        up: Vec3::Y,
    };
    retarget(&motion, "test", "Test").unwrap()
}

fn value(clip: &Clip, bone: Bone, channel: Channel, tick: f32) -> [f32; 3] {
    clip.value_at(Target::Bone(bone), channel, tick)
}

fn near(a: [f32; 3], b: [f32; 3]) -> bool {
    a.iter().zip(b).all(|(a, b)| (a - b).abs() < 0.05)
}

#[test]
fn a_t_pose_becomes_the_players_arms_held_out() {
    let (_, rest) = figure();
    // Three moments: the T it rests in, then the left arm hanging straight down, then that
    // arm with its elbow folded a quarter turn so the hand points forward.
    let mut down = rest.clone();
    down[LEFT_ELBOW] = rest[LEFT_ARM] + Vec3::new(0., -3., 0.);
    down[LEFT_HAND] = rest[LEFT_ARM] + Vec3::new(0., -6., 0.);
    let mut folded = down.clone();
    folded[LEFT_HAND] = down[LEFT_ELBOW] + Vec3::new(0., 0., 3.);
    // The upper arm turned from pointing along +X to pointing down: a quarter about Z.
    let turned = Mat4::from_rotation_z(-std::f32::consts::FRAC_PI_2);
    let hanging = |places: &[Vec3]| {
        let mut frame = pose(places);
        frame[LEFT_ARM] = Mat4::from_translation(places[LEFT_ARM]) * turned;
        frame
    };
    let clip = clip_of(vec![pose(&rest), hanging(&down), hanging(&folded)]);
    assert_eq!(clip.length, 2.);
    assert!(!clip.head_follows_look);
    // The player's arms hang at rest; held out sideways they are rolled a quarter turn,
    // each away from the body (the left arm is the model's +X).
    assert!(near(
        value(&clip, Bone::LeftArm, Channel::Rot, 0.),
        [0., 0., -90.]
    ));
    assert!(near(
        value(&clip, Bone::RightArm, Channel::Rot, 0.),
        [0., 0., 90.]
    ));
    // Hanging down is the player's own rest: no turn at all, and no bend.
    assert!(near(value(&clip, Bone::LeftArm, Channel::Rot, 1.), [0.; 3]));
    assert!(value(&clip, Bone::LeftArm, Channel::Bend, 1.)[0].abs() < 0.05);
    // The folded elbow is the natural bend, a quarter turn, with its hinge unturned.
    let bend = value(&clip, Bone::LeftArm, Channel::Bend, 2.);
    assert!(
        (bend[0] - 90.).abs() < 0.05 && bend[1].abs() < 0.05,
        "{bend:?}"
    );
    // Nothing else moved: the legs and the body have no tracks.
    for bone in [Bone::LeftLeg, Bone::RightLeg, Bone::Root, Bone::Torso] {
        for channel in [Channel::Rot, Channel::Bend, Channel::Pos] {
            assert!(
                clip.track(Target::Bone(bone), channel).is_none(),
                "{bone:?}"
            );
        }
    }
}

#[test]
fn the_body_travels_turns_and_bows_with_the_source() {
    let (_, rest) = figure();
    // The whole figure sunk two and a half units (a quarter of its legs: three of the
    // player's twelve pixels) and turned a quarter to its left.
    let turn = Mat4::from_rotation_y(std::f32::consts::FRAC_PI_2);
    let moved: Vec<Mat4> = rest
        .iter()
        .map(|at| {
            let about_hips = turn.transform_vector3(*at - rest[0]);
            Mat4::from_translation(rest[0] + about_hips - Vec3::Y * 2.5) * turn
        })
        .collect();
    // The chest and all above it bowed a quarter turn forward (about the figure's own X at
    // the hips, toward +Z), the hips and legs staying.
    let bow = Mat4::from_rotation_x(std::f32::consts::FRAC_PI_2);
    let bowed: Vec<Mat4> = rest
        .iter()
        .enumerate()
        .map(|(joint, at)| {
            if (1..9).contains(&joint) {
                Mat4::from_translation(rest[0] + bow.transform_vector3(*at - rest[0])) * bow
            } else {
                Mat4::from_translation(*at)
            }
        })
        .collect();
    let clip = clip_of(vec![pose(&rest), moved, bowed]);
    // Height is from the rest pose, in the player's pixels, with down positive.
    assert!(near(
        value(&clip, Bone::Root, Channel::Pos, 1.),
        [0., 3., 0.]
    ));
    assert!(near(value(&clip, Bone::Root, Channel::Pos, 0.), [0.; 3]));
    // A turn to the figure's left is a yaw of the whole body, and nothing else.
    let rot = value(&clip, Bone::Root, Channel::Rot, 1.);
    assert!(rot[0].abs() < 0.05 && rot[2].abs() < 0.05 && (rot[1].abs() - 90.).abs() < 0.05);
    assert!(value(&clip, Bone::Torso, Channel::Bend, 1.)[0].abs() < 0.05);
    // The arms rode the turn: against the chest they are still held out.
    assert!(near(
        value(&clip, Bone::LeftArm, Channel::Rot, 1.),
        [0., 0., -90.]
    ));
    // A bow is the torso's bend, forward, with the hips still.
    let bend = value(&clip, Bone::Torso, Channel::Bend, 2.);
    assert!(
        (bend[0] - 90.).abs() < 0.05 && bend[1].abs() < 0.05,
        "{bend:?}"
    );
    assert!(near(value(&clip, Bone::Root, Channel::Rot, 2.), [0.; 3]));
    assert!(near(value(&clip, Bone::Head, Channel::Rot, 2.), [0.; 3]));
}

#[test]
fn a_motion_that_ends_as_it_began_loops() {
    let (_, rest) = figure();
    let mut lifted = rest.clone();
    lifted[LEFT_ELBOW] = rest[LEFT_ARM] + Vec3::new(0., 3., 0.);
    lifted[LEFT_HAND] = rest[LEFT_ARM] + Vec3::new(0., 6., 0.);
    let up = |places: &[Vec3]| {
        let mut frame = pose(places);
        frame[LEFT_ARM] = Mat4::from_translation(places[LEFT_ARM])
            * Mat4::from_rotation_z(std::f32::consts::FRAC_PI_2);
        frame
    };
    assert!(clip_of(vec![pose(&rest), up(&lifted), pose(&rest)]).looping);
    assert!(!clip_of(vec![pose(&rest), pose(&rest), up(&lifted)]).looping);
    // A held pose needs only its two ends: the keys between them are dropped.
    let held = clip_of(vec![up(&lifted); 40]);
    let track = held
        .track(Target::Bone(Bone::LeftArm), Channel::Rot)
        .unwrap();
    assert_eq!(track.keys().len(), 2);
}

#[test]
fn skeletons_the_player_cannot_follow_are_refused() {
    let (mut joints, rest) = figure();
    joints[LEFT_ELBOW].name = "mixamorig:Whatever".into();
    let motion = Motion {
        joints,
        rest: pose(&rest),
        frames: vec![pose(&rest); 2],
        up: Vec3::Y,
    };
    let error = format!("{:#}", retarget(&motion, "x", "X").unwrap_err());
    assert!(error.contains("no left arm lower bone"), "{error}");
    let (joints, rest) = figure();
    let still = Motion {
        joints,
        rest: pose(&rest),
        frames: vec![pose(&rest)],
        up: Vec3::Y,
    };
    assert!(retarget(&still, "x", "X").is_err());
}
