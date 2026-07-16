use std::fs;
use std::path::Path;

pub fn create() {
    if Path::new("/opt/easy_clean").exists() {
        println!("папка есть");
    } else {
        fs::create_dir_all("/opt/easy_clean").unwrap();
    }
}
