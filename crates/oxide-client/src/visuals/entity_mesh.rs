//! Classic cuboid skins and baseline model poses. Fine animation, armor, special
//! render passes and the remaining object models are separate parity work.
use crate::{
    assets::Skin,
    entities::{Entities, Entity, Kind, ModelAngles, animation_cos, animation_sin},
    mesh::{Mesh, Vertex},
};
use glam::{Mat4, Quat, Vec3};
use web_time::Instant;

pub fn skin_rectangle(skin: Skin, rect: [u8; 4]) -> u32 {
    let [u, v, w, h] = rect;
    debug_assert!(
        u < 64
            && v < 64
            && w > 0
            && h > 0
            && u16::from(u) + u16::from(w) <= 64
            && u16::from(v) + u16::from(h) <= 64
    );
    skin as u32
        | (u32::from(u) << 5)
        | (u32::from(v) << 11)
        | (u32::from(w) << 17)
        | (u32::from(h) << 23)
}

#[derive(Clone)]
struct Part {
    pivot: Vec3,
    min: Vec3,
    size: Vec3,
    uv: [u8; 2],
    rotation: Quat,
    inflation: f32,
    mirror: bool,
    /// An elbow or knee halfway down the box: the angle its lower half turns by, about this
    /// axis through the box's middle (Java box coordinates).
    bend: Option<(f32, Vec3)>,
}
impl Part {
    fn new(pivot: [f32; 3], min: [f32; 3], size: [f32; 3], uv: [u8; 2]) -> Self {
        Self {
            pivot: pivot.into(),
            min: min.into(),
            size: size.into(),
            uv,
            rotation: Quat::IDENTITY,
            inflation: 0.,
            mirror: false,
            bend: None,
        }
    }
    fn rotate(mut self, x: f32, y: f32, z: f32) -> Self {
        self.rotation = Quat::from_euler(glam::EulerRot::ZYX, z, y, x);
        self
    }
    fn java(pivot: [f32; 3], min: [f32; 3], size: [f32; 3], uv: [u8; 2]) -> Self {
        Self::new(
            [pivot[0], 24. - pivot[1], pivot[2]],
            [min[0], -min[1] - size[1], min[2]],
            size,
            uv,
        )
    }
    fn java_rotate(self, x: f32, y: f32, z: f32) -> Self {
        self.rotate(-x, y, -z)
    }
    fn mirror(mut self) -> Self {
        self.mirror = true;
        self
    }
    fn inflate(mut self, value: f32) -> Self {
        self.inflation = value;
        self
    }
    /// Folds the lower half by an emote's `[angle, hinge turn]`. `forward` is -1 for an arm,
    /// whose forearm folds toward the front, and 1 for a leg, whose shin folds back.
    fn bend(mut self, [angle, turn]: [f32; 2], forward: f32) -> Self {
        self.bend = (angle != 0.).then(|| (angle * forward, hinge(turn)));
        self
    }
}

/// A limb's hinge: the X axis, turned about the limb's length.
fn hinge(turn: f32) -> Vec3 {
    Vec3::new(turn.cos(), 0., -turn.sin())
}

/// Where a bent box's corner goes. The upper half stays, the lower half turns about the joint,
/// and the ring between them lies on the plane halfway, widened so both halves keep their
/// section (a mitre, held to 1.6 so a tight fold does not grow a spike).
fn bend_point(p: Vec3, joint: Vec3, axis: Vec3, angle: f32) -> Vec3 {
    let d = p - joint;
    if d.y < -1e-3 {
        return p;
    }
    if d.y > 1e-3 {
        return joint + Quat::from_axis_angle(axis, angle) * d;
    }
    let along = axis * d.dot(axis);
    let mitre = (1. / (angle * 0.5).cos().abs().max(1e-3)).min(1.6);
    joint + along + Quat::from_axis_angle(axis, angle * 0.5) * (d - along) * mitre
}

