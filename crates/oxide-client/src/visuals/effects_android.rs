use crate::{
    geometry::BoundingBox,
    mesh::{self, Mesh, Vertex},
    targeting::BlockHit,
    terrain::Terrain,
};
use glam::{DVec3, Vec3};

pub struct Effects;

pub fn fishing_line(
    _m: &mut crate::mesh::Mesh,
    _eyes: DVec3,
    _yaw: f32,
    _pitch: f32,
    _body_yaw: f32,
    _swing: f32,
    _third_person: bool,
    _hook: DVec3,
) {}

impl Effects {
    pub fn new(_root: Option<&std::path::Path>, _installation: Option<&std::path::Path>, _enabled: bool) -> Self {
        Self
    }
    pub fn set_volumes(&mut self, _sound: u8, _music: u8) {}
    pub fn music_deadline(
        &self,
        _now: web_time::Instant,
        _paused: bool,
    ) -> Option<web_time::Instant> {
        None
    }
    pub fn update_music(&mut self, _paused: bool) {}
    pub fn advance(&mut self, _dt: f32) {}
    pub fn world(
        &mut self,
        _world: Option<(&Terrain, &crate::entities::Entities)>,
        _listener: DVec3,
        _paused: bool,
        _weather: (f32, bool),
    ) {}
    pub fn record(&mut self, _item: i32, _position: DVec3, _listener: DVec3) {}
    pub fn block_sound(&mut self, _id: u8, _hit: bool, _placed: bool, _position: DVec3, _listener: DVec3) {}
    pub fn event(&mut self, _sound: crate::sound_rules::Sound, _listener: DVec3) {}
    pub fn water_entry(&mut self, _entry: crate::visual_effects::WaterEntry, _listener: DVec3) {}
    pub fn ui_click(&mut self) {}
    pub fn trash_click(&mut self) {}
    pub fn projectile(&mut self, _item: u16, _has_arrow: bool, _position: DVec3, _listener: DVec3) {}
    pub fn activate(&mut self, _terrain: &Terrain, _pos: glam::IVec3, _listener: DVec3) {}
    pub fn fire_ignite(&mut self, _terrain: &Terrain, _pos: glam::IVec3, _listener: DVec3) {}
    pub fn listener(&mut self, _position: DVec3, _yaw: f32) {}
    pub fn sound(&mut self, _name: &str, _volume: f32, _pitch: f32, _position: DVec3, _listener: DVec3) {}
    pub fn build(
        &self,
        _terrain: &Terrain,
        _target: Option<BlockHit>,
        _cracks: Option<(BlockHit, u8)>,
        _forward: Vec3,
    ) -> Mesh {
        Mesh::default()
    }
}
