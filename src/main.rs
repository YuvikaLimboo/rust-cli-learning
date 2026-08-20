//catching the thief
use clap::Parser;

#[derive(Parser)]

struct Hints {
thief: String,
map: std::path::PathBuf,
}

fn main () {

let args = Hints::parse();
let caught = std::fs::read_to_string(&args.map).expect("Failed to read the map file");

 for catch in caught.lines() {

if catch.contains(&args.thief) {
    println!("The thief has been caught!");
}

 }
}