#[derive(Clone, Copy)]
enum Material {
    Skin(Skin),
    /// A skin drawn unlit, as opaque as the tint says.
    Glow(Skin),
    /// armor/power.png (64 by 32), its texture scrolled this far along both axes.
    Power(f32),
    SlimeShell,
    Player {
        layer: u32,
        modern: bool,
        slim: bool,
    },
    Color,
}
struct Builder<'a> {
    classic: bool,
    mesh: &'a mut Mesh,
    base: Vec3,
    rotation: Quat,
    scale: f32,
    stretch: Vec3,
    material: Material,
    tint: [f32; 3],
    angles: ModelAngles,
    /// An emote's move of the whole model, in model pixels with Y up from the feet.
    root: Option<Mat4>,
}
impl Builder<'_> {
    fn add(&mut self, part: Part) {
        let java_min = Vec3::new(part.min.x, -part.min.y - part.size.y, part.min.z);
        let (rotation, stretch, scale, root) = (self.rotation, self.stretch, self.scale, self.root);
        let place = |p: Vec3| {
            let local = part.pivot + part.rotation * Vec3::new(p.x, -p.y, p.z);
            let local = root.map_or(local, |root| root.transform_point3(local));
            let local = crate::model_box::living_basis(Vec3::new(local.x, -local.y, local.z));
            rotation * (local * stretch) * scale
        };
        let Some((angle, axis)) = part.bend else {
            // Transform the eight shared corners before duplicating them for face UVs and
            // lighting.
            for face in crate::model_box::cuboid_transformed(
                java_min,
                part.size,
                part.uv,
                part.inflation,
                part.mirror,
                place,
            ) {
                self.face(face);
            }
            return;
        };
        // A bent box: its four sides are cut at the joint, so each half keeps flat faces.
        let joint = java_min + part.size / 2.;
        let place = |p: Vec3| place(bend_point(p, joint, axis, angle));
        let faces =
            crate::model_box::cuboid(java_min, part.size, part.uv, part.inflation, part.mirror);
        for (index, face) in faces.into_iter().enumerate() {
            // Face order is +X, -X, -Y, +Y, -Z, +Z: the two ends stay whole.
            if matches!(index, 2 | 3) {
                self.face(crate::model_box::Face {
                    corners: face.corners.map(place),
                    ..face
                });
                continue;
            }
            // Corners 0 and 3, and 1 and 2, are above one another.
            let (c, uv) = (face.corners, face.uv);
            let middle = [(c[0] + c[3]) / 2., (c[1] + c[2]) / 2.];
            let middle_uv = [0, 1].map(|i: usize| {
                let other = uv[3 - i];
                [(uv[i][0] + other[0]) / 2., (uv[i][1] + other[1]) / 2.]
            });
            self.face(crate::model_box::Face {
                corners: [c[0], c[1], middle[1], middle[0]].map(place),
                uv: [uv[0], uv[1], middle_uv[1], middle_uv[0]],
                rect: face.rect,
            });
            self.face(crate::model_box::Face {
                corners: [middle[0], middle[1], c[2], c[3]].map(place),
                uv: [middle_uv[0], middle_uv[1], uv[2], uv[3]],
                rect: face.rect,
            });
        }
    }

    /// The frame equipment hangs in: Java model coordinates (Y down, 24 at the feet) to the
    /// world, as RenderLiving's basis and ModelRenderer.postRender have it.
    fn java_frame(&self) -> Mat4 {
        let frame = Mat4::from_translation(self.base)
            * Mat4::from_quat(self.rotation)
            * Mat4::from_scale(Vec3::new(-self.scale, -self.scale, self.scale))
            * Mat4::from_translation(Vec3::new(0., -24., 0.));
        match self.root {
            Some(root) => {
                // Java coordinates and the root's mirror each other about Y = 12.
                let flip = Mat4::from_translation(Vec3::new(0., 24., 0.))
                    * Mat4::from_scale(Vec3::new(1., -1., 1.));
                frame * flip * root * flip
            }
            None => frame,
        }
    }

    fn face(&mut self, face: crate::model_box::Face) {
        let (tile, mode) = match self.material {
            Material::Skin(skin) => (skin_rectangle(skin, face.rect), 3.),
            Material::Glow(skin) => (skin_rectangle(skin, face.rect), 48.),
            Material::Power(_) => (Skin::Power as u32, 45.),
            Material::SlimeShell => (skin_rectangle(Skin::Slime, face.rect), 35.),
            Material::Color => (0, 2.),
            Material::Player { layer, .. } => (layer, 15.),
        };
        let local_positions = face.corners;
        let normal = (local_positions[1] - local_positions[0])
            .cross(local_positions[2] - local_positions[0])
            .normalize();
        let shade = crate::lighting::model_light(normal);
        let base = self.mesh.vertices.len() as u32;
        for (local_position, mut uv) in local_positions.into_iter().zip(face.uv) {
            if matches!(self.material, Material::Player { .. }) {
                let [u, v, w, h] = face.rect.map(f32::from);
                uv = [(u + uv[0] * w) / 64., (v + uv[1] * h) / 64.];
            }
            if let Material::Power(scroll) = self.material {
                let [u, v, w, h] = face.rect.map(f32::from);
                uv = [
                    (u + uv[0] * w) / 64. + scroll,
                    (v + uv[1] * h) / 32. + scroll,
                ];
            }
            let position = self.base + local_position;
            self.mesh.vertices.push(Vertex {
                #[cfg(debug_assertions)]
                prism: Default::default(),
                position_low: [0.; 3],
                position: position.to_array(),
                uv,
                tint: self.tint,
                shade,
                mode,
                tile,
            });
        }
        self.mesh
            .indices
            .extend([base, base + 1, base + 2, base, base + 2, base + 3]);
    }
}

struct BipedPose {
    body: [f32; 3],
    arms: [[f32; 3]; 2],
    arm_pivots: [[f32; 3]; 2],
    legs: [[f32; 3]; 2],
    leg_pivots: [[f32; 3]; 2],
    head_y: f32,
    head: [f32; 2],
    body_y: f32,
    /// What an emote adds to the vanilla pose; all zero without one.
    emote: EmotePose,
}

/// The parts of a pose only an emote sets: elbow and knee bends (`[angle, hinge turn]`, right
/// then left) and the whole model's offset and turn about the hips, in Java's axes.
#[derive(Clone, Copy, Default)]
struct EmotePose {
    arm_bends: [[f32; 2]; 2],
    leg_bends: [[f32; 2]; 2],
    root: Option<([f32; 3], [f32; 3])>,
}
impl EmotePose {
    /// The root's move in model pixels with Y up from the feet, as `Builder::root` takes it.
    fn root_matrix(&self) -> Option<Mat4> {
        let ([x, y, z], [pitch, yaw, roll]) = self.root?;
        let hips = Vec3::new(0., 12., 0.);
        Some(
            Mat4::from_translation(Vec3::new(x, -y, z) + hips)
                * Mat4::from_quat(Quat::from_euler(glam::EulerRot::ZYX, -roll, yaw, -pitch))
                * Mat4::from_translation(-hips),
        )
    }
}

/// The right arm's elbow in Java box coordinates, where a held item turns with the forearm.
const ARM_JOINT: Vec3 = Vec3::new(-1., 4., 0.);

