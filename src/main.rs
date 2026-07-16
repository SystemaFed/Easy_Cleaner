mod file;
mod create_dir;

use std::env;

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() <2 {
        println!("укажи команду");
    }

    if args[1] == "scan" {
        println!("в разработке!");
    }

   //file::search();
   //create_dir::create();
}
