//! Rebuilds the crate when an embedded migration changes.

fn main() {
    println!("cargo::rerun-if-changed=database/migrations");
}
