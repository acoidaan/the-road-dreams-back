use crate::parts::Part;
use crate::places::Memory;
use crate::story::{Ending, Question};
use std::fs::File;
use std::io::{Result, Write};
use std::path::{Path, PathBuf};

const FILE: &str = "dreams.txt";
const MEMORY: &str = "memory.txt";

/// what goes with you from one dream to the next one
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Kept {
    pub found: Vec<Memory>,
    /// true if it was honest
    pub answers: Vec<(Question, bool)>,
    pub parts: Vec<Part>,
}

/// where the programs of this user keep things, or nothing if the system doesn't say it
pub fn share() -> Option<PathBuf> {
    let folder = |name: &str| {
        let path = std::env::var_os(name).map(PathBuf::from);
        path.filter(|path| path.is_absolute())
    };
    folder("XDG_DATA_HOME")
        .or_else(|| folder("APPDATA"))
        .or_else(|| folder("HOME").map(|home| home.join(".local/share")))
}

/// what is saved goes here
fn file(name: &str) -> Option<PathBuf> {
    Some(share()?.join("the-road-dreams-back").join(name))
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

pub fn load_kept() -> Kept {
    read_kept(&recall(MEMORY))
}

pub fn save_kept(kept: &Kept) {
    keep(MEMORY, &write_kept(kept));
}

/// a new game starts without endings
pub fn forget() {
    keep(FILE, "");
}

/// one thing in each line
fn write_kept(kept: &Kept) -> String {
    let found = kept.found.iter().map(|one| format!("memory {one:?}\n"));
    let said = |(one, honest): &(Question, bool)| format!("answer {one:?} {honest}\n");
    let parts = kept.parts.iter().map(|one| format!("part {one:?}\n"));
    found
        .chain(kept.answers.iter().map(said))
        .chain(parts)
        .collect()
}

/// lines that can't be understood are ignored, and nothing is kept twice
fn read_kept(text: &str) -> Kept {
    let mut kept = Kept::default();
    for line in text.lines() {
        let words: Vec<&str> = line.split_whitespace().collect();
        match words[..] {
            ["memory", name] => {
                let one = Memory::ALL
                    .into_iter()
                    .find(|one| format!("{one:?}") == name);
                kept.found
                    .extend(one.filter(|one| !kept.found.contains(one)));
            }
            ["answer", name, honest @ ("true" | "false")] => {
                let new = |one: &Question| kept.answers.iter().all(|said| said.0 != *one);
                let one = Question::ALL
                    .into_iter()
                    .find(|one| format!("{one:?}") == name);
                let one = one.filter(new).map(|one| (one, honest == "true"));
                kept.answers.extend(one);
            }
            ["part", name] => {
                let one = Part::ALL.into_iter().find(|one| format!("{one:?}") == name);
                kept.parts
                    .extend(one.filter(|one| !kept.parts.contains(one)));
            }
            _ => {}
        }
    }
    kept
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

    #[test]
    fn what_you_keep_is_read_as_it_was_written() {
        let kept = Kept {
            found: Memory::ALL.to_vec(),
            answers: Question::ALL
                .map(|one| (one, one == Question::Toll))
                .to_vec(),
            parts: Part::ALL.to_vec(),
        };
        let text = write_kept(&kept);
        assert_eq!(read_kept(&text), kept);
        assert_eq!(read_kept(&text.repeat(2)), kept);
        let broken = "memory\nmemory Nothing\nanswer Call maybe\npart Radar Radar\n\nTape";
        assert_eq!(read_kept(broken), Kept::default());
    }
}