/// Blends a playing emote over the vanilla pose by its weight. Limbs and the body turn to the
/// clip's angles; the head's are added to where the player looks; offsets and bends are added.
fn apply_emote(pose: &mut BipedPose, emote: &crate::emote::Pose) {
    use crate::emote::Bone;
    let w = emote.weight;
    if w <= 0. {
        return;
    }
    let turn = |angles: &mut [f32; 3], bone: Bone| {
        if let Some(target) = emote.bone(bone).rot {
            for (angle, target) in angles.iter_mut().zip(target) {
                *angle += (target - *angle) * w;
            }
        }
    };
    let shift = |pivot: &mut [f32; 3], bone: Bone| {
        if let Some(offset) = emote.bone(bone).pos {
            for (value, offset) in pivot.iter_mut().zip(offset) {
                *value += offset * w;
            }
        }
    };
    let bend = |bone: Bone| {
        emote
            .bone(bone)
            .bend
            .map_or([0.; 2], |[angle, turn]| [angle * w, turn])
    };
    for (i, bone) in [Bone::RightArm, Bone::LeftArm].into_iter().enumerate() {
        turn(&mut pose.arms[i], bone);
        shift(&mut pose.arm_pivots[i], bone);
        pose.emote.arm_bends[i] = bend(bone);
    }
    for (i, bone) in [Bone::RightLeg, Bone::LeftLeg].into_iter().enumerate() {
        turn(&mut pose.legs[i], bone);
        shift(&mut pose.leg_pivots[i], bone);
        pose.emote.leg_bends[i] = bend(bone);
    }
    turn(&mut pose.body, Bone::Body);
    if let Some([_, y, _]) = emote.bone(Bone::Body).pos {
        pose.body_y += y * w;
    }
    let head = emote.bone(Bone::Head);
    if let Some([pitch, yaw, _]) = head.rot {
        pose.head[0] += pitch * w;
        pose.head[1] += yaw * w;
    }
    if let Some([_, y, _]) = head.pos {
        pose.head_y += y * w;
    }
    let root = emote.bone(Bone::Root);
    if root.rot.is_some() || root.pos.is_some() {
        pose.emote.root = Some((
            root.pos.unwrap_or_default().map(|v| v * w),
            root.rot.unwrap_or_default().map(|v| v * w),
        ));
    }
}

#[cfg(test)]
pub fn build(entities: &Entities, now: Instant, time: f32) -> Mesh {
    build_world(entities, now, time, None, glam::DVec3::ZERO)
}

/// Subtract the view origin in double precision before adding small model parts.
/// RenderManager does the same subtraction before calling the Java entity renderer.
#[cfg(test)]
pub fn build_world(
    entities: &Entities,
    now: Instant,
    time: f32,
    terrain: Option<&crate::terrain::Terrain>,
    origin: glam::DVec3,
) -> Mesh {
    build_world_view(entities, now, time, terrain, origin, Vec3::NEG_Z)
}

#[cfg(test)]
pub fn build_world_view(
    entities: &Entities,
    now: Instant,
    time: f32,
    terrain: Option<&crate::terrain::Terrain>,
    origin: glam::DVec3,
    view: Vec3,
) -> Mesh {
    build_world_appearance(entities, now, time, terrain, origin, view, None)
}

pub fn build_world_appearance(
    entities: &Entities,
    now: Instant,
    time: f32,
    terrain: Option<&crate::terrain::Terrain>,
    origin: glam::DVec3,
    view: Vec3,
    appearances: Option<&crate::player_appearance::Appearances>,
) -> Mesh {
    let mut mesh = build_filtered(
        entities.tracked.values(),
        now,
        time,
        terrain,
        origin,
        view,
        appearances,
    );
    append_pickups(&mut mesh, entities, now, terrain, origin, view);
    mesh
}

/// Cull before building cuboids, sampling light or allocating vertices. Bounds
/// are deliberately generous for animated limbs, capes, giants and oversized slimes.
fn visibility_bounds(
    entity: &Entity,
    now: Instant,
    origin: glam::DVec3,
) -> crate::render_scene::Bounds {
    let radius = match entity.kind {
        Kind::Mob(56) => 8.,
        Kind::Mob(53) => 16.,
        Kind::Mob(55) => f32::from(entity.byte(16).max(1)) * 0.6 + 3.,
        _ => 6.,
    };
    let center = (entity.sleeping.map_or_else(
        || entity.transform(now).0,
        |bed| bed.as_dvec3() + glam::DVec3::splat(0.5),
    ) - origin)
        .as_vec3();
    crate::render_scene::Bounds {
        min: center - Vec3::splat(radius),
        max: center + Vec3::splat(radius),
    }
}

// Entity.isInRangeToRenderDist: Beta draws an entity within 64 average box edges,
// 10x for other players and 4x for thrown objects and fishing hooks.
fn in_render_range(entity: &Entity, position: glam::DVec3, origin: glam::DVec3) -> bool {
    let size = match crate::targeting::entity_bounds(&entity.kind, entity.byte(16), position) {
        Some(bounds) => bounds.size(),
        None => match entity.kind {
            Kind::Item { .. } | Kind::Object { kind: 61 | 62 | 90 } => glam::DVec3::splat(0.25),
            Kind::Object { kind: 60 } => glam::DVec3::splat(0.5),
            Kind::Object { kind: 63 } => glam::DVec3::ONE,
            _ => return true,
        },
    };
    let weight = match entity.kind {
        Kind::Player(_) => 10.,
        Kind::Object {
            kind: 61 | 62 | 63 | 90,
        } => 4.,
        _ => 1.,
    };
    let range = (size.x + size.y + size.z) / 3. * 64. * weight;
    position.distance_squared(origin) < range * range
}

