//! Finding the project and its source files.

use std::io;
use std::path::{MAIN_SEPARATOR, Path, PathBuf};

use ice_base::{Code, Diagnostic, Sink};

use crate::FileSystem;

/// A source file: the name that messages show, and where it is read from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Source {
    /// The path as messages show it, with `/`.
    pub name: String,
    /// Where the file is.
    pub path: PathBuf,
}

impl Source {
    /// A path that was named on the command line.
    #[must_use]
    pub fn new(path: &Path) -> Self {
        let name = path.to_string_lossy().replace(MAIN_SEPARATOR, "/");
        Self { name, path: path.to_path_buf() }
    }
}

/// The message for something that cannot be read.
#[must_use]
pub fn cannot_read(name: &str, error: &io::Error) -> Diagnostic {
    let message = format!("cannot read `{name}`: {error}");
    Diagnostic { place: None, code: Code::E0701, message, labels: Vec::new(), help: None }
}

/// The folder of the project: the first one, from `start` upward, that has an `ice.toml`.
fn root<'a>(
    system: &dyn FileSystem,
    start: &'a Path,
    command: &str,
) -> Result<&'a Path, Diagnostic> {
    let mut missing = io::Error::from(io::ErrorKind::NotFound);
    for folder in start.ancestors() {
        match system.read(&folder.join("ice.toml")) {
            Ok(_) => return Ok(folder),
            Err(error) if error.kind() == io::ErrorKind::NotFound => missing = error,
            Err(error) => return Err(cannot_read("ice.toml", &error)),
        }
    }
    let help =
        format!("run it in a folder with an `ice.toml`, or name a file: `ice {command} FILE.icy`");
    Err(Diagnostic { help: Some(help), ..cannot_read("ice.toml", &missing) })
}

/// All `.icy` files below `src/` of the project, sorted by the bytes of their names. The project is the one that holds
/// the folder `start`. `command` is the command of `ice` that the help names if there is no project.
pub fn project_sources(
    system: &dyn FileSystem,
    start: &Path,
    command: &str,
    sink: &mut Sink,
) -> Vec<Source> {
    match root(system, start, command) {
        Ok(root) => {
            let src = Source { name: "src".to_string(), path: root.join("src") };
            below(system, &src, sink)
        }
        Err(diagnostic) => {
            sink.push(diagnostic);
            Vec::new()
        }
    }
}

/// The files that a named path stands for: if it is a folder, all `.icy` files below it, and otherwise itself.
pub fn named(system: &dyn FileSystem, path: &Path, sink: &mut Sink) -> Vec<Source> {
    let source = Source::new(path);
    // What is no folder is read as a file, and that says what is wrong with it.
    if system.list(path).is_err() {
        return vec![source];
    }
    let name = source.name.trim_end_matches('/').to_string();
    below(system, &Source { name, ..source }, sink)
}

/// All `.icy` files below a folder, sorted by the bytes of their names.
fn below(system: &dyn FileSystem, folder: &Source, sink: &mut Sink) -> Vec<Source> {
    let mut walk = Walk { system, sink, around: Vec::new(), found: Vec::new() };
    match system.real_path(&folder.path) {
        Ok(real) => {
            walk.around = real.ancestors().map(Path::to_path_buf).collect();
            walk.folder(folder);
        }
        Err(error) => walk.sink.push(cannot_read(&folder.name, &error)),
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

    /// Reads a folder, unless it is a link to a folder that holds one of those around it. That would never end, or lead
    /// out of a linked folder.
    fn enter(&mut self, folder: &Source) {
        match self.system.real_path(&folder.path) {
            Ok(real) if self.around.iter().any(|around| around.starts_with(&real)) => {}
            Ok(real) => {
                self.around.push(real);
                self.folder(folder);
                self.around.pop();
            }
            Err(error) => self.sink.push(cannot_read(&folder.name, &error)),
        }
    }
}
