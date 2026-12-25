//! What the frozen Rust says, for the Blood core to be held to. `blood/gate.sh` runs both halves.
//!
//! `cut DIR` writes the tables Blood does not type out by hand. `corpus PART` pours out a
//! quarter of the gate's cases with the answers Rust gives. Only the public face of
//! `strata-core` is used.
mod corpus;
mod cut;
mod prose;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.iter().map(String::as_str).collect::<Vec<_>>().as_slice() {
        ["cut", dir] => cut::write(std::path::Path::new(dir)),
        ["prose", dir] => prose::compare(std::path::Path::new(dir)),
        ["corpus", part] if corpus::PARTS.contains(part) => corpus::write(part),
        _ => {
            eprintln!("usage: strata-oracle cut DIR | prose DIR | corpus {}", corpus::PARTS.join("|"));
            std::process::exit(2);
        }
    }
}