pub fn build_visible_world(
    entities: &Entities,
    now: Instant,
    time: f32,
    terrain: Option<&crate::terrain::Terrain>,
    camera: &crate::camera::Camera,
    size: (u32, u32),
    appearances: Option<&crate::player_appearance::Appearances>,
) -> (Mesh, usize) {
    let origin = camera.precise_position();
    let frustum = crate::render_scene::Frustum::new(
        camera.relative_matrix(size.0 as f32 / size.1.max(1) as f32),
    );
    let mut visible = 0;
    let filtered = entities.tracked.values().filter(|entity| {
        let keep = entity.byte(0) & 0x20 == 0
            && entity.item_group != crate::entities::ItemGroup::Joined
            && in_render_range(entity, entity.transform(now).0, origin)
            && frustum.contains(visibility_bounds(entity, now, origin));
        visible += usize::from(keep);
        keep
    });
    let mut mesh = build_filtered(
        filtered,
        now,
        time,
        terrain,
        origin,
        camera.forward(),
        appearances,
    );
    append_pickups(&mut mesh, entities, now, terrain, origin, camera.forward());
    if let Some(terrain) = terrain {
        crate::spawners::append(&mut mesh, terrain, now, origin);
    }
    if let Some(terrain) = terrain {
        crate::pistons::append(&mut mesh, terrain, now, origin);
    }
    (mesh, visible)
}

