use crate::story::Ending;
use std::path::PathBuf;

/// where the endings are remembered, or nothing if the system doesn't say where to keep things
fn file() -> Option<PathBuf> {
    let folder = |name: &str| std::env::var_os(name).map(PathBuf::from);
    let base = folder("XDG_DATA_HOME")
        .or_else(|| folder("APPDATA"))
        .or_else(|| folder("HOME").map(|home| home.join(".local/share")))?;
    Some(base.join("the-road-dreams-back").join("dreams.txt"))
}

/// every ending so far, the last one is the newest
pub fn load() -> Vec<Ending> {
    let text = file().and_then(|path| std::fs::read_to_string(path).ok());
    read(&text.unwrap_or_default())
}

/// the game goes on if it can't be written, it only forgets
pub fn save(dreams: &[Ending]) {
    let Some(path) = file() else { return };
    let folder = path.parent().map_or(Ok(()), std::fs::create_dir_all);
    if let Err(error) = folder.and_then(|_| std::fs::write(&path, write(dreams))) {
        eprintln!("this dream will be forgotten: {error}");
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
