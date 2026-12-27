//! Additional CLI contract coverage beyond scaffold.rs: the short help
//! alias, argument-combination fail-closed behavior, stream separation,
//! repeatability, and agreement between the CLI's message and the
//! `atto-gen-core` availability flag.

use std::process::Command;

fn run(args: &[&str]) -> (Option<i32>, String, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_atto-gen")).args(args).output().unwrap();
    (
        out.status.code(),
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

#[test]
fn short_help_alias_matches_long_help() {
    let long = run(&["--help"]);
    let short = run(&["-h"]);
    assert_eq!(long.0, Some(0));
    assert_eq!(short.0, Some(0));
    assert_eq!(long.1, short.1, "-h must produce the same help text as --help");
    assert!(short.2.is_empty(), "help writes only to stdout");
}

#[test]
fn success_and_failure_keep_streams_separate() {
    let help = run(&["--help"]);
    assert!(!help.1.is_empty());
    assert!(help.2.is_empty(), "successful help must not touch stderr");

    let failure = run(&["--nope"]);
    assert_eq!(failure.0, Some(2));
    assert!(failure.1.is_empty(), "failed runs must not write stdout");
    assert!(!failure.2.is_empty());
}

#[test]
fn version_flag_is_only_honored_alone() {
    // Paired with another argument the version flag no longer stands alone,
    // so the CLI fails closed instead of printing a version.
    let paired = run(&["--version", "sample.atto"]);
    assert_eq!(paired.0, Some(2));
    assert!(paired.1.is_empty());
    assert!(paired.2.contains("no action taken"));
}

#[test]
fn cli_message_agrees_with_core_availability_flag() {
    // The CLI says the independent implementation is unavailable; the
    // library boundary must carry the same fact, or the two surfaces drift.
    assert!(!atto_gen_core::IMPLEMENTED,
        "CLI claims unavailability but the core flag says otherwise");
    let (_, _, stderr) = run(&[]);
    assert!(stderr.contains("not implemented"),
        "CLI stderr must state the implementation status: {stderr}");
}

#[test]
fn fail_closed_is_stable_across_repeated_invocations() {
    for _ in 0..3 {
        let first = run(&["sample.atto"]);
        let second = run(&["--unknown"]);
        assert_eq!(first.0, Some(2));
        assert_eq!(second.0, Some(2));
        assert_eq!(first.2, second.2, "fail-closed message must be deterministic");
    }
}