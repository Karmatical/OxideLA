//! McRegion `.mcr` files: 32x32 chunks in 4 KiB sectors behind an offset/timestamp header.
use crate::fs::File;
use anyhow::{Context, Result, ensure};
use std::{
    io::{Read, Seek, SeekFrom, Write},
    path::{Path, PathBuf},
};
const SECTOR: usize = 4096;

pub struct RegionFile {
    file: File,
    offsets: Vec<u32>,
    used: Vec<bool>,
    dirty: bool,
}

/// RegionFileCache: `region/r.<x>.<z>.mcr` holds chunks `x*32..` / `z*32..`.
pub fn path(level: &Path, (cx, cz): (i32, i32)) -> PathBuf {
    level
        .join("region")
        .join(format!("r.{}.{}.mcr", cx >> 5, cz >> 5))
}
fn slot((cx, cz): (i32, i32)) -> usize {
    (cx & 31) as usize + (cz & 31) as usize * 32
}

impl RegionFile {
    pub fn open(path: &Path) -> Result<Self> {
        if let Some(parent) = path.parent() {
            crate::fs::create_dir_all(parent)?;
        }
        let mut file = File::options()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(path)
            .with_context(|| format!("Opening {}", path.display()))?;
        let mut length = file.metadata()?.len() as usize;
        let dirty = length < 2 * SECTOR || !length.is_multiple_of(SECTOR);
        // RegionFile constructor: a short file gets a blank header, and the tail is padded to a sector.
        if length < 2 * SECTOR {
            file.seek(SeekFrom::Start(0))?;
            file.write_all(&[0; 2 * SECTOR])?;
            length = 2 * SECTOR;
        }
        if !length.is_multiple_of(SECTOR) {
            file.seek(SeekFrom::End(0))?;
            file.write_all(&vec![0; SECTOR - length % SECTOR])?;
            length += SECTOR - length % SECTOR;
        }
        let mut header = vec![0; SECTOR];
        file.seek(SeekFrom::Start(0))?;
        file.read_exact(&mut header)?;
        let offsets: Vec<u32> = header
            .as_chunks::<4>()
            .0
            .iter()
            .map(|b| u32::from_be_bytes(*b))
            .collect();
        let mut used = vec![false; length / SECTOR];
        used[0] = true;
        used[1] = true;
        for &offset in &offsets {
            let (start, count) = ((offset >> 8) as usize, (offset & 255) as usize);
            if start >= 2 && start + count <= used.len() {
                used[start..start + count].fill(true);
            }
        }
        Ok(Self {
            file,
            offsets,
            used,
            dirty,
        })
    }

    /// Decompressed chunk NBT, or `None` when the chunk was never written or is damaged.
    pub fn read(&mut self, chunk: (i32, i32)) -> Result<Option<Vec<u8>>> {
        let offset = self.offsets[slot(chunk)];
        let (start, count) = ((offset >> 8) as usize, (offset & 255) as usize);
        if offset == 0 || start < 2 || start + count > self.used.len() {
            return Ok(None);
        }
        self.file.seek(SeekFrom::Start((start * SECTOR) as u64))?;
        let mut head = [0; 5];
        self.file.read_exact(&mut head)?;
        let length = u32::from_be_bytes(head[..4].try_into().unwrap()) as usize;
        if length == 0 || length > count * SECTOR {
            return Ok(None);
        }
        let mut compressed = vec![0; length - 1];
        self.file.read_exact(&mut compressed)?;
        let mut data = Vec::new();
        match head[4] {
            1 => flate2::read::GzDecoder::new(&compressed[..]).read_to_end(&mut data)?,
            2 => flate2::read::ZlibDecoder::new(&compressed[..]).read_to_end(&mut data)?,
            _ => return Ok(None),
        };
        Ok(Some(data))
    }

    /// RegionFile.write: zlib (version 2), reusing the old sectors when the size matches.
    pub fn write(&mut self, chunk: (i32, i32), data: &[u8], timestamp: u32) -> Result<()> {
        let mut encoder =
            flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::default());
        encoder.write_all(data)?;
        let compressed = encoder.finish()?;
        let needed = (compressed.len() + 5) / SECTOR + 1;
        ensure!(needed < 256, "Chunk is too large for a region file");
        let index = slot(chunk);
        let (old_start, old_count) = (
            (self.offsets[index] >> 8) as usize,
            (self.offsets[index] & 255) as usize,
        );
        let start =
            if old_start >= 2 && old_count == needed && old_start + old_count <= self.used.len() {
                old_start
            } else {
                if old_start >= 2 && old_start + old_count <= self.used.len() {
                    self.used[old_start..old_start + old_count].fill(false);
                }
                let free = (2..self.used.len()).find(|&s| {
                    s + needed <= self.used.len() && self.used[s..s + needed].iter().all(|u| !u)
                });
                let start = free.unwrap_or(self.used.len());
                if start + needed > self.used.len() {
                    self.used.resize(start + needed, false);
                }
                self.used[start..start + needed].fill(true);
                start
            };
        let mut sectors = vec![0; needed * SECTOR];
        sectors[..4].copy_from_slice(&(compressed.len() as u32 + 1).to_be_bytes());
        sectors[4] = 2;
        sectors[5..5 + compressed.len()].copy_from_slice(&compressed);
        self.dirty = true;
        self.file.seek(SeekFrom::Start((start * SECTOR) as u64))?;
        self.file.write_all(&sectors)?;
        self.offsets[index] = (start as u32) << 8 | needed as u32;
        self.file.seek(SeekFrom::Start((index * 4) as u64))?;
        self.file.write_all(&self.offsets[index].to_be_bytes())?;
        self.file
            .seek(SeekFrom::Start((SECTOR + index * 4) as u64))?;
        self.file.write_all(&timestamp.to_be_bytes())?;
        Ok(())
    }
    pub fn flush(&mut self) -> Result<()> {
        if self.dirty {
            self.file.sync_data()?;
            self.dirty = false;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
