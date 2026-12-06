//! Client statistics and Beta achievement prerequisites, committed after server acceptance.
use anyhow::Result;
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
};
/// AchievementList: each achievement's name, the one it follows, and its description (`%1$s`
/// is the inventory key).
pub const ACHIEVEMENTS: [(&str, Option<usize>, &str); 16] = [
    (
        "Taking Inventory",
        None,
        "Press '%1$s' to open your inventory.",
    ),
    (
        "Getting Wood",
        Some(0),
        "Attack a tree until a block of wood pops out",
    ),
    (
        "Benchmarking",
        Some(1),
        "Craft a workbench with four blocks of planks",
    ),
    (
        "Time to Mine!",
        Some(2),
        "Use planks and sticks to make a pickaxe",
    ),
    (
        "Hot Topic",
        Some(3),
        "Construct a furnace out of eight stone blocks",
    ),
    ("Acquire Hardware", Some(4), "Smelt an iron ingot"),
    (
        "Time to Farm!",
        Some(2),
        "Use planks and sticks to make a hoe",
    ),
    ("Bake Bread", Some(6), "Turn wheat into bread"),
    ("The Lie", Some(6), "Wheat, sugar, milk and eggs!"),
    ("Getting an Upgrade", Some(3), "Construct a better pickaxe"),
    ("Delicious Fish", Some(4), "Catch and cook fish!"),
    (
        "On A Rail",
        Some(5),
        "Travel by minecart at least 1 km from where you started ",
    ),
    (
        "Time to Strike!",
        Some(2),
        "Use planks and sticks to make a sword",
    ),
    ("Monster Hunter", Some(12), "Attack and destroy a monster"),
    ("Cow Tipper", Some(12), "Harvest some leather"),
    ("When Pigs Fly", Some(14), "Fly a pig off a cliff"),
];
pub struct Statistics {
    pub values: BTreeMap<i32, u64>,
    path: PathBuf,
    dirty: bool,
    played: f64,
    rail_start: Option<glam::DVec3>,
}
impl Statistics {
    pub fn load(username: &str) -> Self {
        let name: String = username
            .chars()
            .filter(|c| c.is_ascii_alphanumeric() || *c == '_')
            .take(16)
            .collect();
        Self::from_path(
            &crate::settings::root()
                .join("stats")
                .join(format!("{name}.json")),
        )
    }
    pub(crate) fn from_path(path: &Path) -> Self {
        let values = crate::fs::read(path)
            .ok()
            .and_then(|v| serde_json::from_slice(&v).ok())
            .unwrap_or_default();
        Self {
            values,
            path: path.into(),
            dirty: false,
            played: 0.,
            rail_start: None,
        }
    }
    pub fn add(&mut self, id: i32, n: u64) {
        if n > 0 {
            *self.values.entry(id).or_default() =
                self.values.get(&id).copied().unwrap_or(0).saturating_add(n);
            self.dirty = true;
        }
    }
    pub fn achieved(&self, i: usize) -> bool {
        self.values.get(&(5242880 + i as i32)).copied().unwrap_or(0) > 0
    }
    pub fn unlock(&mut self, i: usize) {
        if !self.achieved(i) && ACHIEVEMENTS[i].1.is_none_or(|p| self.achieved(p)) {
            self.add(5242880 + i as i32, 1);
        }
    }
    pub fn crafted(&mut self, id: u16, count: u8, furnace: bool) {
        self.add(16842752 + i32::from(id), u64::from(count));
        let achievement = if furnace {
            match id {
                265 => Some(5),
                350 => Some(10),
                _ => None,
            }
        } else {
            match id {
                58 => Some(2),
                270 => Some(3),
                61 => Some(4),
                290 => Some(6),
                297 => Some(7),
                354 => Some(8),
                274 => Some(9),
                268 => Some(12),
                _ => None,
            }
        };
        if let Some(i) = achievement {
            self.unlock(i);
        }
    }
    // StatList.replaceAllSimilarBlocks: grass is counted as dirt, and so on.
    pub fn mined(&mut self, id: u8) {
        self.add(
            crate::menus::MINED + i32::from(crate::menus::counted_as(u16::from(id))),
            1,
        );
        if id == 17 {
            self.unlock(1);
        }
    }
    pub fn play(&mut self, dt: f64) {
        self.played += dt.min(0.25) * 20.;
        let ticks = self.played as u64;
        self.played -= ticks as f64;
        self.add(1100, ticks);
    }
    pub fn travel(&mut self, from: glam::DVec3, to: glam::DVec3, kind: i32) {
        let d = to - from;
        if d.length_squared() > 100. {
            return;
        }
        let distance = if kind == 2000 {
            glam::DVec2::new(d.x, d.z).length()
        } else {
            d.length()
        };
        self.add(kind, (distance * 100.).round() as u64);
        if kind == 2006 {
            let start = *self.rail_start.get_or_insert(from);
            if (to - start).length_squared() >= 1_000_000. {
                self.unlock(11);
            }
        } else {
            self.rail_start = None;
        }
    }
    pub fn save(&mut self) -> Result<()> {
        if !self.dirty {
            return Ok(());
        }
        if let Some(parent) = self.path.parent() {
            let _ = crate::fs::safe_create_dir(parent);
        }
        let tmp = self.path.with_extension("json.tmp");
        let _ = crate::fs::safe_write(&tmp, &serde_json::to_vec_pretty(&self.values)?);
        let _ = crate::fs::safe_rename(&tmp, &self.path);
        self.dirty = false;
        Ok(())
    }
}
impl Drop for Statistics {
    fn drop(&mut self) {
        if let Err(e) = self.save() {
            eprintln!("Could not save statistics: {e}");
        }
    }
}
#[cfg(test)]
mod tests;
