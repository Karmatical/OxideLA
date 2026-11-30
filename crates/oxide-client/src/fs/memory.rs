//! The web build's files: a tree in memory with the `std::fs` calls Oxide makes. Every change
//! is noted, and `flush` hands changed files to the page, which keeps them in IndexedDB; the
//! page gives them back through `restore_file` before the game starts.

// The same surface as std::fs, so some of it goes unused.
#![allow(dead_code)]
use std::{
    collections::{BTreeMap, BTreeSet},
    io::{self, Read, Seek, SeekFrom, Write},
    path::{Component, Path, PathBuf},
    sync::{Arc, Mutex, MutexGuard},
};

use wasm_bindgen::prelude::*;

type Contents = Arc<Mutex<Vec<u8>>>;

struct Tree {
    files: BTreeMap<String, Contents>,
    dirs: BTreeSet<String>,
    /// Files to save or remove at the next `flush`.
    changed: BTreeSet<String>,
}

static TREE: Mutex<Tree> = Mutex::new(Tree {
    files: BTreeMap::new(),
    dirs: BTreeSet::new(),
    changed: BTreeSet::new(),
});

fn tree() -> MutexGuard<'static, Tree> {
    TREE.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// A path's place in the tree: its normal components joined by `/`. The tree's root is "".
fn key(path: &Path) -> String {
    let mut parts: Vec<String> = Vec::new();
    for component in path.components() {
        match component {
            Component::Normal(part) => parts.push(part.to_string_lossy().into_owned()),
            Component::ParentDir => {
                parts.pop();
            }
            Component::CurDir => {}
            Component::RootDir | Component::Prefix(_) => parts.clear(),
        }
    }
    parts.join("/")
}

fn parent(key: &str) -> &str {
    key.rfind('/').map_or("", |i| &key[..i])
}

fn not_found(path: &Path) -> io::Error {
    io::Error::new(
        io::ErrorKind::NotFound,
        format!("{} does not exist", path.display()),
    )
}

impl Tree {
    fn is_dir(&self, key: &str) -> bool {
        key.is_empty() || self.dirs.contains(key)
    }
    fn make_dirs(&mut self, key: &str) {
        let mut at = key;
        while !at.is_empty() && self.dirs.insert(at.to_owned()) {
            at = parent(at);
        }
    }
    fn parent_exists(&self, key: &str, path: &Path) -> io::Result<()> {
        if self.is_dir(parent(key)) {
            Ok(())
        } else {
            Err(not_found(path.parent().unwrap_or(path)))
        }
    }
    fn create_file(&mut self, key: &str, path: &Path) -> io::Result<Contents> {
        self.parent_exists(key, path)?;
        if self.is_dir(key) {
            return Err(io::Error::other(format!("{} is a folder", path.display())));
        }
        self.changed.insert(key.to_owned());
        Ok(self.files.entry(key.to_owned()).or_default().clone())
    }
    /// Keys under `key`, itself excluded.
    fn under<'a>(set: impl Iterator<Item = &'a String>, key: &str) -> Vec<String> {
        let prefix = if key.is_empty() {
            String::new()
        } else {
            format!("{key}/")
        };
        set.filter(|k| k.starts_with(&prefix) && k.len() > prefix.len())
            .cloned()
            .collect()
    }
}

/// Gives the page's saved file back to the tree before the game starts.
#[wasm_bindgen]
pub fn restore_file(path: String, bytes: Vec<u8>) {
    let key = key(Path::new(&path));
    let mut tree = tree();
    tree.make_dirs(parent(&key));
    tree.files.insert(key, Arc::new(Mutex::new(bytes)));
}

#[wasm_bindgen(
    inline_js = "export function oxide_put(path, bytes) { globalThis.oxideStorage?.put(path, bytes.slice()); } \
    export function oxide_remove(path) { globalThis.oxideStorage?.remove(path); }"
)]
extern "C" {
    fn oxide_put(path: &str, bytes: &[u8]);
    fn oxide_remove(path: &str);
}

