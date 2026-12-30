use std::fmt;

/// A validated permission name.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Permission(String);

impl Permission {
    /// Creates a permission from a non-empty name.
    ///
    /// Permission naming conventions are application-specific, so this type only rejects
    /// values that are empty or consist entirely of whitespace.
    pub fn new(value: impl Into<String>) -> Result<Self, InvalidPermission> {
        let value = value.into();
        if value.trim().is_empty() {
            return Err(InvalidPermission);
        }

        Ok(Self(value))
    }

    /// Returns the permission name.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl AsRef<str> for Permission {
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl fmt::Display for Permission {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.as_str())
    }
}

/// An error returned when a permission name is empty or whitespace-only.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct InvalidPermission;

impl fmt::Display for InvalidPermission {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("permission name must not be empty")
    }
}

impl std::error::Error for InvalidPermission {}

/// How a provider should combine multiple required permissions.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum PermissionMode {
    /// Every required permission must be granted. This is the default mode.
    #[default]
    All,
    /// At least one required permission must be granted.
    Any,
}

#[cfg(test)]
mod tests {
    use super::{InvalidPermission, Permission, PermissionMode};

    #[test]
    fn permission_accepts_non_empty_application_specific_names() {
        let permission = Permission::new("tenant.read:restricted").unwrap();

        assert_eq!(permission.as_str(), "tenant.read:restricted");
        assert_eq!(permission.to_string(), "tenant.read:restricted");
    }

    #[test]
    fn permission_rejects_empty_and_whitespace_only_names() {
        assert_eq!(Permission::new(""), Err(InvalidPermission));
        assert_eq!(Permission::new(" \t\n"), Err(InvalidPermission));
    }

    #[test]
    fn all_permissions_is_the_default_mode() {
        assert_eq!(PermissionMode::default(), PermissionMode::All);
    }
}
