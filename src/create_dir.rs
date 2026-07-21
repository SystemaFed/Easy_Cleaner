use std::fs;
use std::path::Path;

use crate::error;

pub fn create() {
    Path::new("/opt/easy_clean").exists()
        .then(|| println!("папка есть"))
        .unwrap_or_else(|| error::handle(fs::create_dir_all("/opt/easy_clean"
        )));
}

pub fn files(folder: &str) {
    error::handle(fs::create_dir_all(format!("/opt/easy_clean/{folder}")));
}