/// `flush`, at most every two seconds; the game calls this between frames.
pub fn flush_soon() {
    use std::cell::Cell;
    use web_time::{Duration, Instant};
    thread_local! {
        static LAST: Cell<Option<Instant>> = const { Cell::new(None) };
    }
    let now = Instant::now();
    if LAST
        .get()
        .is_none_or(|last| now - last >= Duration::from_secs(2))
    {
        LAST.set(Some(now));
        flush();
    }
}

/// Hands every file changed since the last flush to the page to keep.
#[wasm_bindgen(js_name = flush_files)]
pub fn flush() {
    let mut tree = tree();
    for key in std::mem::take(&mut tree.changed) {
        match tree.files.get(&key) {
            Some(contents) => oxide_put(&key, &contents.lock().unwrap()),
            None => oxide_remove(&key),
        }
    }
}

pub fn is_file(path: &Path) -> bool {
    tree().files.contains_key(&key(path))
}

pub fn is_dir(path: &Path) -> bool {
    tree().is_dir(&key(path))
}

pub fn exists(path: &Path) -> bool {
    is_file(path) || is_dir(path)
}

pub fn canonical(path: &Path) -> io::Result<PathBuf> {
    canonicalize(path)
}

pub fn canonicalize(path: impl AsRef<Path>) -> io::Result<PathBuf> {
    let path = path.as_ref();
    if exists(path) {
        Ok(PathBuf::from(format!("/{}", key(path))))
    } else {
        Err(not_found(path))
    }
}

pub fn read(path: impl AsRef<Path>) -> io::Result<Vec<u8>> {
    let path = path.as_ref();
    let contents = tree().files.get(&key(path)).cloned();
    Ok(contents
        .ok_or_else(|| not_found(path))?
        .lock()
        .unwrap()
        .clone())
}

pub fn read_to_string(path: impl AsRef<Path>) -> io::Result<String> {
    String::from_utf8(read(path)?).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))
}

pub fn write(path: impl AsRef<Path>, contents: impl AsRef<[u8]>) -> io::Result<()> {
    let path = path.as_ref();
    let file = tree().create_file(&key(path), path)?;
    *file.lock().unwrap() = contents.as_ref().to_vec();
    Ok(())
}

pub fn create_dir(path: impl AsRef<Path>) -> io::Result<()> {
    let path = path.as_ref();
    let key = key(path);
    let mut tree = tree();
    tree.parent_exists(&key, path)?;
    if tree.is_dir(&key) || tree.files.contains_key(&key) {
        return Err(io::Error::new(
            io::ErrorKind::AlreadyExists,
            format!("{} exists", path.display()),
        ));
    }
    tree.dirs.insert(key);
    Ok(())
}

pub fn create_dir_all(path: impl AsRef<Path>) -> io::Result<()> {
    let path = path.as_ref();
    let key = key(path);
    let mut tree = tree();
    if tree.files.contains_key(&key) {
        return Err(io::Error::other(format!("{} is a file", path.display())));
    }
    tree.make_dirs(&key);
    Ok(())
}

pub fn remove_file(path: impl AsRef<Path>) -> io::Result<()> {
    let path = path.as_ref();
    let key = key(path);
    let mut tree = tree();
    tree.files.remove(&key).ok_or_else(|| not_found(path))?;
    tree.changed.insert(key);
    Ok(())
}

pub fn remove_dir(path: impl AsRef<Path>) -> io::Result<()> {
    let path = path.as_ref();
    let key = key(path);
    let mut tree = tree();
    if !Tree::under(tree.files.keys(), &key).is_empty()
        || !Tree::under(tree.dirs.iter(), &key).is_empty()
    {
        return Err(io::Error::other(format!("{} is not empty", path.display())));
    }
    if !tree.dirs.remove(&key) {
        return Err(not_found(path));
    }
    Ok(())
}

pub fn remove_dir_all(path: impl AsRef<Path>) -> io::Result<()> {
    let path = path.as_ref();
    let key = key(path);
    let mut tree = tree();
    if !tree.is_dir(&key) {
        return Err(not_found(path));
    }
    for file in Tree::under(tree.files.keys(), &key) {
        tree.files.remove(&file);
        tree.changed.insert(file);
    }
    for dir in Tree::under(tree.dirs.iter(), &key) {
        tree.dirs.remove(&dir);
    }
    tree.dirs.remove(&key);
    Ok(())
}

