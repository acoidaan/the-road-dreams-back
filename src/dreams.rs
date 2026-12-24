use crate::story::Ending;
use std::path::PathBuf;

const FILE: &str = "dreams.txt";

/// what is saved goes here, or nothing if the system doesn't say where to keep things
fn file(name: &str) -> Option<PathBuf> {
    let folder = |name: &str| std::env::var_os(name).map(PathBuf::from);
    let base = folder("XDG_DATA_HOME")
        .or_else(|| folder("APPDATA"))
        .or_else(|| folder("HOME").map(|home| home.join(".local/share")))?;
    Some(base.join("the-road-dreams-back").join(name))
}

/// the text of a saved file, empty if there isn't one
pub fn recall(name: &str) -> String {
    let text = file(name).and_then(|path| std::fs::read_to_string(path).ok());
    text.unwrap_or_default()
}

/// the game goes on if it can't be written, it only forgets
pub fn keep(name: &str, text: &str) {
    let Some(path) = file(name) else { return };
    let folder = path.parent().map_or(Ok(()), std::fs::create_dir_all);
    if let Err(error) = folder.and_then(|_| std::fs::write(&path, text)) {
        eprintln!("{name} will be forgotten: {error}");
    }
}

/// every ending so far, the last one is the newest
pub fn load() -> Vec<Ending> {
    read(&recall(FILE))
}

pub fn save(dreams: &[Ending]) {
    keep(FILE, &write(dreams));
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
