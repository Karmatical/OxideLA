//! EntityPlayerSP.setHealth and EntityRenderer.hurtCameraEffect.
use glam::Mat4;
use web_time::Instant;

#[derive(Clone, Default)]
pub struct DamageFeedback {
    hurt: Option<Instant>,
    death: Option<Instant>,
}
impl DamageFeedback {
    pub fn hurt(&mut self, now: Instant) {
        self.hurt = Some(now);
    }
    pub fn health(&mut self, previous: i16, health: i16, now: Instant) {
        if health < previous {
            self.hurt(now);
        }
        if health <= 0 {
            self.death.get_or_insert(now);
        } else {
            self.death = None;
        }
    }
    pub fn hurt_ticks(&self, now: Instant) -> u8 {
        self.hurt.map_or(0, |start| {
            10_u8.saturating_sub((now.saturating_duration_since(start).as_secs_f64() * 20.) as u8)
        })
    }
    pub fn death_ticks(&self, now: Instant) -> Option<u8> {
        self.death
            .map(|start| (now.saturating_duration_since(start).as_secs_f64() * 20.).min(20.) as u8)
    }
    pub fn death_age(&self, now: Instant) -> Option<f32> {
        self.death
            .map(|start| (now.saturating_duration_since(start).as_secs_f32() * 20.).min(20.))
    }
    pub fn matrix(&self, now: Instant) -> Mat4 {
        let mut matrix = Mat4::IDENTITY;
        if let Some(age) = self.death_age(now) {
            matrix *= Mat4::from_rotation_z((40. - 8000. / (age + 200.)).to_radians());
        }
        if let Some(start) = self.hurt {
            let remaining = 10. - now.saturating_duration_since(start).as_secs_f32() * 20.;
            if remaining >= 0. {
                let t = remaining / 10.;
                let angle =
                    crate::entities::animation_sin(t * t * t * t * std::f32::consts::PI) * -14.;
                // Multiplayer status resets attackedAtYaw to zero in EntityLiving.
                matrix *= Mat4::from_rotation_z(angle.to_radians());
            }
        }
        matrix
    }
}
