//! How the compiler reads files: from the disk, or from memory.

use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsString;
use std::fs;
use std::io::{self, Read};
use std::path::{Path, PathBuf};

use ice_base::MAX_FILE_SIZE;

/// One thing in a folder.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    /// Its name, without the folder.
    pub name: OsString,
    /// Whether it is a folder, or a link to one.
    pub is_folder: bool,
}

/// Access to files.
pub trait FileSystem {
    /// The content of a file. Of a file that is too large, only enough to see that.
    ///
    /// # Errors
    ///
    /// If the file cannot be read.
    fn read(&self, path: &Path) -> io::Result<Vec<u8>>;

    /// What is in a folder, in any order.
    ///
    /// # Errors
    ///
    /// If the folder cannot be read.
    fn list(&self, folder: &Path) -> io::Result<Vec<Entry>>;

    /// The one path of a file or folder that has no links in it.
    ///
    /// # Errors
    ///
    /// If there is nothing at the path.
    fn real_path(&self, path: &Path) -> io::Result<PathBuf>;
}

/// The files on the disk.
#[derive(Clone, Copy, Debug, Default)]
pub struct Disk;

impl FileSystem for Disk {
    fn read(&self, path: &Path) -> io::Result<Vec<u8>> {
        let mut bytes = Vec::new();
        let mut file = fs::File::open(path)?.take(MAX_FILE_SIZE as u64 + 1);
        file.read_to_end(&mut bytes).map(|_| bytes)
    }

    fn list(&self, folder: &Path) -> io::Result<Vec<Entry>> {
        let entry = |entry: fs::DirEntry| Entry {
            name: entry.file_name(),
            is_folder: entry.path().is_dir(),
        };
        fs::read_dir(folder)?.map(|found| found.map(entry)).collect()
    }

    fn real_path(&self, path: &Path) -> io::Result<PathBuf> {
        fs::canonicalize(path)
    }
}

/// How many links may lead to each other.
const MAX_LINKS: usize = 8;

#[derive(Debug)]
enum Node {
    File(Vec<u8>),
    Folder,
    Link(PathBuf),
}

/// Files that exist only in memory. Paths are taken as they are written.
#[derive(Debug, Default)]
pub struct Memory {
    nodes: BTreeMap<PathBuf, Node>,
    denied: BTreeSet<PathBuf>,
}

impl Memory {
    /// Adds a file, and the folders around it.
    pub fn file(&mut self, path: &str, content: impl Into<Vec<u8>>) {
        self.add(path, Node::File(content.into()));
    }

    /// Adds a folder, and the folders around it.
    pub fn folder(&mut self, path: &str) {
        self.add(path, Node::Folder);
    }

    /// Adds a link to another path.
    pub fn link(&mut self, path: &str, target: &str) {
        self.add(path, Node::Link(target.into()));
    }

    /// Makes a file or folder that cannot be read.
    pub fn deny(&mut self, path: &str) {
        self.denied.insert(path.into());
    }

    fn add(&mut self, path: &str, node: Node) {
        for around in Path::new(path).ancestors().skip(1) {
            self.nodes.entry(around.into()).or_insert(Node::Folder);
        }
        self.nodes.insert(path.into(), node);
    }

    /// Follows all links of a path.
    fn find(&self, path: &Path) -> io::Result<(PathBuf, &Node)> {
        let mut real = PathBuf::new();
        let mut node = &Node::Folder;
        for part in path.components() {
            real.push(part);
            let mut links = 0;
            loop {
                node = self.nodes.get(&real).ok_or(io::ErrorKind::NotFound)?;
                let Node::Link(target) = node else { break };
                links += 1;
                if links > MAX_LINKS {
                    return Err(io::Error::other("too many links"));
                }
                real.clone_from(target);
            }
        }
        Ok((real, node))
    }

    /// Like [`Memory::find`], for something that is to be read.
    fn open(&self, path: &Path) -> io::Result<(PathBuf, &Node)> {
        let (real, node) = self.find(path)?;
        if self.denied.contains(&real) {
            return Err(io::ErrorKind::PermissionDenied.into());
        }
        Ok((real, node))
    }
}

impl FileSystem for Memory {
    fn read(&self, path: &Path) -> io::Result<Vec<u8>> {
        match self.open(path)?.1 {
            Node::File(content) => Ok(content.iter().take(MAX_FILE_SIZE + 1).copied().collect()),
            _ => Err(io::ErrorKind::IsADirectory.into()),
        }
    }

    fn list(&self, folder: &Path) -> io::Result<Vec<Entry>> {
        let (real, node) = self.open(folder)?;
        if !matches!(node, Node::Folder) {
            return Err(io::ErrorKind::NotADirectory.into());
        }
        let inside = self.nodes.keys().filter(|path| path.parent() == Some(&real));
        let entry = |path: &PathBuf| Entry {
            name: path.file_name().unwrap_or_default().to_os_string(),
            is_folder: matches!(self.find(path), Ok((_, Node::Folder))),
        };
        Ok(inside.map(entry).collect())
    }

    fn real_path(&self, path: &Path) -> io::Result<PathBuf> {
        self.find(path).map(|(real, _)| real)
    }
}
