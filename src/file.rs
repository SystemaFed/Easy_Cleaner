use std::fs;
use colored::Colorize;

use crate::create_dir;

pub fn search() {
    let entries = fs::read_dir("/root/").unwrap();

    for entry in entries {
        let path = entry.unwrap().path();

        if let Some(name) = path.file_name() {
            if name.to_string_lossy().starts_with(".") {
                continue;
            }
        }

        if path.is_file() {
            println!("{} {}", "Это файлик:".blue(), path.display());

            if let Some(extension) = path.extension() {
                create_dir::files(&extension.to_string_lossy());
                println!("Расширение: {}", extension.to_string_lossy());
            } else {
                println!("Расширения нет");
            }
        }
    }
}
