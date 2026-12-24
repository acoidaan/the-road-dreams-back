#[path = "src/icon.rs"]
mod icon;

use icon::{ICON, icon};
use std::path::Path;
use std::process::Command;
use std::{env, fs};

/// give the windows program its icon. Without the tool that does it the game is the same
fn main() {
    println!("cargo:rerun-if-changed=src/icon.rs");
    if env::var_os("CARGO_CFG_WINDOWS").is_none() {
        return;
    }
    let folder = env::var_os("OUT_DIR").unwrap();
    let folder = Path::new(&folder);
    fs::write(folder.join("icon.ico"), windows_icon()).unwrap();
    fs::write(folder.join("icon.rc"), "1 ICON \"icon.ico\"").unwrap();
    let made = ["x86_64-w64-mingw32-windres", "windres"]
        .iter()
        .any(|tool| {
            let mut command = Command::new(tool);
            command.args(["icon.rc", "icon.o"]).current_dir(folder);
            command.status().is_ok_and(|status| status.success())
        });
    if made {
        println!("cargo:rustc-link-arg-bins={}/icon.o", folder.display());
    } else {
        println!("cargo:warning=there is no windres, the program will not have an icon");
    }
}

/// the same picture in four sizes, the way windows keeps them
fn windows_icon() -> Vec<u8> {
    let small = icon();
    let scales = [1, 2, 4, 8];
    let mut file = vec![0, 0, 1, 0, scales.len() as u8, 0];
    let mut pictures = Vec::new();
    for scale in scales {
        let size = ICON * scale;
        let start = 6 + 16 * scales.len() + pictures.len();
        let mut picture = Vec::new();
        // the height counts twice because of the mask that goes after the colors
        for number in [40, size, size * 2, 1 | 32 << 16, 0, 0, 0, 0, 0, 0] {
            picture.extend((number as u32).to_le_bytes());
        }
        // from the bottom to the top, and blue goes first
        for y in (0..size).rev() {
            for x in 0..size {
                let i = (y / scale * ICON + x / scale) * 4;
                picture.extend([small[i + 2], small[i + 1], small[i], small[i + 3]]);
            }
        }
        picture.resize(picture.len() + size * size / 8, 0);
        // 256 doesn't fit in a byte, and windows reads the 0 as that
        file.extend([size as u8, size as u8, 0, 0, 1, 0, 32, 0]);
        file.extend((picture.len() as u32).to_le_bytes());
        file.extend((start as u32).to_le_bytes());
        pictures.extend(picture);
    }
    file.extend(pictures);
    file
}
