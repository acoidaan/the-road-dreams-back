use crate::icon::{ICON, icon};
use std::fmt::Write;
use std::path::{Path, PathBuf};
use std::{fs, io};

// on linux the icon of a program is not inside it, the desktop looks for it in two files

/// the desktop joins the window with its icon by this name
pub const NAME: &str = "the-road-dreams-back";

/// put the game in the list of programs of this user, with its icon
pub fn install() -> io::Result<PathBuf> {
    let share = crate::dreams::share().ok_or(io::ErrorKind::NotFound)?;
    let icons = share.join("icons/hicolor/scalable/apps");
    let programs = share.join("applications");
    fs::create_dir_all(&icons)?;
    fs::create_dir_all(&programs)?;
    let picture = icons.join(format!("{NAME}.svg"));
    fs::write(&picture, drawing())?;
    let file = programs.join(format!("{NAME}.desktop"));
    fs::write(&file, entry(&std::env::current_exe()?, &picture))?;
    Ok(file)
}

fn entry(program: &Path, picture: &Path) -> String {
    // these letters mean something else there
    let mut quoted = String::new();
    for letter in program.display().to_string().chars() {
        match letter {
            '\\' => quoted.push_str(r"\\\\"),
            '"' | '`' | '$' => quoted.extend([r"\\", letter.encode_utf8(&mut [0; 4])]),
            '%' => quoted.push_str("%%"),
            _ => quoted.push(letter),
        }
    }
    format!(
        "[Desktop Entry]\nType=Application\nName=The Road Dreams Back\n\
         Comment=Drive at night and remember\nComment[es]=Conduce de noche y recuerda\n\
         Exec=\"{quoted}\"\nIcon={}\nCategories=Game;\nStartupWMClass={NAME}\n",
        picture.display()
    )
}

/// a square for each pixel, so it is sharp in any size
fn drawing() -> String {
    let mut file = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {ICON} {ICON}\" \
         shape-rendering=\"crispEdges\">\n"
    );
    for (i, pixel) in icon().chunks(4).enumerate() {
        if let [red, green, blue, 255] = pixel {
            let (x, y) = (i % ICON, i / ICON);
            writeln!(
                file,
                "<path fill=\"#{red:02x}{green:02x}{blue:02x}\" d=\"M{x} {y}h1v1h-1z\"/>"
            )
            .unwrap();
        }
    }
    file + "</svg>\n"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_strange_folder_is_still_found() {
        let text = entry(Path::new("/my \"games\"/100%/road"), Path::new("/a.svg"));
        assert!(
            text.contains(r#"Exec="/my \\"games\\"/100%%/road""#),
            "{text}"
        );
    }

    #[test]
    fn the_icon_has_all_its_pixels() {
        let solid = icon().chunks(4).filter(|pixel| pixel[3] == 255).count();
        assert_eq!(drawing().matches("<path").count(), solid);
        assert!(solid > ICON * ICON / 2);
    }
}
