use std::fmt::Display;

pub fn handle<T, E: Display>(result: Result<T, E>) -> T {
    match result {
        Ok(value) => value,
        Err(error) => {
            eprintln!("[easy_clean] Ошибка: {error}");
            std::process::exit(1);
        }
    }
}
