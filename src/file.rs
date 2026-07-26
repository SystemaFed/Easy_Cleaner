use std::fs;
use colored::Colorize;

use crate::create_dir;
use crate::error;

pub fn search(dir: &str) {
    let entries: fs::ReadDir = error::handle(fs::read_dir(dir));
    
    let entries: Vec<_> = entries.collect();
    
    println!("📂 Сканируем: {dir}");
    
    entries.iter()
        .filter_map(|entry| match entry {
            Ok(entry) => Some(entry.path()),
            Err(e) => {
                eprintln!("Ошибка: {e}");
                None
            }
        })
        .filter(|path| {
            path.file_name()
                .map(|name| !name.to_string_lossy().starts_with("."))
                .unwrap_or(true)
        })
        .filter(|path| path.is_file())
        .for_each(|path| {
            println!("{} {}", "📄 Файлик:".blue(), path.display());
            
            match path.extension() {
                Some(ext) => {
                    create_dir::files(&ext.to_string_lossy());
                    println!("   Расширение: {}", ext.to_string_lossy().green());
                },
                None => println!("   Расширения нет"),
            }
        });
}