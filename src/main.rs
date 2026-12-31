// Copyright © 2023-2026 Common (CMN) library. All rights reserved.
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! This is the main entry point for the cmn application.
//!
//! The manual page is `man/cmn.1`; `tests/test_man.rs` compares it with
//! [`HELP`].

/// What `cmn --help` prints.
const HELP: &str = "\
Print a greeting from the CMN library of constants

Usage: cmn [OPTIONS]

Options:
  -h, --help     Print help
  -V, --version  Print version
";

/// What `cmn --version` prints.
const VERSION: &str = concat!("cmn ", env!("CARGO_PKG_VERSION"), "\n");

/// The text that `arg` asks for, if it is an option.
fn option_text(arg: &str) -> Option<&'static str> {
    match arg {
        "-h" | "--help" => Some(HELP),
        "-V" | "--version" => Some(VERSION),
        _ => None,
    }
}

fn main() {
    if let Some(text) =
        std::env::args().skip(1).find_map(|arg| option_text(&arg))
    {
        print!("{text}");
        return;
    }
    // Call the `run()` function from the `Common (CMN)` module.
    if let Err(err) = cmn::run() {
        eprintln!("Error running cmn: {}", err);
        std::process::exit(1);
    }
}
