//! Beta NBT: big-endian named tags with Java modified-UTF-8 strings.
use crate::wire::{ReadJavaExt, WriteJavaExt};
use anyhow::{Context, Result, bail, ensure};
use std::io::{Read, Write};

#[derive(Clone, Debug)]
pub enum Tag {
    Byte(i8),
    Short(i16),
    Int(i32),
    Long(i64),
    Float(f32),
    Double(f64),
    ByteArray(Vec<u8>),
    String(String),
    /// Element type is kept so empty lists round-trip unchanged.
    List(u8, Vec<Tag>),
    /// Insertion order is kept so rewritten files stay close to Java's.
    Compound(Vec<(String, Tag)>),
}

/// NBTTagCompound is a HashMap: entry order carries no meaning.
impl PartialEq for Tag {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Tag::Byte(a), Tag::Byte(b)) => a == b,
            (Tag::Short(a), Tag::Short(b)) => a == b,
            (Tag::Int(a), Tag::Int(b)) => a == b,
            (Tag::Long(a), Tag::Long(b)) => a == b,
            (Tag::Float(a), Tag::Float(b)) => a.to_bits() == b.to_bits(),
            (Tag::Double(a), Tag::Double(b)) => a.to_bits() == b.to_bits(),
            (Tag::ByteArray(a), Tag::ByteArray(b)) => a == b,
            (Tag::String(a), Tag::String(b)) => a == b,
            (Tag::List(a, x), Tag::List(b, y)) => a == b && x == y,
            (Tag::Compound(a), Tag::Compound(b)) => {
                a.len() == b.len() && a.iter().all(|(name, tag)| other.get(name) == Some(tag))
            }
            _ => false,
        }
    }
}

impl Tag {
    fn id(&self) -> u8 {
        match self {
            Tag::Byte(_) => 1,
            Tag::Short(_) => 2,
            Tag::Int(_) => 3,
            Tag::Long(_) => 4,
            Tag::Float(_) => 5,
            Tag::Double(_) => 6,
            Tag::ByteArray(_) => 7,
            Tag::String(_) => 8,
            Tag::List(..) => 9,
            Tag::Compound(_) => 10,
        }
    }
    pub fn get(&self, name: &str) -> Option<&Tag> {
        match self {
            Tag::Compound(entries) => entries.iter().find(|(n, _)| n == name).map(|(_, t)| t),
            _ => None,
        }
    }
    /// Replaces or appends a compound entry.
    pub fn set(&mut self, name: &str, tag: Tag) {
        if let Tag::Compound(entries) = self {
            match entries.iter_mut().find(|(n, _)| n == name) {
                Some(entry) => entry.1 = tag,
                None => entries.push((name.into(), tag)),
            }
        }
    }
    pub fn remove(&mut self, name: &str) {
        if let Tag::Compound(entries) = self {
            entries.retain(|(n, _)| n != name);
        }
    }
    pub fn compound(&self, name: &str) -> Option<&Tag> {
        self.get(name).filter(|t| matches!(t, Tag::Compound(_)))
    }
    pub fn compound_mut(&mut self, name: &str) -> Option<&mut Tag> {
        match self {
            Tag::Compound(entries) => entries
                .iter_mut()
                .find(|(n, t)| n == name && matches!(t, Tag::Compound(_)))
                .map(|(_, t)| t),
            _ => None,
        }
    }
    /// Java `NBTTagCompound` getters: missing or mistyped values read as zero.
    pub fn byte(&self, name: &str) -> i8 {
        match self.get(name) {
            Some(Tag::Byte(v)) => *v,
            _ => 0,
        }
    }
    pub fn short(&self, name: &str) -> i16 {
        match self.get(name) {
            Some(Tag::Short(v)) => *v,
            _ => 0,
        }
    }
    pub fn int(&self, name: &str) -> i32 {
        match self.get(name) {
            Some(Tag::Int(v)) => *v,
            _ => 0,
        }
    }
    pub fn float(&self, name: &str) -> f32 {
        match self.get(name) {
            Some(Tag::Float(v)) => *v,
            _ => 0.,
        }
    }
    pub fn double(&self, name: &str) -> f64 {
        match self.get(name) {
            Some(Tag::Double(v)) => *v,
            _ => 0.,
        }
    }
    pub fn long(&self, name: &str) -> i64 {
        match self.get(name) {
            Some(Tag::Long(v)) => *v,
            _ => 0,
        }
    }
    pub fn string(&self, name: &str) -> &str {
        match self.get(name) {
            Some(Tag::String(v)) => v,
            _ => "",
        }
    }
    pub fn bytes(&self, name: &str) -> &[u8] {
        match self.get(name) {
            Some(Tag::ByteArray(v)) => v,
            _ => &[],
        }
    }
    pub fn list(&self, name: &str) -> &[Tag] {
        match self.get(name) {
            Some(Tag::List(_, v)) => v,
            _ => &[],
        }
    }
    pub fn doubles(&self, name: &str) -> Vec<f64> {
        self.list(name)
            .iter()
            .map(|t| if let Tag::Double(v) = t { *v } else { 0. })
            .collect()
    }
    pub fn floats(&self, name: &str) -> Vec<f32> {
        self.list(name)
            .iter()
            .map(|t| if let Tag::Float(v) = t { *v } else { 0. })
            .collect()
    }
}

