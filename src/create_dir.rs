use std::fs;
use std::path::Path;

pub fn create() {
    if Path::new("/opt/easy_clean").exists() {
        println!("папка есть");
    } else {
        fs::create_dir_all("/opt/easy_clean").unwrap();
    }
}

pub fn files(folder: &str) {
    let path = format!("/opt/easy_clean/{}", folder);
    fs::create_dir_all(path).unwrap();
}
