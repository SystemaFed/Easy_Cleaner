use std::fmt::Display;
use std::process;

pub fn handle<T, E: Display>(result: Result<T, E>) -> T {
    match result {
        Ok(value) => value,
        Err(error) => {
            eprintln!("[easy_clean] Ошибка: {}", error);
            process::exit(1);
        }
    }
}
