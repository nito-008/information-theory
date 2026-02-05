use std::collections::HashMap;
use std::error::Error;
use std::fs::File;
use std::io::prelude::*;
use std::path::Path;

fn main() {
    let path = Path::new("holmes.txt");
    let display = path.display();

    let mut file = match File::open(&path) {
        Err(why) => panic!("couldn't open {}: {}", display, why),
        Ok(file) => file,
    };

    let mut s = String::new();
    match file.read_to_string(&mut s) {
        Err(why) => panic!("couldn't read {}: {}", display, why),
        Ok(_) => print!("{} contains:\n{}", display, s),
    }

    // 1-1
    let mut char_count: HashMap<char, u32> = HashMap::new();

    for c in s.chars() {
        let lower_c = c.to_ascii_lowercase();
        *char_count.entry(lower_c).or_insert(0) += 1;
    }

    for (ch, count) in &char_count {
        println!("'{}': {}", ch, count);
    }

    // 1-2
}
