use std::fs;
use std::path::Path;

use crate::error;

pub fn create() {
    if Path::new("/opt/easy_clean").exists() {
        println!("папка есть");
    } else {
        error::handle(fs::create_dir_all("/opt/easy_clean"));
    }
}

pub fn files(folder: &str) {
    let path = format!("/opt/easy_clean/{}", folder);
    error::handle(fs::create_dir_all(path));
}
