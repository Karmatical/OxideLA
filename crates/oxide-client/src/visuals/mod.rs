//! Geometry for what stands in the world: entity and object models, special blocks, the held
//! item, particles, weather and effects.

pub mod ambient_particles;
#[cfg(not(target_os = "android"))]
pub mod effects;
#[cfg(target_os = "android")]
pub mod effects_android;
#[cfg(target_os = "android")]
pub use effects_android as effects;
pub mod entity_mesh;
pub mod entity_shadows;
pub mod equipment;
pub mod first_person;
pub mod lightning;
pub mod model_box;
pub mod nameplates;
pub mod object_mesh;
pub mod pistons;
pub mod spawners;
pub mod special_blocks;
pub mod view_overlays;
pub mod visual_effects;
pub mod weather;
