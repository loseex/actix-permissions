use std::fmt;

/// A provider failure whose details are deliberately not exposed in HTTP responses.
#[derive(Clone, Copy, Eq, PartialEq)]
pub struct ProviderError;

impl ProviderError {
    /// Creates an opaque provider failure.
    pub const fn new() -> Self {
        Self
    }
}

impl fmt::Debug for ProviderError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("ProviderError")
    }
}

impl fmt::Display for ProviderError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("permission provider failed")
    }
}

impl std::error::Error for ProviderError {}

impl Default for ProviderError {
    fn default() -> Self {
        Self::new()
    }
}
