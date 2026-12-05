//==============================================================================
//! Integration tests that check the standard output.
//!
//! # Metadata
//! - Author: [`David Wallace Croft`]
//! - Copyright: &copy; 2024-2026 [`CroftSoft Inc`]
//! - Created: 2024-04-06
//! - Updated: 2026-12-04
//!
//! [`CroftSoft Inc`]: https://www.croftsoft.com/
//! [`David Wallace Croft`]: https://www.croftsoft.com/people/david/
//==============================================================================

use ::assert_cmd::assert::Assert;
use ::assert_cmd::prelude::*;
use ::predicates::prelude::*;
use ::std::env::{self, consts};
use ::std::path::PathBuf;
use ::std::process::Command;

fn make_command() -> Command {
  let executable: String =
    format!("examples/example-commander{}", consts::EXE_SUFFIX);

  let mut dir: PathBuf = env::current_exe().expect("current_exe");

  dir.pop();

  loop {
    let path: PathBuf = dir.join(&executable);

    if path.is_file() {
      return Command::new(path);
    }

    assert!(dir.pop(), "Binary not found");
  }
}

#[test]
fn test_output_no_args() {
  let mut command: Command = make_command();

  let assert: Assert = command.assert();

  let success: Assert = assert.success();

  let _stdout: Assert =
    success.stdout("\nWhat is your name? [World]: Hello, World!\n");
}

#[test]
fn test_output_args_help() {
  make_command().args(["--help"]).assert().success().stdout(
    r#"
CroftSoft Commander Example
Copyright © 2022-2026 CroftSoft Inc
David Wallace Croft <david@CroftSoft.com>
Command-line arguments parser example

OPTIONS:
  -h, --help         Show command-line options
  -i, --interactive  true/false, defaults to true
  -n, --name         Any value not starting with a hyphen (-)
  -q, --quiet        Suppress the exclamation mark
"#,
  );
}

#[test]
fn test_output_args_help_verboten() {
  make_command()
    .args(["--help=true"])
    .assert()
    .success()
    .stdout(
      "Verboten value present for option at argument index 1: \"help\"\n",
    );
}

#[test]
fn test_output_args_interactive_invalid() {
  make_command()
    .args(["-i=invalid"])
    .assert()
    .success()
    .stdout(
      "Invalid value for option at argument index 1 character index 0: 'i'\n",
    );
}

#[test]
fn test_output_args_name_long() {
  make_command()
    .args(["--name=David"])
    .assert()
    .success()
    .stdout("\nWhat is your name? [David]: Hello, David!\n");
}

#[test]
fn test_output_args_name_required_value_missing() {
  make_command().args(["--name"]).assert().success().stdout(
    "Required value missing for option at argument index 1: \"name\"\n",
  );
}

#[test]
fn test_output_args_name_short() {
  make_command()
    .args(["-n=David"])
    .assert()
    .success()
    .stdout("\nWhat is your name? [David]: Hello, David!\n");
}

#[test]
fn test_output_args_name_value_missing_after_equals() {
  make_command().args(["--name="]).assert().success().stdout(
    "Value missing after equals for option at argument index 1: \"name\"\n",
  );
}

#[test]
fn test_output_args_non_interactive_equals() {
  make_command()
    .args(["-i=false"])
    .assert()
    .success()
    .stdout("Hello, World!\n");
}

#[test]
fn test_output_args_non_interactive_quiet() {
  make_command()
    .args(["-qi=false"])
    .assert()
    .success()
    .stdout("Hello, World.\n");
}

#[test]
fn test_output_args_non_interactive_long_equals() {
  make_command()
    .args(["--interactive=false"])
    .assert()
    .success()
    .stdout("Hello, World!\n");
}

#[test]
fn test_output_args_non_interactive_name() {
  make_command()
    .args([
      "-i=false", "-n=David",
    ])
    .assert()
    .success()
    .stdout("Hello, David!\n");
}

#[test]
fn test_output_args_non_interactive_name_predicate() {
  make_command()
    .args([
      "--interactive=false",
      "--name=David",
    ])
    .assert()
    .success()
    .stdout(predicate::str::contains("David"));
}

#[test]
fn test_output_args_unknown_long() {
  make_command()
    .args(["--unknown"])
    .assert()
    // TODO: Should this be failure?
    .success()
    // TODO: Should this go to standard error?
    .stdout("Unknown option at argument index 1: \"unknown\"\n");
}

#[test]
fn test_output_args_unknown_short() {
  make_command()
    .args(["-u"])
    .assert()
    // TODO: Should this be failure?
    .success()
    // TODO: Should this go to standard error?
    .stdout("Unknown option at argument index 1 character index 0: 'u'\n");
}

#[test]
fn test_output_args_unknown_option_value() {
  make_command()
    .args(["--unknown=true"])
    .assert()
    // TODO: Should this be failure?
    .success()
    // TODO: Should this go to standard error?
    .stdout("Unknown option at argument index 1: \"unknown\"\n");
}
