// SPDX-License-Identifier: GPL-3.0-or-later

//! Error values returned by graphics decoding and image validation.

use alloc::string::String;
use core::fmt;

/// Error returned when graphics input or image data is invalid or exceeds a limit.
///
/// The error carries a human-readable message. The allocation is bounded by the
/// caller's own input and limit checks; the type is small and cheap to clone.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GraphicsError {
    message: String,
}

impl GraphicsError {
    /// Creates an error with the given message.
    ///
    /// The argument accepts anything convertible into a [`String`], including
    /// string literals and owned strings.
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }

    /// Returns the human-readable error message.
    pub fn message(&self) -> &str {
        &self.message
    }
}

impl fmt::Display for GraphicsError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.message)
    }
}

impl core::error::Error for GraphicsError {}

impl From<&str> for GraphicsError {
    fn from(message: &str) -> Self {
        Self::new(message)
    }
}

impl From<String> for GraphicsError {
    fn from(message: String) -> Self {
        Self::new(message)
    }
}

#[cfg(test)]
mod tests {
    use super::GraphicsError;
    use alloc::string::ToString;

    #[test]
    fn exposes_message_and_display() {
        let error = GraphicsError::new("bad input");
        assert_eq!(error.message(), "bad input");
        assert_eq!(error.to_string(), "bad input");
    }

    #[test]
    fn accepts_owned_strings_and_conversions() {
        let owned = GraphicsError::new(alloc::string::String::from("owned"));
        assert_eq!(owned.message(), "owned");
        assert_eq!(GraphicsError::from("from str").message(), "from str");
        assert_eq!(
            GraphicsError::from(alloc::string::String::from("from string")).message(),
            "from string"
        );
    }
}
