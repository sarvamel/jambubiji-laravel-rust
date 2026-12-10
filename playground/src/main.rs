//! A small Laravel for Rust application used to exercise the package.

use std::process::ExitCode;

mod app;

fn main() -> ExitCode {
    app::configure().run()
}
