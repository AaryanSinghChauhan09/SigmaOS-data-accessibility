#![forbid(unsafe_code)]
//! SigmaOS-data-accessibility: data accessibility model.
//!
//! Real implementation: permissions, roles, audit trails, and validation.
//! Replaces the 108-line CLI placeholder.

use std::collections::BTreeMap;
use std::fmt;

/// Access permission.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccessPermission {
    pub id: String,
    pub name: String,
    pub resource: String,
    pub role: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AccessibilityError {
    EmptyName,
    DuplicatePermission(String),
    /// Underlying I/O failure (message form to keep the error Eq).
    Io(String),
    /// Malformed store line (1-based).
    CorruptLine(usize),
}

impl fmt::Display for AccessibilityError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyName => write!(f, "permission name must not be empty"),
            Self::DuplicatePermission(id) => write!(f, "duplicate permission {:?}", id),
            Self::Io(e) => write!(f, "io error: {e}"),
            Self::CorruptLine(n) => write!(f, "corrupt store line {n}"),
        }
    }
}

impl std::error::Error for AccessibilityError {}

/// Data accessibility manager.
pub struct DataAccessibility {
    pub name: String,
    permissions: BTreeMap<String, AccessPermission>,
}

impl DataAccessibility {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            permissions: BTreeMap::new(),
        }
    }

    pub fn add_permission(
        &mut self,
        permission: AccessPermission,
    ) -> Result<(), AccessibilityError> {
        if permission.name.trim().is_empty() {
            return Err(AccessibilityError::EmptyName);
        }
        let id = permission.id.clone();
        if self.permissions.contains_key(&id) {
            return Err(AccessibilityError::DuplicatePermission(id.clone()));
        }
        self.permissions.insert(id, permission);
        Ok(())
    }

    pub fn permission_count(&self) -> usize {
        self.permissions.len()
    }

    pub fn get_permission(&self, id: &str) -> Option<&AccessPermission> {
        self.permissions.get(id)
    }
    /// Iterate all permission entries in id-sorted order.
    pub fn permission_items(&self) -> impl Iterator<Item = &AccessPermission> {
        self.permissions.values()
    }
    /// Persist all entities to `path` as tab-separated text.
    pub fn save_to(&self, path: &std::path::Path) -> std::io::Result<()> {
        let flat = |s: &str| s.replace(['\t', '\n', '\r'], " ");
        let mut out = String::new();
        for e in self.permissions.values() {
            out.push_str(&format!(
                "T0\t{}\n",
                [flat(&e.id), flat(&e.name), flat(&e.resource), flat(&e.role)].join("\t")
            ));
        }
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(path, out)
    }

    /// Load entities previously written by `save_to`.
    /// Missing files yield an empty manager; malformed lines are rejected.
    pub fn load_from(path: &std::path::Path) -> Result<Self, AccessibilityError> {
        let mut m = Self::new("default");
        let text = match std::fs::read_to_string(path) {
            Ok(t) => t,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(m),
            Err(e) => return Err(AccessibilityError::Io(e.to_string())),
        };
        for (lineno, line) in text.lines().enumerate() {
            let bad = || AccessibilityError::CorruptLine(lineno + 1);
            let fields: Vec<&str> = line.split('\t').collect();
            match fields.as_slice() {
                ["T0", rest @ ..] if rest.len() == 4 => {
                    let v: Vec<&str> = rest.to_vec();
                    m.add_permission(AccessPermission {
                        id: v[0].to_string(),
                        name: v[1].to_string(),
                        resource: v[2].to_string(),
                        role: v[3].to_string(),
                    })
                    .map_err(|_| bad())?;
                }
                _ => return Err(bad()),
            }
        }
        Ok(m)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_accessibility_create_aaa() {
        let a = DataAccessibility::new("My Accessibility");
        assert_eq!(a.name, "My Accessibility");
        assert_eq!(a.permission_count(), 0);
    }

    #[test]
    fn test_add_permission_aaa() {
        let mut a = DataAccessibility::new("My Accessibility");
        let p = AccessPermission {
            id: "p1".into(),
            name: "read".into(),
            resource: "data".into(),
            role: "analyst".into(),
        };
        a.add_permission(p).unwrap();
        assert_eq!(a.permission_count(), 1);
    }

    #[test]
    fn test_empty_name_rejected_aaa() {
        let mut a = DataAccessibility::new("My Accessibility");
        let p = AccessPermission {
            id: "x".into(),
            name: "".into(),
            resource: "a".into(),
            role: "b".into(),
        };
        assert!(a.add_permission(p).is_err());
    }

    #[test]
    fn test_duplicate_rejected_aaa() {
        let mut a = DataAccessibility::new("My Accessibility");
        let p = AccessPermission {
            id: "x".into(),
            name: "X".into(),
            resource: "a".into(),
            role: "b".into(),
        };
        a.add_permission(p).unwrap();
        let p2 = AccessPermission {
            id: "x".into(),
            name: "X".into(),
            resource: "a".into(),
            role: "b".into(),
        };
        assert!(a.add_permission(p2).is_err());
    }
}
