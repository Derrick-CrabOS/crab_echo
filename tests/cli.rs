use assert_cmd::cargo::cargo_bin_cmd;
use predicates::prelude::*;
use std::fs;

#[test]
fn dies_no_args() {
    let mut cmd = cargo_bin_cmd!("echo");
    cmd.assert()
        .failure()
        .stderr(predicate::str::contains("error: Missing text"))
        .stderr(predicate::str::contains("Usage:"));
}

#[test]
fn runs() {
    let mut cmd = cargo_bin_cmd!("echo");
    cmd.arg("hello").arg("world");
    cmd.assert()
        .success()
        .stdout(predicate::eq("hello world\n"));
}

#[test]
fn hello1() {
    let mut cmd = cargo_bin_cmd!("echo");
    cmd.arg("Hello there");
    let expected = fs::read_to_string("tests/expected/hello1.txt").unwrap();
    cmd.assert().success().stdout(predicate::eq(expected));
}

#[test]
fn hello2() {
    let mut cmd = cargo_bin_cmd!("echo");
    cmd.arg("Hello").arg("there");
    let expected = fs::read_to_string("tests/expected/hello2.txt").unwrap();
    cmd.assert().success().stdout(predicate::eq(expected));
}

#[test]
fn hello1_no_newline() {
    let mut cmd = cargo_bin_cmd!("echo");
    cmd.arg("-n").arg("Hello there");
    let expected = fs::read_to_string("tests/expected/hello1.n.txt").
        unwrap();
    cmd.assert().success().stdout(predicate::eq(expected));
}

#[test]
fn hello2_no_newline() {
    let mut cmd = cargo_bin_cmd!("echo");
    cmd.arg("-n").arg("Hello").arg("there");
    let expected = fs::read_to_string("tests/expected/hello2.n.txt").
        unwrap();
    cmd.assert().success().stdout(predicate::eq(expected));
}