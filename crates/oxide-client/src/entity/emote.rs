//! Emotes: keyframed clips that pose the player model's bones over the vanilla animation.
//!
//! A clip is a JSON file (`format` 1). Times are in ticks (20 a second), angles in degrees and
//! offsets in model pixels, all in Minecraft's model axes: +Y is down, the face looks along -Z,
//! a negative X rotation lifts a limb forward.
//!
//! ```json
//! {
//!   "format": 1, "name": "Wave", "length": 40,
//!   "loop": false, "loop_start": 0, "fade_in": 3, "fade_out": 4,
//!   "cancel_on_move": true, "head_follows_look": true,
//!   "bones": {
//!     "right_arm": {
//!       "rot":   [{"t": 0, "v": [0, 0, 0]}, {"t": 6, "v": [0, 0, 115], "ease": "in_out"}],
//!       "pos":   [{"t": 0, "v": [0, 0, 0]}],
//!       "bend":  [{"t": 6, "v": [70, 90]}],
//!       "scale": [{"t": 0, "v": 1}]
//!     }
//!   }
//! }
//! ```
//!
//! Bones: `root` (the whole model, turning about the hips and growing from the feet), `torso`,
//! `head`, `right_arm`, `left_arm`, `right_leg`, `left_leg`. The head and the arms ride on the
//! torso's upper half.
//!
//! Channels:
//! - `rot`: pitch, yaw, roll. The torso's turns its box alone, as vanilla's sneak does.
//! - `pos`: an offset from where the bone sits.
//! - `bend` (torso and limbs): the fold halfway down the bone, as `[angle, turn, twist]`, the
//!   last two optional (a bare number is the angle). A positive angle is the natural fold:
//!   forearms forward, shins back, the torso bowing forward at the waist. `turn` swings the
//!   fold's hinge about the bone's length, so a torso turned 90 leans sideways. `twist` turns
//!   the folded half about that length: the torso's twists the shoulders over the hips.
//! - `scale` (root, head and limbs): `[x, y, z]`, or one number for all three, about the
//!   bone's pivot.
//!
//! A bone keeps its vanilla motion on every channel a clip leaves out, so a clip that only
//! keys an arm can play over a walk. The head's rotation adds to where the player looks,
//! unless `head_follows_look` is false. `ease` shapes the way into its key: `linear`, `in`,
//! `out`, `in_out` or `step`.
//!
//! Names this version does not know are skipped, so later clips still load here. Emotecraft's
//! own JSON files load too (`emotecraft`).

mod emotecraft;

use anyhow::{Context, Result, bail, ensure};
use serde_json::Value;
use std::{path::Path, sync::Arc};
use web_time::Instant;

pub const TICKS_PER_SECOND: f32 = 20.;
/// How long a one-shot clip's preview rests on its last pose before it replays, in ticks.
const PREVIEW_PAUSE: f32 = 12.;
const FORMAT: u64 = 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bone {
    Root,
    Head,
    Torso,
    RightArm,
    LeftArm,
    RightLeg,
    LeftLeg,
}
pub const BONES: usize = 7;
const BONE_NAMES: [(&str, Bone); BONES] = [
    ("root", Bone::Root),
    ("head", Bone::Head),
    ("torso", Bone::Torso),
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
    Scale,
}
impl Channel {
    /// The channel a bone has under this name, if it has one.
    fn named(name: &str, bone: Bone) -> Option<Self> {
        match name {
            "rot" => Some(Self::Rot),
            "pos" => Some(Self::Pos),
            "bend" if !matches!(bone, Bone::Root | Bone::Head) => Some(Self::Bend),
            "scale" if bone != Bone::Torso => Some(Self::Scale),
            _ => None,
        }
    }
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
    /// The fold's angle, its hinge's turn about the bone, and the folded half's twist.
    pub bend: Option<[f32; 3]>,
    pub scale: Option<[f32; 3]>,
}

/// A sampled clip with how far it has faded in (0 to 1).
#[derive(Clone, Copy, Debug)]
pub struct Pose {
    pub weight: f32,
    pub bones: [BonePose; BONES],
    /// Whether the head's rotation adds to where the player looks, or replaces it.
    pub head_follows_look: bool,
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
    pub head_follows_look: bool,
    tracks: Vec<Track>,
    /// The JSON the clip was read from, as it is sent to other players' clients.
    pub source: Arc<str>,
}
impl Clip {
    /// A clip from either format this client reads: its own, or Emotecraft's.
    pub fn parse(id: &str, text: &str) -> Result<Self> {
        let mut clip = Self::parse_json(id, text)?;
        clip.source = Arc::from(text);
        Ok(clip)
    }

