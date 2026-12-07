//! Sound: locating and decoding the game's audio, which sound a block or entity makes, and
//! where it plays.

pub mod audio_assets;
#[cfg(not(any(target_os = "android", target_arch = "wasm32")))]
pub mod legacy_vorbis;
#[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
pub mod sound_download;
pub mod sound_rules;
#[cfg(not(target_os = "android"))]
pub mod spatial_audio;
pub mod world_audio;
