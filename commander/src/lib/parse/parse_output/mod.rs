//==============================================================================
//! Module for [`ParseOutput`]
//!
//! # Metadata
//! - Copyright: &copy; 2024-2026 [`CroftSoft Inc`]
//! - Author: [`David Wallace Croft`]
//! - Created: 2024-05-27
//! - Updated: 2026-12-02
//!
//! [`CroftSoft Inc`]: https://www.croftsoft.com/
//! [`David Wallace Croft`]: https://www.croftsoft.com/people/david/
//==============================================================================

use crate::parse::parse_found::ParseFound;

use super::parse_error::ParseError;

#[cfg(test)]
mod test;

//------------------------------------------------------------------------------
/// The output of parsing an option from the command-line arguments
//------------------------------------------------------------------------------
#[derive(Clone, Debug, PartialEq)]
pub struct ParseOutput {
  pub error: Option<ParseError>,
  pub found: ParseFound,
  /// The id of the option configuration that matched
  pub known: Option<String>,
  // TODO: Does this need to be OsString?
  pub value: Option<String>,
}

// TODO: Maybe use Visitor on different option types after making a ParseOutput

impl ParseOutput {
  //----------------------------------------------------------------------------
  /// Converts the [`ParseOutput`] to a boolean value
  ///
  /// - Returns the error if the error is Some
  /// - Returns true if the option value is None
  /// - Returns false if the option value is 0, f, false, n, no, or off
  /// - Returns true if the option value is 1, on, t, true, y, or yes
  ///
  /// # Errors
  ///
  /// - Returns an `InvalidValue` error if the option value is anything else
  //----------------------------------------------------------------------------
  pub fn to_bool_result(&self) -> Result<bool, ParseError> {
    if let Some(error) = self.error {
      return Err(error);
    }

    let value_ref_option: Option<&String> = self.value.as_ref();

    let Some(value_ref) = value_ref_option else {
      return Ok(true);
    };

    let lowercase_value: String = value_ref.to_lowercase();

    match lowercase_value.as_str() {
      "0" | "f" | "false" | "n" | "no" | "off" => Ok(false),
      "1" | "on" | "t" | "true" | "y" | "yes" => Ok(true),
      _ => Err(ParseError::InvalidValue),
    }
  }
}
