//! Emotes: keyframed clips that pose the player model's bones over the vanilla animation.
//!
//! A clip is a JSON file (`format` 1). Times are in ticks (20 a second), angles in degrees and
//! offsets in model pixels, all in Minecraft's model axes: +Y is down, the face looks along -Z,
//! a negative X rotation lifts a limb forward.
//!
//! ```json
//! {
//!   "format": 1, "name": "Wave", "length": 40,
//!   "loop": false, "loop_start": 0, "fade_in": 3, "fade_out": 4, "cancel_on_move": true,
//!   "bones": {
//!     "right_arm": {
//!       "rot":  [{"t": 0, "v": [0, 0, 0]}, {"t": 6, "v": [0, 0, 115], "ease": "in_out"}],
//!       "pos":  [{"t": 0, "v": [0, 0, 0]}],
//!       "bend": [{"t": 6, "v": [70, 90]}]
//!     }
//!   }
//! }
//! ```
//!
//! Bones: `root` (the whole model, turning about the hips), `head`, `body`, `right_arm`,
//! `left_arm`, `right_leg`, `left_leg`. Channels: `rot` (pitch, yaw, roll), `pos` and, for limbs,
//! `bend` (the elbow's or knee's angle, then the turn of its hinge about the limb; a bare number
//! is the angle alone). A positive bend is the natural one: forearms fold forward, shins back.
//! A bone keeps its vanilla motion on every channel a clip leaves out, so a clip that only
//! keys an arm can play over a walk. The head's rotation adds to where the player looks.
//! `ease` shapes the way into its key: `linear`, `in`, `out`, `in_out` or `step`.
//!
//! Names this version does not know are skipped, so later clips still load here.

use anyhow::{Context, Result, bail, ensure};
use serde_json::Value;
use std::{path::Path, sync::Arc};
use web_time::Instant;

