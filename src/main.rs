mod file;
mod create_dir;
mod error;

use std::env;

fn start() {
   file::search();
   create_dir::create();
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() <2 {
        println!("укажи команду");
    }

    if args[1] == "scan" {
        start();
    }
}

