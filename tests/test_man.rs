// Copyright © 2023-2026 Common (CMN) library. All rights reserved.
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! The manual page `man/cmn.1` says what the program does.
//!
//! `cmn` reads its own arguments, so nothing can generate the page. These
//! tests compare it with `cmn --help`, both ways, and run its examples.

#![cfg(feature = "std")]

use assert_cmd::Command;
use std::collections::BTreeSet;

const PAGE: &str = include_str!("../man/cmn.1");

/// Runs `cmn` and returns what it prints; it must end with 0 and be
/// silent on the standard error.
fn stdout_of(args: &[&str]) -> String {
    let out = Command::cargo_bin("cmn")
        .expect("cmn binary should build")
        .args(args)
        .assert()
        .success()
        .get_output()
        .clone();
    assert!(out.stderr.is_empty(), "stderr of cmn {args:?}");
    String::from_utf8(out.stdout).unwrap()
}

/// The options that a help text lists, each as it is written
/// there, such as `-h, --help`.
fn listed_in_help(help: &str) -> BTreeSet<String> {
    help.lines()
        .filter_map(|line| line.strip_prefix("  "))
        .filter_map(|line| line.trim_start().split("  ").next())
        .map(str::to_string)
        .collect()
}

/// The lines of one section of the page.
fn section(name: &str) -> Vec<&'static str> {
    PAGE.lines()
        .skip_while(|line| *line != format!(".SH {name}"))
        .skip(1)
        .take_while(|line| !line.starts_with(".SH "))
        .collect()
}

/// The options that the page lists: the line after each `.TP`, without
/// its fonts.
fn listed_in_page() -> BTreeSet<String> {
    section("OPTIONS")
        .windows(2)
        .filter(|pair| pair[0] == ".TP")
        .map(|pair| plain(pair[1]))
        .collect()
}

/// A line of the page without its fonts and escapes.
fn plain(line: &str) -> String {
    line.replace("\\fB", "")
        .replace("\\fI", "")
        .replace("\\fR", "")
        .replace("\\-", "-")
        .replace("\\(ga", "`")
}

#[test]
fn page_and_help_list_the_same() {
    let help = listed_in_help(&stdout_of(&["--help"]));
    assert!(help.contains("-h, --help"), "help was: {help:?}");
    assert_eq!(listed_in_page(), help);
}

#[test]
fn page_names_the_version_of_the_program() {
    let version = stdout_of(&["--version"]);
    assert_eq!(version, format!("cmn {}\n", env!("CARGO_PKG_VERSION")));
    let title = PAGE.lines().find(|l| l.starts_with(".TH ")).unwrap();
    assert!(
        title.contains(&format!("\"{}\"", version.trim_end())),
        "title was: {title}"
    );
}

#[test]
fn page_examples_print_what_the_page_shows() {
    let lines = section("EXAMPLES");
    let mut shown = 0;
    for block in lines.split(|line| *line == ".EX").skip(1) {
        let mut block = block.iter().take_while(|l| **l != ".EE");
        let command = block.next().unwrap();
        let args: Vec<&str> = command
            .strip_prefix("$ cmn")
            .unwrap()
            .split(' ')
            .skip(1)
            .collect();
        let expected: Vec<String> = block.map(|l| plain(l)).collect();
        let printed = stdout_of(&args);
        if !expected.is_empty() {
            assert_eq!(printed.lines().collect::<Vec<_>>(), expected);
            shown += 1;
        }
    }
    assert!(shown > 0, "no example of the page shows its output");
}

#[test]
fn arguments_that_are_not_options_are_ignored() {
    assert_eq!(stdout_of(&["unknown"]), stdout_of(&[]));
}
