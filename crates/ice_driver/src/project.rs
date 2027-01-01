//! Finding the project and its source files.

use std::io;
use std::path::{Path, PathBuf};

use ice_base::{Code, Diagnostic, Sink};

use crate::FileSystem;

/// A file to check: the name that messages show, and where it is read from.
pub(crate) struct Source {
    pub(crate) name: String,
    pub(crate) path: PathBuf,
}

/// The message for something that cannot be read.
pub(crate) fn cannot_read(name: &str, error: &io::Error) -> Diagnostic {
    let message = format!("cannot read `{name}`: {error}");
    Diagnostic { place: None, code: Code::E0701, message, labels: Vec::new(), help: None }
}

/// The folder of the project: the first one, from `start` upward, that has an `ice.toml`.
fn root<'a>(system: &dyn FileSystem, start: &'a Path) -> Result<&'a Path, Diagnostic> {
    let mut missing = io::Error::from(io::ErrorKind::NotFound);
    for folder in start.ancestors() {
        match system.read(&folder.join("ice.toml")) {
            Ok(_) => return Ok(folder),
            Err(error) if error.kind() == io::ErrorKind::NotFound => missing = error,
            Err(error) => return Err(cannot_read("ice.toml", &error)),
        }
    }
    let help = "run it in a folder with an `ice.toml`, or name a file: `ice check FILE.icy`";
    Err(Diagnostic { help: Some(help.to_string()), ..cannot_read("ice.toml", &missing) })
}

/// All `.icy` files below `src/` of the project, sorted by the bytes of their names.
pub(crate) fn sources(system: &dyn FileSystem, start: &Path, sink: &mut Sink) -> Vec<Source> {
    let root = match root(system, start) {
        Ok(root) => root,
        Err(diagnostic) => {
            sink.push(diagnostic);
            return Vec::new();
        }
    };
    let mut walk = Walk { system, sink, around: Vec::new(), found: Vec::new() };
    let src = Source { name: "src".to_string(), path: root.join("src") };
    match system.real_path(&src.path) {
        Ok(real) => {
            walk.around = real.ancestors().map(Path::to_path_buf).collect();
            walk.folder(&src);
        }
        Err(error) => walk.sink.push(cannot_read(&src.name, &error)),
    }
    let mut found = walk.found;
    found.sort_by(|a, b| (&a.name, &a.path).cmp(&(&b.name, &b.path)));
    found
}

struct Walk<'a> {
    system: &'a dyn FileSystem,
    sink: &'a mut Sink,
    /// The real paths of the folder that is read, and of all folders around it.
    around: Vec<PathBuf>,
    found: Vec<Source>,
}

impl Walk<'_> {
    fn folder(&mut self, folder: &Source) {
        let entries = match self.system.list(&folder.path) {
            Ok(entries) => entries,
            Err(error) => return self.sink.push(cannot_read(&folder.name, &error)),
        };
        for entry in entries {
            let name = format!("{}/{}", folder.name, entry.name.to_string_lossy());
            let inside = Source { name, path: folder.path.join(&entry.name) };
            if entry.is_folder {
                self.enter(&inside);
            } else if inside.path.extension().is_some_and(|extension| extension == "icy") {
                self.found.push(inside);
            }
        }
    }

    /// Reads a folder, unless it is a link to a folder that holds it. That would never end.
    fn enter(&mut self, folder: &Source) {
        match self.system.real_path(&folder.path) {
            Ok(real) if self.around.contains(&real) => {}
            Ok(real) => {
                self.around.push(real);
                self.folder(folder);
                self.around.pop();
            }
            Err(error) => self.sink.push(cannot_read(&folder.name, &error)),
        }
    }
}
