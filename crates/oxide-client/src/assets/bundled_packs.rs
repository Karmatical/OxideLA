//! Texture packs built into the executable. They are always listed right after Default, in
//! the order of [`ALL`], whether or not they have been installed yet; selecting one copies it
//! into the texture pack folder beside the player's own packs.
//!
//! To add a pack: put its ZIP in `assets/texturepacks/`, declare a [`BundledPack`] for it
//! below and add it to [`ALL`]. Only bundle packs whose authors allow redistribution.
use super::{Atlas, TexturePack};
use anyhow::{Context, Result};
use std::{
    io::Cursor,
    path::{Path, PathBuf},
};

pub struct BundledPack {
    /// For messages: "Could not copy {name}".
    pub name: &'static str,
    /// The ZIP's name in the texture pack folder, which is also its name in the list.
    pub file_name: &'static str,
    zip: &'static [u8],
}

/// Legacypack by SpaceFrontier: a complete pack, which the missing-textures screen offers
/// when the default textures could not be downloaded. Redistributed with the author's
/// permission (`redistribution.txt` in the archive).
pub static LEGACYPACK: BundledPack = BundledPack {
    name: "Legacypack",
    file_name: "Legacypack 2026 32x.zip",
    zip: include_bytes!("../../../../assets/texturepacks/legacypack.zip"),
};

/// Every bundled pack, in the order they follow Default.
pub static ALL: &[&BundledPack] = &[&LEGACYPACK];

impl BundledPack {
    /// Where the pack is installed.
    pub fn path(&self) -> PathBuf {
        super::texture_pack_folder().join(self.file_name)
    }

    /// Copy the pack into the texture pack folder, unless an identical copy is there, and
    /// return its path.
    pub fn install(&self) -> Result<PathBuf> {
        let folder = super::texture_pack_folder();
        let path = self.path();
        if std::fs::read(&path).is_ok_and(|existing| existing == self.zip) {
            return Ok(path);
        }
        std::fs::create_dir_all(&folder)?;
        let partial = folder.join(format!("{}.part", self.file_name));
        std::fs::write(&partial, self.zip)
            .and_then(|()| std::fs::rename(&partial, &path))
            .with_context(|| format!("could not copy {} to {}", self.name, folder.display()))?;
        Ok(path)
    }

    /// The list entry, read from the bundled copy. It keeps no file stamp, so installing the
    /// pack does not make it look like a new one.
    fn entry(&self, atlas: &Atlas, previous: &[TexturePack]) -> TexturePack {
        let path = self.path();
        previous
            .iter()
            .find(|pack| pack.path.as_deref() == Some(path.as_path()) && pack.stamp.is_none())
            .cloned()
            .unwrap_or_else(|| {
                TexturePack::from_archive(
                    path,
                    None,
                    &atlas.pack_icons[1],
                    Some(Cursor::new(self.zip)),
                )
            })
    }
}

/// The bundled pack installed at `path`, if any.
pub fn find(path: &Path) -> Option<&'static BundledPack> {
    ALL.iter().copied().find(|pack| pack.path() == path)
}

/// Put every bundled pack right after Default (first when Default is missing), replacing
/// any installed copy the folder scan found.
pub fn pin(packs: &mut Vec<TexturePack>, atlas: &Atlas, previous: &[TexturePack]) {
    packs.retain(|pack| pack.path.as_deref().and_then(find).is_none());
    let start = usize::from(packs.first().is_some_and(|pack| pack.path.is_none()));
    packs.splice(
        start..start,
        ALL.iter().map(|bundled| bundled.entry(atlas, previous)),
    );
}

#[cfg(test)]
mod tests;