    fn parse_json(id: &str, text: &str) -> Result<Self> {
        let json: Value = serde_json::from_str(text).context("Emote is not valid JSON")?;
        if json["emote"].is_object() {
            return emotecraft::import(id, &json).context("Emotecraft emote");
        }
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
                    let Some(channel) = Channel::named(channel_name, bone) else {
                        continue;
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
            name: json["name"]
                .as_str()
                .map_or_else(|| id.to_owned(), display_name),
            length,
            looping,
            loop_start,
            fade_in: number("fade_in", 3.)?,
            fade_out: number("fade_out", 4.)?,
            cancel_on_move: flag("cancel_on_move", true)?,
            head_follows_look: flag("head_follows_look", true)?,
            tracks,
            source: Arc::from(""),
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
            let value = track.sample(tick);
            let bone = &mut bones[track.bone as usize];
            match track.channel {
                Channel::Rot => bone.rot = Some(value.map(f32::to_radians)),
                Channel::Pos => bone.pos = Some(value),
                Channel::Bend => bone.bend = Some(value.map(f32::to_radians)),
                Channel::Scale => bone.scale = Some(value.map(|v| v.clamp(0.05, 8.))),
            }
        }
        bones
    }
}

/// A name as the wheel can draw it.
fn display_name(name: &str) -> String {
    name.chars()
        .filter(|c| !c.is_control() && *c != '§')
        .take(24)
        .collect()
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
            (Value::Number(number), Channel::Bend) => {
                value[0] = number.as_f64().unwrap_or(0.) as f32
            }
            (Value::Number(number), Channel::Scale) => {
                value = [number.as_f64().unwrap_or(1.) as f32; 3]
            }
            (Value::Array(list), _) => {
                let fits = match channel {
                    Channel::Bend => (1..=3).contains(&list.len()),
                    _ => list.len() == 3,
                };
                ensure!(
                    fits,
                    "key value needs {} numbers",
                    if channel == Channel::Bend {
                        "1 to 3"
                    } else {
                        "3"
                    }
                );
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
    /// A preview: shown at full weight, replaying a one-shot clip after a pause at its end.
    preview: bool,
}
impl Playing {
    pub fn new(clip: Arc<Clip>, now: Instant) -> Self {
        Self {
            clip,
            started: now,
            stopped: None,
            preview: false,
        }
    }

    /// The clip as the wheel shows it, running since `started`.
    pub fn preview(clip: Arc<Clip>, started: Instant) -> Self {
        Self {
            clip,
            started,
            stopped: None,
            preview: true,
        }
    }

    /// Starts fading out; the clip keeps moving until it is `finished`.
    pub fn stop(&mut self, now: Instant) {
        self.stopped.get_or_insert(now);
    }

    /// Whether `stop` was called: the clip is fading out.
    pub fn stopping(&self) -> bool {
        self.stopped.is_some()
    }

    fn ticks(&self, now: Instant) -> f32 {
        let ticks = now.saturating_duration_since(self.started).as_secs_f32() * TICKS_PER_SECOND;
        if self.preview && !self.clip.looping {
            ticks % (self.clip.length + PREVIEW_PAUSE)
        } else {
            ticks
        }
    }

    fn weight(&self, now: Instant) -> f32 {
        if self.preview {
            return 1.;
        }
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
        (!self.preview && !self.clip.looping && self.ticks(now) >= self.clip.length)
            || self.stopped.is_some_and(|stopped| {
                now.saturating_duration_since(stopped).as_secs_f32() * TICKS_PER_SECOND
                    >= self.clip.fade_out
            })
    }

    pub fn pose(&self, now: Instant) -> Pose {
        Pose {
            weight: self.weight(now),
            bones: self.clip.sample(self.ticks(now)),
            head_follows_look: self.clip.head_follows_look,
        }
    }
}

const BUILT_IN: [(&str, &str); 7] = [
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
    ("bow", include_str!("../../../../assets/emotes/bow.json")),
];

/// The clips the wheel offers: the built-in ones, then the player's own.
#[derive(Default)]
pub struct Library {
    pub clips: Vec<Arc<Clip>>,
    /// Why each file that did not load was skipped, for the wheel to show.
    pub problems: Vec<String>,
}
impl Library {
    pub fn built_in() -> Self {
        Self {
            clips: BUILT_IN
                .iter()
                .map(|(id, text)| Arc::new(Clip::parse(id, text).expect("built-in emote")))
                .collect(),
            problems: Vec::new(),
        }
    }

    /// The built-in clips with every `.json` in `folder`, in name order. A file named as a
    /// built-in clip takes its place; one that does not load is noted and skipped.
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
                Err(error) => library.problems.push(format!("{id}.json: {error:#}")),
            }
        }
        library
    }

    pub fn find(&self, id: &str) -> Option<&Arc<Clip>> {
        self.clips.iter().find(|clip| clip.id == id)
    }
}

#[cfg(test)]
mod tests;
