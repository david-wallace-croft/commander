//==============================================================================
//! CroftSoft Commander library usage example application
//!
//! # Metadata
//! - Copyright: &copy; 2022-2026 [`CroftSoft Inc`]
//! - Author: [`David Wallace Croft`]
//! - Created: 2022-01-15
//! - Updated: 2026-04-17
//!
//! [`CroftSoft Inc`]: https://www.croftsoft.com/
//! [`David Wallace Croft`]: https://www.croftsoft.com/people/david/
//==============================================================================

use std::io::{Error, Stdin, Write, stdin, stdout};

use commander::parse::parse_error::ParseError;
use commander::parse::parse_output::ParseOutput;
use commander::print;
use constants::{HELP_INFO, NAME_DEFAULT, NAME_PROMPT};

pub mod constants;

#[cfg(test)]
mod test;

#[derive(Debug)]
pub struct OptionValues {
  pub errors: Vec<ParseOutput>,
  pub help_wanted: bool,
  pub interactive: Result<bool, ParseError>,
  pub name_option: Option<String>,
  pub quiet: bool,
  pub unknown: Vec<ParseOutput>,
}

#[must_use]
pub fn ask(
  prompt: &str,
  default: &str,
) -> String {
  loop {
    println!();

    print!("{prompt} [{default}]: ");

    let _flush_result: Result<(), Error> = stdout().flush();

    let mut buffer: String = String::new();

    let stdin: Stdin = stdin();

    let result: Result<usize, Error> = stdin.read_line(&mut buffer);

    match result {
      Ok(_) => {
        let trimmed_buffer: &str = buffer.trim();

        if trimmed_buffer.is_empty() {
          return default.to_string();
        }

        return trimmed_buffer.to_string();
      },
      Err(error) => println!("ERROR: {error}"),
    }
  }
}

pub fn main(option_values: OptionValues) {
  if option_values.help_wanted {
    HELP_INFO.print();

    return;
  }

  if option_values.errors.is_empty() && option_values.unknown.is_empty() {
    let greeting: String = make_greeting(option_values);

    println!("{greeting}");

    return;
  }

  if !option_values.errors.is_empty() {
    print::print_error_options(&option_values.errors);
  }

  if !option_values.unknown.is_empty() {
    print::print_unknown_options(&option_values.unknown);
  }
}

// private functions

fn make_greeting(option_values: OptionValues) -> String {
  let name: String = match option_values.name_option {
    Some(arg_name) => {
      if option_values.interactive.is_ok() && option_values.interactive.unwrap()
      {
        ask(NAME_PROMPT, &arg_name)
      } else {
        arg_name
      }
    },
    None => {
      if option_values.interactive.is_ok() && option_values.interactive.unwrap()
      {
        ask(NAME_PROMPT, NAME_DEFAULT)
      } else {
        NAME_DEFAULT.to_string()
      }
    },
  };

  let terminal_punctuation: char = if option_values.quiet {
    '.'
  } else {
    '!'
  };

  format!("Hello, {name}{terminal_punctuation}")
}