fn read_string(read: &mut impl Read) -> Result<String> {
    let length = read.read_java_short()? as u16;
    let mut raw = vec![0; usize::from(length)];
    read.read_exact(&mut raw)?;
    crate::protocol::decode_modified_utf8(&raw)
}

/// DataOutputStream.writeUTF: NUL and supplementary halves use the multi-byte forms.
pub(crate) fn write_string(write: &mut impl Write, value: &str) -> Result<()> {
    let mut raw = Vec::with_capacity(value.len());
    for unit in value.encode_utf16() {
        match unit {
            1..=0x7f => raw.push(unit as u8),
            0 | 0x80..=0x7ff => raw.extend([0xc0 | (unit >> 6) as u8, 0x80 | (unit & 63) as u8]),
            _ => raw.extend([
                0xe0 | (unit >> 12) as u8,
                0x80 | ((unit >> 6) & 63) as u8,
                0x80 | (unit & 63) as u8,
            ]),
        }
    }
    ensure!(raw.len() <= 65535, "NBT string too long");
    write.write_all(&(raw.len() as u16).to_be_bytes())?;
    write.write_all(&raw)?;
    Ok(())
}

fn read_payload(read: &mut impl Read, id: u8, depth: usize) -> Result<Tag> {
    ensure!(depth < 512, "NBT nested too deeply");
    let length = |read: &mut dyn Read| -> Result<usize> {
        let n = read.read_java_int()?;
        ensure!((0..=16 << 20).contains(&n), "Invalid NBT length {n}");
        Ok(n as usize)
    };
    Ok(match id {
        1 => Tag::Byte(read.read_java_byte()?),
        2 => Tag::Short(read.read_java_short()?),
        3 => Tag::Int(read.read_java_int()?),
        4 => Tag::Long(read.read_java_long()?),
        5 => Tag::Float(read.read_java_float()?),
        6 => Tag::Double(read.read_java_double()?),
        7 => {
            let mut bytes = vec![0; length(read)?];
            read.read_exact(&mut bytes)?;
            Tag::ByteArray(bytes)
        }
        8 => Tag::String(read_string(read)?),
        9 => {
            let kind = read.read_java_byte()? as u8;
            let n = length(read)?;
            let mut items = Vec::with_capacity(n.min(4096));
            for _ in 0..n {
                items.push(read_payload(read, kind, depth + 1)?);
            }
            Tag::List(kind, items)
        }
        10 => {
            let mut entries = Vec::new();
            loop {
                let kind = read.read_java_byte()? as u8;
                if kind == 0 {
                    break;
                }
                let name = read_string(read)?;
                entries.push((name, read_payload(read, kind, depth + 1)?));
            }
            Tag::Compound(entries)
        }
        _ => bail!("Unknown NBT tag {id}"),
    })
}

fn write_payload(write: &mut impl Write, tag: &Tag) -> Result<()> {
    match tag {
        Tag::Byte(v) => write.write_java_byte(*v)?,
        Tag::Short(v) => write.write_all(&v.to_be_bytes())?,
        Tag::Int(v) => write.write_java_int(*v)?,
        Tag::Long(v) => write.write_java_long(*v)?,
        Tag::Float(v) => write.write_java_float(*v)?,
        Tag::Double(v) => write.write_java_double(*v)?,
        Tag::ByteArray(v) => {
            write.write_java_int(v.len() as i32)?;
            write.write_all(v)?;
        }
        Tag::String(v) => write_string(write, v)?,
        Tag::List(kind, items) => {
            ensure!(items.iter().all(|t| t.id() == *kind), "Mixed NBT list");
            // NBTTagList.writeTagContents: an empty list is written as a list of bytes.
            write.write_all(&[if items.is_empty() { 1 } else { *kind }])?;
            write.write_java_int(items.len() as i32)?;
            for item in items {
                write_payload(write, item)?;
            }
        }
        Tag::Compound(entries) => {
            for (name, tag) in entries {
                write.write_all(&[tag.id()])?;
                write_string(write, name)?;
                write_payload(write, tag)?;
            }
            write.write_all(&[0])?;
        }
    }
    Ok(())
}

/// NBTBase.readTag: the root is a named compound; its name is ignored.
pub fn read(read: &mut impl Read) -> Result<Tag> {
    let kind = read.read_java_byte()? as u8;
    ensure!(kind == 10, "NBT root is not a compound");
    read_string(read)?;
    read_payload(read, 10, 0)
}
pub fn write(write: &mut impl Write, root: &Tag) -> Result<()> {
    ensure!(
        matches!(root, Tag::Compound(_)),
        "NBT root is not a compound"
    );
    write.write_all(&[10])?;
    write_string(write, "")?;
    write_payload(write, root)
}
/// CompressedStreamTools.readCompressed (level.dat, player files).
pub fn read_gzip(bytes: &[u8]) -> Result<Tag> {
    read(&mut flate2::read::GzDecoder::new(bytes)).context("Reading gzip NBT")
}
pub fn write_gzip(root: &Tag) -> Result<Vec<u8>> {
    let mut encoder = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
    write(&mut encoder, root)?;
    Ok(encoder.finish()?)
}

#[cfg(test)]
mod tests;