fn build_filtered<'a>(
    entities: impl Iterator<Item = &'a Entity>,
    now: Instant,
    time: f32,
    terrain: Option<&crate::terrain::Terrain>,
    origin: glam::DVec3,
    view: Vec3,
    appearances: Option<&crate::player_appearance::Appearances>,
) -> Mesh {
    let mut mesh = Mesh::default();
    for entity in entities {
        if entity.byte(0) & 0x20 != 0
            || entity.projectile.hidden
            || entity.item_group == crate::entities::ItemGroup::Joined
        {
            continue;
        }
        if crate::object_mesh::append_entity(&mut mesh, entity, now, terrain, origin, view) {
            append_fire(&mut mesh, entity, now, origin, view);
            continue;
        }
        let (base, rotation) = crate::entity_pose::frame(entity, terrain, now, origin);
        let angles = entity.model_angles(now);
        let skin = match &entity.kind {
            Kind::Player(_) => Skin::Player,
            Kind::Mob(id) => match id {
                48 | 49 => Skin::Player,
                50 => Skin::Creeper,
                51 => Skin::Skeleton,
                52 => Skin::Spider,
                53 | 54 => Skin::Zombie,
                55 => Skin::Slime,
                56 => {
                    if entity.byte(16) != 0 {
                        Skin::GhastFire
                    } else {
                        Skin::Ghast
                    }
                }
                57 => Skin::PigZombie,
                90 => Skin::Pig,
                91 => Skin::Sheep,
                92 => Skin::Cow,
                93 => Skin::Chicken,
                94 => Skin::Squid,
                95 => {
                    if entity.byte(16) & 2 != 0 {
                        Skin::WolfAngry
                    } else if entity.byte(16) & 4 != 0 {
                        Skin::WolfTame
                    } else {
                        Skin::Wolf
                    }
                }
                _ => Skin::Player,
            },
            _ => Skin::Player,
        };
        let mut tint = [1.; 3];
        let brightness = terrain.map_or(1., |terrain| {
            crate::lighting::entity_brightness(terrain, entity)
        });
        tint = tint.map(|c| c * brightness);
        let start = mesh.vertices.len();
        let mut b = Builder {
            classic: if let Kind::Player(name) = &entity.kind {
                appearances
                    .and_then(|a| a.look(name))
                    .is_some_and(|look| look.classic)
            } else {
                false
            },
            mesh: &mut mesh,
            base,
            rotation,
            scale: 1. / 16.,
            stretch: Vec3::ONE,
            material: if let Kind::Player(name) = &entity.kind {
                appearances
                    .and_then(|a| a.look(name))
                    .map_or(Material::Skin(skin), |look| Material::Player {
                        layer: look.layer,
                        modern: look.modern,
                        slim: look.slim,
                    })
            } else {
                Material::Skin(skin)
            },
            tint,
            angles,
            root: None,
        };
        let swing = entity.swing_pair(now);
        match &entity.kind {
            Kind::Player(name) => {
                if name.is_empty() {
                    continue;
                }
                biped(&mut b, entity, swing, false, false, now);
                if let Some(look) = appearances.and_then(|a| a.look(name))
                    && look.cape
                {
                    b.material = Material::Player {
                        layer: look.layer + 1,
                        modern: false,
                        slim: false,
                    };
                    let amount = entity.limb_pose(now).1;
                    let tilt = (6. + amount * 30. + if entity.byte(0) & 2 != 0 { 25. } else { 0. })
                        .to_radians();
                    let pivot = if b.classic {
                        let pose = biped_pose(b.angles, entity, swing, false, now, true);
                        [0., pose.body_y + 1., 2.1]
                    } else {
                        [0., 0., 2.]
                    };
                    let mut cape = Part::java(pivot, [-5., 0., -1.], [10., 16., 1.], [0, 0]);
                    // RenderPlayer applies the outer X rotation before the final
                    // Y flip (unlike ModelRenderer's own Euler order).
                    cape.rotation =
                        Quat::from_rotation_x(-tilt) * Quat::from_rotation_y(std::f32::consts::PI);
                    b.add(cape);
                }
            }
            // RenderManager: Mob/Monster inherit the default living biped and char texture.
            Kind::Mob(48 | 49) => biped(&mut b, entity, swing, false, false, now),
            Kind::Mob(51) => biped(&mut b, entity, swing, true, true, now),
            Kind::Mob(53 | 54 | 57) => {
                if matches!(entity.kind, Kind::Mob(53)) {
                    b.scale *= 6.;
                }
                biped(&mut b, entity, swing, true, false, now);
            }
            Kind::Mob(id @ 90..=92) => quadruped(&mut b, entity, swing, *id),
            Kind::Mob(50) => {
                // RenderCreeper.updateCreeperScale: it bulges as the fuse burns, with a tremble.
                let flash = entity.mob_animation.flash(entity.partial_tick(now));
                let tremble = 1. + crate::entities::animation_sin(flash * 100.) * flash * 0.01;
                let mut swell = flash.clamp(0., 1.);
                swell *= swell;
                swell *= swell;
                let across = (1. + swell * 0.4) * tremble;
                b.stretch = Vec3::new(across, (1. + swell * 0.1) / tremble, across);
                creeper(&mut b, swing, 0.);
                // RenderCreeper.func_27006_a: a powered creeper's second pass, grown by 2 in
                // armor/power.png scrolling 0.01 a tick, added at half brightness, unlit. The
                // renderer draws mode 45 with the lightning's additive blend.
                if entity.byte(17) == 1 {
                    let ticks = now.saturating_duration_since(entity.created).as_secs_f32() * 20.;
                    b.material = Material::Power(ticks * 0.01);
                    b.tint = [0.5; 3];
                    creeper(&mut b, swing, 2.);
                }
            }
            Kind::Mob(52) => spider(&mut b, entity, now),
            Kind::Mob(93) => chicken(&mut b, entity, swing, time),
            Kind::Mob(95) => wolf(&mut b, entity, swing, now),
            Kind::Mob(55) => {
                let size = f32::from(entity.byte(16).max(1));
                let squish =
                    entity.mob_animation.squish(entity.partial_tick(now)) / (size * 0.5 + 1.);
                let inverse = 1. / (squish + 1.);
                b.scale *= size;
                b.stretch = Vec3::new(inverse, 1. / inverse, inverse);
                b.add(Part::java([0.; 3], [-3., 17., -3.], [6.; 3], [0, 16]));
                b.add(Part::java([0.; 3], [-3.25, 18., -3.5], [2.; 3], [32, 0]));
                b.add(Part::java([0.; 3], [1.25, 18., -3.5], [2.; 3], [32, 4]));
                b.add(Part::java([0.; 3], [0., 21., -3.5], [1.; 3], [32, 8]));
                b.material = Material::SlimeShell;
                b.add(Part::java([0.; 3], [-4., 16., -4.], [8.; 3], [0, 0]));
            }
            Kind::Mob(56) => {
                b.scale *= 4.5; // RenderGhast with the multiplayer attack counter at zero.
                b.add(Part::java(
                    [0., 8., 0.],
                    [-8., -8., -8.],
                    [16., 16., 16.],
                    [0, 0],
                ));
                let mut random = crate::biome::JavaRandom::new(1660);
                let age = now.saturating_duration_since(entity.created).as_secs_f32() * 20.;
                for i in 0..9 {
                    let length = (8 + random.int(7)) as f32;
                    b.add(
                        Part::java(
                            [
                                ((i % 3) as f32 - (i / 3 % 2) as f32 * 0.5 - 0.75) * 5.,
                                15.,
                                (i / 3) as f32 * 5. - 5.,
                            ],
                            [-1., 0., -1.],
                            [2., length, 2.],
                            [0, 0],
                        )
                        .java_rotate(
                            0.4 + animation_sin(age * 0.3 + i as f32) * 0.2,
                            0.,
                            0.,
                        ),
                    );
                }
            }
            Kind::Mob(94) => {
                let [tentacle, pitch, roll] = entity.mob_animation.squid(entity.partial_tick(now));
                // RenderSquid rotates around a point half a block above the entity,
                // then translates the living-model origin down by 1.2 blocks.
                b.rotation *= Quat::from_rotation_x(pitch) * Quat::from_rotation_y(roll);
                b.base += Vec3::Y * 0.5 + b.rotation * Vec3::new(0., -1.2, 0.);
                b.add(Part::java(
                    [0., 8., 0.],
                    [-6., -8., -6.],
                    [12., 16., 12.],
                    [0, 0],
                ));
                for i in 0..8 {
                    let angle = i as f32 * std::f32::consts::TAU / 8.;
                    b.add(
                        Part::java(
                            [angle.cos() * 5., 15., angle.sin() * 5.],
                            [-1., 0., -1.],
                            [2., 18., 2.],
                            [48, 0],
                        )
                        .java_rotate(
                            tentacle,
                            -angle + std::f32::consts::FRAC_PI_2,
                            0.,
                        ),
                    );
                }
            }
            Kind::Item { .. } | Kind::Painting { .. } | Kind::Object { .. } => {}
            Kind::Mob(_) => {
                b.material = Material::Color;
                b.tint = [0.8, 0.3, 0.8];
                b.add(Part::new(
                    [0., 8., 0.],
                    [-4., -8., -4.],
                    [8., 16., 8.],
                    [0, 0],
                ));
            }
        }
        if matches!(entity.kind, Kind::Player(_) | Kind::Mob(51 | 53 | 54 | 57)) {
            held_equipment(&mut b, entity, now);
            let stacks = [
                entity.equipment[4],
                entity.equipment[3],
                entity.equipment[2],
                entity.equipment[1],
            ];
            armor(&mut b, &stacks, entity, now);
        }
        // RenderCreeper.updateCreeperColorMultiplier: white every other tenth of the fuse, up to
        // a fifth opaque, carried in the mode's thousands for the shader.
        let white = match entity.kind {
            Kind::Mob(50) => {
                let flash = entity.mob_animation.flash(entity.partial_tick(now));
                if (flash * 10.) as i32 % 2 == 0 {
                    0
                } else {
                    ((flash * 0.2 * 255.) as i32).clamp(0, 255)
                }
            }
            _ => 0,
        };
        let hurt = entity.hurt(now);
        if hurt || white > 0 {
            for vertex in &mut mesh.vertices[start..] {
                if vertex.mode == 3. || (vertex.mode == 15. && vertex.tile.is_multiple_of(2)) {
                    if hurt {
                        vertex.mode += 64.;
                    }
                    vertex.mode += 1024. * white as f32;
                }
            }
        }
        #[cfg(debug_assertions)]
        if let Some(light) = terrain.and_then(|terrain| {
            let sample = (entity.current_position() + glam::DVec3::Y * 0.5)
                .floor()
                .as_ivec3();
            terrain.prism_light(sample)
        }) {
            let light = light.map(|level| level * 17);
            for vertex in &mut mesh.vertices[start..] {
                // Power brightness and spider-eye opacity already use tint
                // as a material parameter. Only unbake diffuse model colors.
                let tint = if matches!(vertex.mode, 45. | 48.) {
                    vertex.tint
                } else {
                    vertex.tint.map(|c| c / brightness.max(0.05))
                };
                let [r, g, b] = tint.map(|c| (c.clamp(0., 1.) * 255.).round() as u8);
                vertex.prism.color = [r, g, b, 255];
                vertex.prism.light = light;
            }
        }
        append_fire(&mut mesh, entity, now, origin, view);
    }
    mesh
}

