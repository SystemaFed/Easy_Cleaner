use std::fs;
use colored::Colorize;

use crate::create_dir;
use crate::error;

pub fn search() {
    let entries = error::handle(fs::read_dir("/root/"));

    for entry in entries {
        let path = error::handle(entry).path();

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