pub fn rename(from: impl AsRef<Path>, to: impl AsRef<Path>) -> io::Result<()> {
    let (from, to) = (from.as_ref(), to.as_ref());
    let (old, new) = (key(from), key(to));
    let mut tree = tree();
    tree.parent_exists(&new, to)?;
    if let Some(contents) = tree.files.remove(&old) {
        tree.files.insert(new.clone(), contents);
        tree.changed.insert(old);
        tree.changed.insert(new);
        return Ok(());
    }
    if !tree.dirs.contains(&old) {
        return Err(not_found(from));
    }
    let moved = |k: &str| format!("{new}{}", &k[old.len()..]);
    for file in Tree::under(tree.files.keys(), &old) {
        let contents = tree.files.remove(&file).unwrap();
        tree.changed.insert(moved(&file));
        tree.files.insert(moved(&file), contents);
        tree.changed.insert(file);
    }
    for dir in Tree::under(tree.dirs.iter(), &old) {
        tree.dirs.remove(&dir);
        tree.dirs.insert(moved(&dir));
    }
    tree.dirs.remove(&old);
    tree.dirs.insert(new);
    Ok(())
}

pub fn copy(from: impl AsRef<Path>, to: impl AsRef<Path>) -> io::Result<u64> {
    let bytes = read(from)?;
    write(to, &bytes)?;
    Ok(bytes.len() as u64)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FileType {
    dir: bool,
}

impl FileType {
    pub fn is_dir(&self) -> bool {
        self.dir
    }
    pub fn is_file(&self) -> bool {
        !self.dir
    }
    pub fn is_symlink(&self) -> bool {
        false
    }
}

#[derive(Clone, Debug)]
pub struct Metadata {
    kind: FileType,
    len: u64,
}

impl Metadata {
    pub fn len(&self) -> u64 {
        self.len
    }
    pub fn is_dir(&self) -> bool {
        self.kind.dir
    }
    pub fn is_file(&self) -> bool {
        !self.kind.dir
    }
    pub fn file_type(&self) -> FileType {
        self.kind
    }
    /// The tree keeps no times.
    pub fn modified(&self) -> io::Result<std::time::SystemTime> {
        Err(io::Error::from(io::ErrorKind::Unsupported))
    }
}

pub fn metadata(path: impl AsRef<Path>) -> io::Result<Metadata> {
    let path = path.as_ref();
    let key = key(path);
    let tree = tree();
    if let Some(contents) = tree.files.get(&key) {
        Ok(Metadata {
            kind: FileType { dir: false },
            len: contents.lock().unwrap().len() as u64,
        })
    } else if tree.is_dir(&key) {
        Ok(Metadata {
            kind: FileType { dir: true },
            len: 0,
        })
    } else {
        Err(not_found(path))
    }
}

pub fn symlink_metadata(path: impl AsRef<Path>) -> io::Result<Metadata> {
    metadata(path)
}

pub struct DirEntry {
    path: PathBuf,
}

impl DirEntry {
    pub fn path(&self) -> PathBuf {
        self.path.clone()
    }
    pub fn file_name(&self) -> std::ffi::OsString {
        self.path.file_name().unwrap_or_default().to_owned()
    }
    pub fn metadata(&self) -> io::Result<Metadata> {
        metadata(&self.path)
    }
    pub fn file_type(&self) -> io::Result<FileType> {
        Ok(self.metadata()?.kind)
    }
}

pub type ReadDir = std::vec::IntoIter<io::Result<DirEntry>>;

pub fn read_dir(path: impl AsRef<Path>) -> io::Result<ReadDir> {
    let path = path.as_ref();
    let key = key(path);
    let tree = tree();
    if !tree.is_dir(&key) {
        return Err(not_found(path));
    }
    let direct = |k: &String| parent(k) == key && k.as_str() != key;
    let names: BTreeSet<_> = tree
        .files
        .keys()
        .chain(tree.dirs.iter())
        .filter(|k| direct(k))
        .map(|k| k[parent(k).len()..].trim_start_matches('/').to_owned())
        .collect();
    Ok(names
        .into_iter()
        .map(|name| {
            Ok(DirEntry {
                path: path.join(name),
            })
        })
        .collect::<Vec<_>>()
        .into_iter())
}

#[derive(Clone, Debug, Default)]
pub struct OpenOptions {
    write: bool,
    append: bool,
    create: bool,
    create_new: bool,
    truncate: bool,
}

impl OpenOptions {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn read(&mut self, _: bool) -> &mut Self {
        self
    }
    pub fn write(&mut self, write: bool) -> &mut Self {
        self.write = write;
        self
    }
    pub fn append(&mut self, append: bool) -> &mut Self {
        self.append = append;
        self
    }
    pub fn create(&mut self, create: bool) -> &mut Self {
        self.create = create;
        self
    }
    pub fn create_new(&mut self, create_new: bool) -> &mut Self {
        self.create_new = create_new;
        self
    }
    pub fn truncate(&mut self, truncate: bool) -> &mut Self {
        self.truncate = truncate;
        self
    }
    pub fn open(&self, path: impl AsRef<Path>) -> io::Result<File> {
        let path = path.as_ref();
        let key = key(path);
        let mut tree = tree();
        let exists = tree.files.contains_key(&key);
        if self.create_new && exists {
            return Err(io::Error::new(
                io::ErrorKind::AlreadyExists,
                format!("{} exists", path.display()),
            ));
        }
        let contents = if exists {
            tree.files[&key].clone()
        } else if self.create || self.create_new {
            tree.create_file(&key, path)?
        } else {
            return Err(not_found(path));
        };
        let writable = self.write || self.append;
        if writable && self.truncate {
            contents.lock().unwrap().clear();
            tree.changed.insert(key.clone());
        }
        let position = if self.append {
            contents.lock().unwrap().len() as u64
        } else {
            0
        };
        Ok(File {
            key,
            contents,
            position,
            writable,
        })
    }
}

/// An open file. Writes go straight into the tree.
pub struct File {
    key: String,
    contents: Contents,
    position: u64,
    writable: bool,
}

impl File {
    pub fn open(path: impl AsRef<Path>) -> io::Result<Self> {
        OpenOptions::new().read(true).open(path)
    }
    pub fn create(path: impl AsRef<Path>) -> io::Result<Self> {
        OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .open(path)
    }
    pub fn options() -> OpenOptions {
        OpenOptions::new()
    }
    pub fn metadata(&self) -> io::Result<Metadata> {
        Ok(Metadata {
            kind: FileType { dir: false },
            len: self.contents.lock().unwrap().len() as u64,
        })
    }
    pub fn set_len(&self, len: u64) -> io::Result<()> {
        self.contents.lock().unwrap().resize(len as usize, 0);
        tree().changed.insert(self.key.clone());
        Ok(())
    }
    pub fn sync_all(&self) -> io::Result<()> {
        Ok(())
    }
    pub fn sync_data(&self) -> io::Result<()> {
        Ok(())
    }
}

impl Read for File {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let contents = self.contents.lock().unwrap();
        let start = (self.position as usize).min(contents.len());
        let count = buf.len().min(contents.len() - start);
        buf[..count].copy_from_slice(&contents[start..start + count]);
        self.position += count as u64;
        Ok(count)
    }
}

impl Write for File {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        if !self.writable {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "File was opened for reading",
            ));
        }
        let mut contents = self.contents.lock().unwrap();
        let start = self.position as usize;
        if contents.len() < start + buf.len() {
            contents.resize(start + buf.len(), 0);
        }
        contents[start..start + buf.len()].copy_from_slice(buf);
        self.position += buf.len() as u64;
        drop(contents);
        tree().changed.insert(self.key.clone());
        Ok(buf.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

impl Seek for File {
    fn seek(&mut self, to: SeekFrom) -> io::Result<u64> {
        let len = self.contents.lock().unwrap().len() as i64;
        let position = match to {
            SeekFrom::Start(at) => at as i64,
            SeekFrom::End(by) => len + by,
            SeekFrom::Current(by) => self.position as i64 + by,
        };
        if position < 0 {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "Seek before the start of a file",
            ));
        }
        self.position = position as u64;
        Ok(self.position)
    }
}