fn append_fire(mesh: &mut Mesh, entity: &Entity, now: Instant, origin: glam::DVec3, view: Vec3) {
    if entity.byte(0) & 1 == 0 {
        return;
    }
    let feet = entity.transform(now).0;
    if let Some(bounds) = crate::targeting::entity_bounds(&entity.kind, entity.byte(16), feet) {
        crate::visual_effects::entity_fire(
            mesh,
            (feet - origin).as_vec3(),
            bounds.size().x as f32,
            bounds.size().y as f32,
            view,
        );
    }
}

fn append_pickups(
    mesh: &mut Mesh,
    entities: &Entities,
    now: Instant,
    terrain: Option<&crate::terrain::Terrain>,
    origin: glam::DVec3,
    view: Vec3,
) {
    for pickup in &entities.pickups {
        let age = now.saturating_duration_since(pickup.started).as_secs_f32() * 20.;
        if age >= 3. {
            continue;
        }
        let target = entities.pickup_target(pickup, now);
        let position =
            crate::visual_effects::pickup_position(pickup.entity.current_position(), target, age);
        let start = mesh.vertices.len();
        // The collected entity stops ticking; only the global partial tick is passed to its renderer.
        let render_time = pickup.started + std::time::Duration::from_secs_f32(age.fract() / 20.);
        crate::object_mesh::append_entity(mesh, &pickup.entity, render_time, terrain, origin, view);
        let delta = (position - pickup.entity.transform(render_time).0).as_vec3();
        for vertex in &mut mesh.vertices[start..] {
            vertex.position = (Vec3::from_array(vertex.position) + delta).to_array();
        }
    }
}

fn held_equipment(b: &mut Builder<'_>, entity: &Entity, now: Instant) {
    let zombie = matches!(entity.kind, Kind::Mob(51 | 53 | 54 | 57));
    let pose = biped_pose(
        b.angles,
        entity,
        entity.swing_pair(now),
        zombie,
        now,
        b.classic,
    );
    b.root = pose.emote.root_matrix();
    let root = b.java_frame();
    if let Some(stack) = entity.equipment[0] {
        let [x, y, z] = pose.arms[0];
        // An emote's elbow carries the hand, and what it holds, with the forearm.
        let [bend, turn] = pose.emote.arm_bends[0];
        let elbow = if bend == 0. {
            Mat4::IDENTITY
        } else {
            Mat4::from_translation(ARM_JOINT)
                * Mat4::from_axis_angle(hinge(turn), -bend)
                * Mat4::from_translation(-ARM_JOINT)
        };
        let arm = root
            * Mat4::from_translation(pose.arm_pivots[0].into())
            * Mat4::from_quat(Quat::from_euler(glam::EulerRot::ZYX, z, y, x))
            * elbow
            * Mat4::from_scale(Vec3::splat(16.));
        crate::equipment::append(
            b.mesh,
            stack,
            arm * crate::equipment::hand_transform(stack, matches!(entity.kind, Kind::Player(_))),
            b.tint[0],
        );
    }
}

fn head_equipment(
    b: &mut Builder<'_>,
    stack: Option<crate::inventory::ItemStack>,
    entity: &Entity,
    now: Instant,
) {
    if let Some(stack) = stack
        && (1..256).contains(&stack.id)
    {
        let pose = biped_pose(
            b.angles,
            entity,
            entity.swing_pair(now),
            false,
            now,
            b.classic,
        );
        b.root = pose.emote.root_matrix();
        let root = b.java_frame();
        let head = root
            * Mat4::from_translation(Vec3::new(0., pose.head_y, 0.))
            * Mat4::from_quat(Quat::from_euler(
                glam::EulerRot::ZYX,
                0.,
                pose.head[1],
                pose.head[0],
            ))
            * Mat4::from_scale(Vec3::splat(16.));
        let head = if crate::equipment::in_3d(stack) {
            head * Mat4::from_translation(Vec3::new(0., -0.25, 0.))
                * Mat4::from_rotation_y(std::f32::consts::PI)
                * Mat4::from_scale(Vec3::new(0.625, -0.625, 0.625))
        } else {
            head
        };
        crate::equipment::append(b.mesh, stack, head, b.tint[0]);
    }
}

