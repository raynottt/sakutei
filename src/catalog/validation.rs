use std::fmt;

use super::CatalogEntry;

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ValidationError {
    EmptyId,
    EmptyName,
    NameTooLong,
    DescriptionTooLong,
    InvalidWebsite,
}

impl fmt::Display for ValidationError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyId => formatter.write_str("program ID is required"),
            Self::EmptyName => formatter.write_str("program name is required"),
            Self::NameTooLong => formatter.write_str("program name must be at most 64 characters"),
            Self::DescriptionTooLong => {
                formatter.write_str("program description must be at most 180 characters")
            }
            Self::InvalidWebsite => {
                formatter.write_str("website must be a valid HTTPS address up to 512 characters")
            }
        }
    }
}

impl std::error::Error for ValidationError {}

pub fn validate_entry(entry: &CatalogEntry) -> Result<(), ValidationError> {
    if entry.id.trim().is_empty() || entry.id.contains('\0') {
        return Err(ValidationError::EmptyId);
    }
    if entry.name.trim().is_empty() {
        return Err(ValidationError::EmptyName);
    }
    if entry.name.chars().count() > 64 {
        return Err(ValidationError::NameTooLong);
    }
    if entry.description.chars().count() > 180 {
        return Err(ValidationError::DescriptionTooLong);
    }
    if entry.website.as_deref().is_some_and(|website| !is_valid_https_website(website)) {
        return Err(ValidationError::InvalidWebsite);
    }
    Ok(())
}

pub fn is_valid_https_website(value: &str) -> bool {
    if value.len() > 512 || value.chars().any(char::is_whitespace) {
        return false;
    }

    let Some(authority) = value.strip_prefix("https://") else {
        return false;
    };
    let host = authority.split(['/', '?', '#']).next().unwrap_or_default();

    !host.is_empty()
        && !host.starts_with('.')
        && !host.ends_with('.')
        && !host.contains('@')
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::{CategoryId, EntryOrigin};

    fn valid_entry() -> CatalogEntry {
        CatalogEntry {
            id: "user-example".to_owned(),
            name: "Example Tool".to_owned(),
            description: "Description".to_owned(),
            website: Some("https://example.com/path".to_owned()),
            category_id: Some(CategoryId::Widgets),
            origin: EntryOrigin::UserOwned,
        }
    }

    #[test]
    fn validates_name_description_and_identifier_boundaries() {
        let mut entry = valid_entry();
        assert!(validate_entry(&entry).is_ok());

        entry.id = "  ".to_owned();
        assert_eq!(validate_entry(&entry), Err(ValidationError::EmptyId));

        entry = valid_entry();
        entry.name = " ".to_owned();
        assert_eq!(validate_entry(&entry), Err(ValidationError::EmptyName));

        entry = valid_entry();
        entry.name = "n".repeat(65);
        assert_eq!(validate_entry(&entry), Err(ValidationError::NameTooLong));

        entry = valid_entry();
        entry.description = "d".repeat(181);
        assert_eq!(
            validate_entry(&entry),
            Err(ValidationError::DescriptionTooLong)
        );
    }

    #[test]
    fn optional_websites_must_be_https_and_within_the_limit() {
        let mut entry = valid_entry();
        entry.website = None;
        assert!(validate_entry(&entry).is_ok());

        let invalid_websites = [
            "http://example.com".to_owned(),
            "https://".to_owned(),
            "https://example.com/path with spaces".to_owned(),
            format!("https://example.com/{}", "x".repeat(512)),
        ];
        for website in invalid_websites {
            entry.website = Some(website);
            assert_eq!(
                validate_entry(&entry),
                Err(ValidationError::InvalidWebsite)
            );
        }
    }
}
