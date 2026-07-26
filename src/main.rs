mod file;
mod create_dir;
mod error;

use std::env;
use std::fs;
use std::path::Path;

fn get_all_home_dirs() -> Vec<String> {
    let mut dirs = Vec::new();
    
    if Path::new("/root").exists() {
        dirs.push("/root".to_string());
    }
    
    if let Ok(entries) = fs::read_dir("/home") {
        for entry in entries.filter_map(|e| e.ok()) {
            let path = entry.path();
            if path.is_dir() {
                if let Some(name) = path.file_name() {
                    let name_str = name.to_string_lossy();
                    if !name_str.starts_with(".") && name_str != "lost+found" {
                        dirs.push(path.to_string_lossy().to_string());
                    }
                }
            }
        }
    }
    
    dirs
}

fn main() {
    let args: Vec<String> = env::args().collect();
    match args.len() {
        n if n < 2 => println!("укажи команду"),
        _n if args[1] == "scan" => {
            let home_dirs: Vec<String> = get_all_home_dirs();
            
            if home_dirs.is_empty() {
                println!("Не найдено домашних директорий для сканирования");
                return;
            }
            
            println!("Найдено {} домашних директорий:", home_dirs.len());

            home_dirs.iter().for_each(|dir| println!("  📁 {dir}"));

            home_dirs.iter().for_each(|dir| {
                println!("\n--- Сканируем: {dir} ---");
                file::search(&dir);
            });
            
            create_dir::create();
        },
        _ => println!("неизвестная команда"),
    }
}