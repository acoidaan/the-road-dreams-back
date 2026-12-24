use crate::story::Ending;
use std::fs::File;
use std::io::{Result, Write};
use std::path::{Path, PathBuf};

const FILE: &str = "dreams.txt";

/// what is saved goes here, or nothing if the system doesn't say where to keep things
fn file(name: &str) -> Option<PathBuf> {
    let folder = |name: &str| {
        let path = std::env::var_os(name).map(PathBuf::from);
        path.filter(|path| path.is_absolute())
    };
    let base = folder("XDG_DATA_HOME")
        .or_else(|| folder("APPDATA"))
        .or_else(|| folder("HOME").map(|home| home.join(".local/share")))?;
    Some(base.join("the-road-dreams-back").join(name))
}

/// the text of a saved file, empty if there isn't one
pub fn recall(name: &str) -> String {
    let bytes = file(name).and_then(|path| std::fs::read(path).ok());
    // a broken letter only spoils its line
    String::from_utf8_lossy(&bytes.unwrap_or_default()).into_owned()
}

/// write a whole file
pub fn keep(name: &str, text: &str) {
    put(name, |path| std::fs::write(path, text));
}

/// the game goes on if it can't be written, it only forgets
fn put(name: &str, write: impl FnOnce(&Path) -> Result<()>) {
    let Some(path) = file(name) else { return };
    let folder = path.parent().map_or(Ok(()), std::fs::create_dir_all);
    if let Err(error) = folder.and_then(|_| write(&path)) {
        eprintln!("{name} will be forgotten: {error}");
    }
}

/// every ending so far, the last one is the newest
pub fn load() -> Vec<Ending> {
    read(&recall(FILE))
}

/// write the ones after the first count. What is already in the file is never touched,
/// because the testing menu can make the game forget
pub fn save(dreams: &[Ending], count: usize) {
    let new = write(dreams.get(count..).unwrap_or_default());
    if !new.is_empty() {
        put(FILE, |path| {
            let mut file = File::options().append(true).create(true).open(path)?;
            file.write_all(new.as_bytes())
        });
    }
}

/// one ending in each line
fn write(dreams: &[Ending]) -> String {
    dreams
        .iter()
        .map(|one| format!("{}\n", one.name()))
        .collect()
}

/// lines that are not an ending are ignored
fn read(text: &str) -> Vec<Ending> {
    let find = |line: &str| Ending::ALL.into_iter().find(|one| one.name() == line);
    text.lines().filter_map(find).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dreams_are_read_as_they_were_written() {
        assert_eq!(read(&write(&Ending::ALL)), Ending::ALL);
        assert_eq!(read("nothing\nTHE BED\n\n"), [Ending::Bed]);
    }
}