pub const TICKS_PER_SECOND: f32 = 20.;
const FORMAT: u64 = 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bone {
    Root,
    Head,
    Body,
    RightArm,
    LeftArm,
    RightLeg,
    LeftLeg,
}
pub const BONES: usize = 7;
const BONE_NAMES: [(&str, Bone); BONES] = [
    ("root", Bone::Root),
    ("head", Bone::Head),
    ("body", Bone::Body),
    ("right_arm", Bone::RightArm),
    ("left_arm", Bone::LeftArm),
    ("right_leg", Bone::RightLeg),
    ("left_leg", Bone::LeftLeg),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Channel {
    Rot,
    Pos,
    Bend,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Ease {
    Linear,
    In,
    Out,
    InOut,
    Step,
}
impl Ease {
    fn apply(self, t: f32) -> f32 {
        match self {
            Self::Linear => t,
            Self::In => t * t,
            Self::Out => 1. - (1. - t) * (1. - t),
            Self::InOut => t * t * (3. - 2. * t),
            Self::Step => 0.,
        }
    }
}

#[derive(Clone, Copy, Debug)]
struct Key {
    tick: f32,
    value: [f32; 3],
    ease: Ease,
}

#[derive(Clone, Debug)]
struct Track {
    bone: Bone,
    channel: Channel,
    /// In tick order, at least one.
    keys: Vec<Key>,
}
impl Track {
    fn sample(&self, tick: f32) -> [f32; 3] {
        let next = self.keys.partition_point(|key| key.tick <= tick);
        let Some(to) = self.keys.get(next) else {
            return self.keys[next - 1].value;
        };
        let Some(from) = next.checked_sub(1).map(|i| self.keys[i]) else {
            return to.value;
        };
        let t = to
            .ease
            .apply((tick - from.tick) / (to.tick - from.tick).max(f32::EPSILON));
        std::array::from_fn(|i| from.value[i] + (to.value[i] - from.value[i]) * t)
    }
}

/// What a clip asks of one bone at one moment; `None` leaves the vanilla motion alone.
/// Angles are in radians.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BonePose {
    pub rot: Option<[f32; 3]>,
    pub pos: Option<[f32; 3]>,
    /// The joint's angle, then its hinge's turn about the limb.
    pub bend: Option<[f32; 2]>,
}

/// A sampled clip with how far it has faded in (0 to 1).
#[derive(Clone, Copy, Debug)]
pub struct Pose {
    pub weight: f32,
    pub bones: [BonePose; BONES],
}
impl Pose {
    pub fn bone(&self, bone: Bone) -> &BonePose {
        &self.bones[bone as usize]
    }
}

#[derive(Clone, Debug)]
pub struct Clip {
    /// The file's stem, or the built-in's name.
    pub id: String,
    pub name: String,
    pub length: f32,
    pub looping: bool,
    /// Where a looping clip returns to, so it can have a lead-in.
    pub loop_start: f32,
    pub fade_in: f32,
    pub fade_out: f32,
    /// Walking, jumping or being pushed ends the clip.
    pub cancel_on_move: bool,
    tracks: Vec<Track>,
}
impl Clip {
    pub fn parse(id: &str, text: &str) -> Result<Self> {
        let json: Value = serde_json::from_str(text).context("Emote is not valid JSON")?;
        let format = json["format"].as_u64().context("Emote has no format")?;
        ensure!(
            format == FORMAT,
            "Emote format {format} is not supported (this client reads {FORMAT})"
        );
        let number = |key: &str, default: f32| -> Result<f32> {
            match &json[key] {
                Value::Null => Ok(default),
                value => value
                    .as_f64()
                    .map(|v| v as f32)
                    .filter(|v| v.is_finite() && *v >= 0.)
                    .with_context(|| format!("Emote {key} must be a number, 0 or more")),
            }
        };
        let flag = |key: &str, default: bool| -> Result<bool> {
            match &json[key] {
                Value::Null => Ok(default),
                value => value
                    .as_bool()
                    .with_context(|| format!("Emote {key} must be true or false")),
            }
        };
        let mut tracks = Vec::new();
        let mut last_key = 0_f32;
        if let Some(bones) = json["bones"].as_object() {
            for (bone_name, channels) in bones {
                let Some(&(_, bone)) = BONE_NAMES.iter().find(|(name, _)| name == bone_name) else {
                    continue;
                };
                let channels = channels
                    .as_object()
                    .with_context(|| format!("Emote bone {bone_name} must be an object"))?;
                for (channel_name, keys) in channels {
                    let channel = match channel_name.as_str() {
                        "rot" => Channel::Rot,
                        "pos" => Channel::Pos,
                        "bend"
                            if matches!(
                                bone,
                                Bone::RightArm | Bone::LeftArm | Bone::RightLeg | Bone::LeftLeg
                            ) =>
                        {
                            Channel::Bend
                        }
                        _ => continue,
                    };
                    let keys = parse_keys(keys, channel)
                        .with_context(|| format!("Emote track {bone_name}.{channel_name}"))?;
                    last_key = last_key.max(keys.last().map_or(0., |key| key.tick));
                    tracks.push(Track {
                        bone,
                        channel,
                        keys,
                    });
                }
            }
        }
        ensure!(!tracks.is_empty(), "Emote moves no bone this client knows");
        let length = number("length", last_key)?;
        ensure!(length > 0., "Emote length must be more than 0");
        let looping = flag("loop", false)?;
        let loop_start = number("loop_start", 0.)?;
        ensure!(
            !looping || loop_start < length,
            "Emote loop_start must be before its length"
        );
        Ok(Self {
            id: id.to_owned(),
            name: json["name"].as_str().map_or_else(
                || id.to_owned(),
                |name| name.chars().filter(|c| !c.is_control()).take(24).collect(),
            ),
            length,
            looping,
            loop_start,
            fade_in: number("fade_in", 3.)?,
            fade_out: number("fade_out", 4.)?,
            cancel_on_move: flag("cancel_on_move", true)?,
            tracks,
        })
    }

    /// The bones `ticks` after the clip began; a looping clip wraps, another holds its end.
    pub fn sample(&self, ticks: f32) -> [BonePose; BONES] {
        let tick = if self.looping && ticks >= self.length {
            self.loop_start + (ticks - self.loop_start) % (self.length - self.loop_start)
        } else {
            ticks.clamp(0., self.length)
        };
        let mut bones = [BonePose::default(); BONES];
        for track in &self.tracks {
            let [x, y, z] = track.sample(tick);
            let bone = &mut bones[track.bone as usize];
            match track.channel {
                Channel::Rot => bone.rot = Some([x, y, z].map(f32::to_radians)),
                Channel::Pos => bone.pos = Some([x, y, z]),
                Channel::Bend => bone.bend = Some([x, y].map(f32::to_radians)),
            }
        }
        bones
    }
}

fn parse_keys(keys: &Value, channel: Channel) -> Result<Vec<Key>> {
    let keys = keys.as_array().context("must be a list of keys")?;
    ensure!(!keys.is_empty(), "has no keys");
    let mut parsed: Vec<Key> = Vec::with_capacity(keys.len());
    for key in keys {
        let tick = key["t"].as_f64().context("key has no time t")? as f32;
        ensure!(tick.is_finite() && tick >= 0., "key time must be 0 or more");
        ensure!(
            parsed.last().is_none_or(|last| last.tick < tick),
            "keys must be in time order"
        );
        let mut value = [0.; 3];
        match (&key["v"], channel) {
            (Value::Number(angle), Channel::Bend) => value[0] = angle.as_f64().unwrap_or(0.) as f32,
            (Value::Array(list), _) => {
                let wanted = if channel == Channel::Bend { 2 } else { 3 };
                ensure!(list.len() == wanted, "key value needs {wanted} numbers");
                for (slot, number) in value.iter_mut().zip(list) {
                    *slot = number.as_f64().context("key value must be numbers")? as f32;
                }
            }
            _ => bail!("key has no value v"),
        }
        ensure!(
            value.iter().all(|v| v.is_finite()),
            "key value is out of range"
        );
        let ease = match key["ease"].as_str() {
            None | Some("linear") => Ease::Linear,
            Some("in") => Ease::In,
            Some("out") => Ease::Out,
            Some("in_out") => Ease::InOut,
            Some("step") => Ease::Step,
            // A later version's curve: the plain one is the closest this client has.
            Some(_) => Ease::Linear,
        };
        parsed.push(Key { tick, value, ease });
    }
    Ok(parsed)
}

/// A clip being played by one player.
#[derive(Clone, Debug)]
pub struct Playing {
    pub clip: Arc<Clip>,
    started: Instant,
    stopped: Option<Instant>,
}
impl Playing {
    pub fn new(clip: Arc<Clip>, now: Instant) -> Self {
        Self {
            clip,
            started: now,
            stopped: None,
        }
    }

    /// Starts fading out; the clip keeps moving until it is `finished`.
    pub fn stop(&mut self, now: Instant) {
        self.stopped.get_or_insert(now);
    }

    fn ticks(&self, now: Instant) -> f32 {
        now.saturating_duration_since(self.started).as_secs_f32() * TICKS_PER_SECOND
    }

    fn weight(&self, now: Instant) -> f32 {
        let ticks = self.ticks(now);
        let clip = &self.clip;
        let ramp = |elapsed: f32, fade: f32| {
            if fade <= 0. {
                1.
            } else {
                (elapsed / fade).clamp(0., 1.)
            }
        };
        let mut weight = ramp(ticks, clip.fade_in);
        if !clip.looping {
            weight = weight.min(ramp(clip.length - ticks, clip.fade_out));
        }
        if let Some(stopped) = self.stopped {
            let since = now.saturating_duration_since(stopped).as_secs_f32() * TICKS_PER_SECOND;
            weight = weight.min(1. - ramp(since, clip.fade_out));
        }
        // Smoothstep, so a pose eases in and out of the vanilla one.
        weight * weight * (3. - 2. * weight)
    }

    pub fn finished(&self, now: Instant) -> bool {
        (!self.clip.looping && self.ticks(now) >= self.clip.length)
            || self.stopped.is_some_and(|stopped| {
                now.saturating_duration_since(stopped).as_secs_f32() * TICKS_PER_SECOND
                    >= self.clip.fade_out
            })
    }

    pub fn pose(&self, now: Instant) -> Pose {
        Pose {
            weight: self.weight(now),
            bones: self.clip.sample(self.ticks(now)),
        }
    }
}

const BUILT_IN: [(&str, &str); 6] = [
    ("wave", include_str!("../../../../assets/emotes/wave.json")),
    ("clap", include_str!("../../../../assets/emotes/clap.json")),
    (
        "dance",
        include_str!("../../../../assets/emotes/dance.json"),
    ),
    ("sit", include_str!("../../../../assets/emotes/sit.json")),
    (
        "facepalm",
        include_str!("../../../../assets/emotes/facepalm.json"),
    ),
    (
        "shrug",
        include_str!("../../../../assets/emotes/shrug.json"),
    ),
];

/// The clips the wheel offers: the built-in ones, then the player's own.
#[derive(Default)]
pub struct Library {
    pub clips: Vec<Arc<Clip>>,
}
impl Library {
    pub fn built_in() -> Self {
        Self {
            clips: BUILT_IN
                .iter()
                .map(|(id, text)| Arc::new(Clip::parse(id, text).expect("built-in emote")))
                .collect(),
        }
    }

    /// The built-in clips with every `.json` in `folder`, in name order. A file named as a
    /// built-in clip takes its place; one that does not load is reported and skipped.
    pub fn load(folder: &Path) -> Self {
        let mut library = Self::built_in();
        let Ok(entries) = crate::fs::read_dir(folder) else {
            return library;
        };
        let mut files: Vec<_> = entries
            .filter_map(|entry| Some(entry.ok()?.path()))
            .filter(|path| {
                path.extension()
                    .is_some_and(|e| e.eq_ignore_ascii_case("json"))
            })
            .collect();
        files.sort();
        for path in files {
            let Some(id) = path.file_stem().and_then(|stem| stem.to_str()) else {
                continue;
            };
            let clip = crate::fs::read_to_string(&path)
                .context("Reading the file")
                .and_then(|text| Clip::parse(id, &text));
            match clip {
                Ok(clip) => {
                    let clip = Arc::new(clip);
                    match library.clips.iter_mut().find(|known| known.id == id) {
                        Some(known) => *known = clip,
                        None => library.clips.push(clip),
                    }
                }
                Err(error) => eprintln!("Emote {} was skipped: {error:#}", path.display()),
            }
        }
        library
    }
}

#[cfg(test)]
mod tests;