/// GuiInventory's cursor offsets are measured in scaled GUI pixels.
#[derive(Clone, Copy, Debug, Default)]
pub struct PortraitPose {
    pub body_yaw: f32,
    pub head_turn: f32,
    pub pitch: f32,
}
impl PortraitPose {
    pub fn from_cursor(dx: f32, dy: f32) -> Self {
        let body_yaw = ((dx / 40.).atan() * 20.).to_radians();
        Self {
            body_yaw,
            head_turn: body_yaw,
            pitch: (-(dy / 40.).atan() * 20.).to_radians(),
        }
    }
}

fn player_material(look: Option<crate::player_appearance::Look>) -> Material {
    look.map_or(Material::Skin(Skin::Player), |look| Material::Player {
        layer: look.layer,
        modern: look.modern,
        slim: look.slim,
    })
}

fn armor(
    b: &mut Builder<'_>,
    stacks: &[Option<crate::inventory::ItemStack>],
    entity: &Entity,
    now: Instant,
) {
    head_equipment(b, stacks.first().copied().flatten(), entity, now);
    let pose = biped_pose(
        b.angles,
        entity,
        entity.swing_pair(now),
        matches!(entity.kind, Kind::Mob(51 | 53 | 54 | 57)),
        now,
        b.classic,
    );
    b.root = pose.emote.root_matrix();
    for (slot, stack) in stacks.iter().enumerate() {
        let Some(stack) = stack else {
            continue;
        };
        if !(298..=317).contains(&stack.id) {
            continue;
        }
        b.material = Material::Skin(Skin::armor(stack.id, slot == 2));
        let inflation = if slot == 2 { 0.5 } else { 1. };
        if slot == 0 {
            b.add(
                Part::java([0., pose.head_y, 0.], [-4., -8., -4.], [8.; 3], [0, 0])
                    .java_rotate(pose.head[0], pose.head[1], 0.)
                    .inflate(inflation),
            );
        }
        if slot == 1 || slot == 2 {
            let [x, y, z] = pose.body;
            b.add(
                Part::java(
                    [0., pose.body_y, 0.],
                    [-4., 0., -2.],
                    [8., 12., 4.],
                    [16, 16],
                )
                .java_rotate(x, y, z)
                .inflate(inflation),
            );
        }
        if slot == 1 {
            for i in 0..2 {
                let [x, y, z] = pose.arms[i];
                let mut part = Part::java(
                    pose.arm_pivots[i],
                    [if i == 0 { -3. } else { -1. }, -2., -2.],
                    [4., 12., 4.],
                    [40, 16],
                )
                .java_rotate(x, y, z)
                .bend(pose.emote.arm_bends[i], -1.)
                .inflate(inflation);
                if i == 1 {
                    part = part.mirror();
                }
                b.add(part);
            }
        }
        if slot == 2 || slot == 3 {
            for i in 0..2 {
                let [x, y, z] = pose.legs[i];
                let mut part =
                    Part::java(pose.leg_pivots[i], [-2., 0., -2.], [4., 12., 4.], [0, 16])
                        .java_rotate(x, y, z)
                        .bend(pose.emote.leg_bends[i], 1.)
                        .inflate(inflation);
                if i == 1 {
                    part = part.mirror();
                }
                b.add(part);
            }
        }
    }
}

/// Inventory paper doll uses the world player's legacy/modern/slim skin geometry.
#[cfg(test)]
pub fn portrait(
    inventory: &crate::inventory::Inventory,
    look: Option<crate::player_appearance::Look>,
    pose: PortraitPose,
) -> Mesh {
    portrait_with_fire(inventory, look, pose, false, None)
}

/// GuiInventory's player: the player itself (`player`, walking, swinging, sneaking, riding,
/// hurt and holding its item as it is) turned toward the cursor, or a still stand-in.
pub fn portrait_with_fire(
    inventory: &crate::inventory::Inventory,
    look: Option<crate::player_appearance::Look>,
    pose: PortraitPose,
    burning: bool,
    player: Option<&Entity>,
) -> Mesh {
    let now = Instant::now();
    let mut entities = Entities::default();
    entities.update_local(
        "Local",
        crate::protocol::Pose {
            feet: glam::DVec3::ZERO,
            yaw: 0.,
            pitch: 0.,
        },
        false,
        now,
    );
    let entity = player.unwrap_or(&entities.tracked[&0]);
    let mut mesh = Mesh::default();
    let mut b = Builder {
        classic: look.is_some_and(|look| look.classic),
        mesh: &mut mesh,
        base: Vec3::ZERO,
        rotation: Quat::from_rotation_x(pose.pitch)
            * Quat::from_rotation_y(std::f32::consts::PI - pose.body_yaw),
        scale: 1. / 16.,
        stretch: Vec3::ONE,
        material: player_material(look),
        tint: [1.; 3],
        angles: ModelAngles {
            body_yaw: pose.body_yaw,
            head_turn: pose.head_turn,
            pitch: pose.pitch,
        },
        root: None,
    };
    biped(&mut b, entity, entity.swing_pair(now), false, false, now);
    held_equipment(&mut b, entity, now);
    armor(&mut b, &inventory.slots[5..9], entity, now);
    gui_relight(&mut mesh);
    // RenderLiving's hurt overlay.
    if entity.hurt(now) {
        for vertex in &mut mesh.vertices {
            if vertex.mode == 3. || (vertex.mode == 15. && vertex.tile.is_multiple_of(2)) {
                vertex.mode += 64.;
            }
        }
    }
    if burning {
        let start = mesh.vertices.len();
        crate::visual_effects::entity_fire(&mut mesh, Vec3::ZERO, 0.6, 1.8, Vec3::NEG_Z);
        for vertex in &mut mesh.vertices[start..] {
            vertex.position = (Mat4::from_rotation_x(pose.pitch)
                .transform_point3(Vec3::from_array(vertex.position)))
            .to_array();
        }
    }
    mesh
}

