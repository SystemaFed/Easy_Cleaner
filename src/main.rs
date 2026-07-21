mod file;
mod create_dir;
mod error;

use std::env;

fn main() {
    let args: Vec<String> = env::args().collect();
    match args.len() {
        n if n < 2 => println!("укажи команду"),
        _n if args[1] == "scan" => {
            file::search();
            create_dir::create();
        },
        _ => println!("неизвестная команда"),
    }
}