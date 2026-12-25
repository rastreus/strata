//! What the frozen Rust says, for the Blood core to be held to. `blood/gate.sh` runs both halves.
//!
//! `cut DIR` writes the tables Blood does not type out by hand. `prose DIR` holds what the
//! people say there to what they say here. `corpus PART` pours out one part of the gate's cases
//! with the answers Rust gives, and `trace FILE` what it shows along a journey. Only the public face of
//! `strata-core` is used.
extern crate alloc;

mod asked;
mod corpus;
mod cut;
mod fights;
mod play;
mod prose;
mod said;
mod seen;
mod ties;
mod watch;

// The core keeps its roads to itself. This is the same file, read again, and these are the
// names it asks for.
use strata_core::{dialogue, distinctive::Distinctive, doorstep, folk, raising, species, state, told, world};
#[allow(dead_code)]
#[path = "../../../crates/strata-core/src/roads.rs"]
mod roads;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.iter().map(String::as_str).collect::<Vec<_>>().as_slice() {
        ["cut", dir] => cut::write(std::path::Path::new(dir)),
        ["prose", dir] => prose::compare(std::path::Path::new(dir)),
        ["corpus", part] if corpus::PARTS.contains(part) => corpus::write(part),
        ["trace", file] => corpus::trace(file),
        _ => {
            eprintln!("usage: strata-oracle cut DIR | prose DIR | trace FILE | corpus {}", corpus::PARTS.join("|"));
            std::process::exit(2);
        }
    }
}