/// GuiInventory sets RenderHelper's lights turned 135° about Y, then turns back to draw, so
/// the player there is lit from another side than in the world. Each quad's normal comes
/// from its first triangle, as the builders found it.
fn gui_relight(mesh: &mut Mesh) {
    let turn = Quat::from_rotation_y((-135_f32).to_radians());
    for i in 0..mesh.indices.len() / 6 {
        let q = &mesh.indices[i * 6..i * 6 + 6];
        let p = |k: usize| Vec3::from_array(mesh.vertices[q[k] as usize].position);
        let normal = (p(1) - p(0)).cross(p(2) - p(0)).normalize_or_zero();
        let shade = crate::lighting::model_light(turn * normal);
        for k in 0..6 {
            let v = mesh.indices[i * 6 + k] as usize;
            mesh.vertices[v].shade = shade;
        }
    }
}

/// Draw local armor with the same world origin and animated pose as the body.
pub fn local_armor(
    entities: &Entities,
    inventory: &crate::inventory::Inventory,
    now: Instant,
    terrain: Option<&crate::terrain::Terrain>,
    origin: glam::DVec3,
    appearances: Option<&crate::player_appearance::Appearances>,
) -> Mesh {
    let mut mesh = Mesh::default();
    if let Some(entity) = entities.tracked.get(&0)
        && matches!(entity.kind, Kind::Player(_))
    {
        let angles = entity.model_angles(now);
        let brightness = terrain.map_or(1., |t| crate::lighting::entity_brightness(t, entity));
        let (base, rotation) = crate::entity_pose::frame(entity, terrain, now, origin);
        let mut b = Builder {
            classic: if let Kind::Player(name) = &entity.kind {
                appearances
                    .and_then(|a| a.look(name))
                    .is_some_and(|look| look.classic)
            } else {
                false
            },
            mesh: &mut mesh,
            base,
            rotation,
            scale: 0.9375 / 16.,
            stretch: Vec3::ONE,
            material: Material::Skin(Skin::Player),
            tint: [brightness; 3],
            angles,
            root: None,
        };
        armor(&mut b, &inventory.slots[5..9], entity, now);
    }
    mesh
}

#[cfg(test)]
pub(crate) fn cuboid_reference_mesh(case: &serde_json::Value) -> Mesh {
    let values = |key: &str| std::array::from_fn(|i| case[key][i].as_f64().unwrap() as f32);
    let mut part = Part::java(
        values("pivot"),
        values("min"),
        values("size"),
        std::array::from_fn(|i| case["texture"][i].as_u64().unwrap() as u8),
    );
    let [x, y, z] = values("angles");
    part = part
        .java_rotate(x, y, z)
        .inflate(case["inflation"].as_f64().unwrap() as f32);
    if case["mirror"].as_bool().unwrap() {
        part = part.mirror();
    }
    let mut mesh = Mesh::default();
    Builder {
        classic: false,
        mesh: &mut mesh,
        base: Vec3::ZERO,
        rotation: Quat::IDENTITY,
        scale: 1.,
        stretch: Vec3::ONE,
        material: Material::Skin(Skin::Player),
        tint: [1.; 3],
        angles: ModelAngles::default(),
        root: None,
    }
    .add(part);
    mesh
}

pub fn preview() -> (crate::terrain::Terrain, Entities) {
    use crate::entities::{Metadata, Update};
    use std::sync::Arc;
    let mut terrain = crate::terrain::Terrain::empty();
    let mut chunk = crate::chunk::Chunk::new();
    for x in 0..16 {
        for z in 0..16 {
            Arc::make_mut(&mut chunk).set_block(glam::IVec3::new(x, 0, z), crate::block::GRASS, 0);
        }
    }
    terrain.chunks.insert((0, 0), chunk);
    terrain.target = Vec3::new(8., 1., 8.);
    terrain.width = 16.;
    let mut entities = Entities::default();
    let now = Instant::now();
    for (index, id) in [90, 92, 91, 93, 95, 50, 54, 51, 52, 55, 94, 0]
        .into_iter()
        .enumerate()
    {
        let mut metadata = Metadata::new();
        metadata.insert(
            16,
            if id == 55 {
                2
            } else if id == 91 {
                14
            } else {
                0
            },
        );
        let position = glam::DVec3::new(
            2. + (index % 4) as f64 * 3.5,
            if id == 94 { 2.5 } else { 1. },
            2. + (index / 4) as f64 * 5.,
        );
        let kind = if id == 0 {
            Kind::Player("Preview".into())
        } else {
            Kind::Mob(id)
        };
        entities
            .apply(
                Update::Spawn {
                    id: index as i32,
                    kind,
                    position,
                    yaw: 0.,
                    pitch: 0.,
                    metadata,
                },
                now,
            )
            .unwrap();
    }
    (terrain, entities)
}

mod models;
use models::{biped, biped_pose, chicken, creeper, quadruped, spider, wolf};
#[cfg(test)]
use models::{classic_idle, classic_pose};

#[cfg(test)]
mod tests;
