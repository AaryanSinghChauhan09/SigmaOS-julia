#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use thiserror::Error;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum JuliaError {
    #[error("missing [name] field in Project.toml")]
    MissingName,
    #[error("missing [uuid] field in Project.toml")]
    MissingUuid,
    #[error("package name cannot be empty")]
    EmptyPackageName,
    #[error("TOML parse error: {0}")]
    TomlError(String),
}

/// A Julia project dependency entry.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct JuliaDependency {
    pub name: String,
    pub uuid: String,
    pub version_constraint: Option<String>,
}

/// Parsed Julia Project.toml.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct JuliaProject {
    pub name: String,
    pub uuid: String,
    pub version: String,
    pub dependencies: BTreeMap<String, String>, // name -> uuid
}

impl JuliaProject {
    pub fn from_toml_str(input: &str) -> Result<Self, JuliaError> {
        // Manual parse: look for key = "value" lines
        let mut name = None;
        let mut uuid = None;
        let mut version = "0.1.0".to_string();
        let mut dependencies: BTreeMap<String, String> = BTreeMap::new();
        let mut in_deps = false;

        for line in input.lines() {
            let line = line.trim();
            if line == "[deps]" || line == "[dependencies]" {
                in_deps = true;
                continue;
            }
            if line.starts_with('[') && line != "[deps]" && line != "[dependencies]" {
                in_deps = false;
                continue;
            }
            if let Some((key, val)) = parse_toml_kv(line) {
                if in_deps {
                    dependencies.insert(key.to_string(), val.to_string());
                } else {
                    match key {
                        "name" => name = Some(val.to_string()),
                        "uuid" => uuid = Some(val.to_string()),
                        "version" => version = val.to_string(),
                        _ => {}
                    }
                }
            }
        }

        let name = name.ok_or(JuliaError::MissingName)?;
        let uuid = uuid.ok_or(JuliaError::MissingUuid)?;
        if name.trim().is_empty() {
            return Err(JuliaError::EmptyPackageName);
        }

        Ok(Self {
            name,
            uuid,
            version,
            dependencies,
        })
    }

    pub fn dependency_names(&self) -> Vec<&str> {
        self.dependencies.keys().map(String::as_str).collect()
    }
}

fn parse_toml_kv(line: &str) -> Option<(&str, &str)> {
    let pos = line.find('=')?;
    let key = line[..pos].trim();
    let val = line[pos + 1..].trim().trim_matches('"');
    Some((key, val))
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE_TOML: &str = r#"
name = "DataUtils"
uuid = "12345678-1234-1234-1234-123456789abc"
version = "0.3.1"

[deps]
DataFrames = "a93c6f00-e57d-5684-b466-afe8fa294f38"
CSV = "336ed68f-0bac-5ca0-87d4-7b16caf5d00b"
"#;

    #[test]
    fn test_parse_project_toml_aaa() {
        // Arrange / Act
        let project = JuliaProject::from_toml_str(SAMPLE_TOML).unwrap();

        // Assert
        assert_eq!(project.name, "DataUtils");
        assert_eq!(project.version, "0.3.1");
        assert_eq!(project.dependencies.len(), 2);
    }

    #[test]
    fn test_missing_name_error_aaa() {
        // Arrange
        let toml = r#"uuid = "12345678-1234-1234-1234-123456789abc""#;

        // Act
        let result = JuliaProject::from_toml_str(toml);

        // Assert
        assert_eq!(result, Err(JuliaError::MissingName));
    }

    #[test]
    fn test_dependency_names_aaa() {
        // Arrange
        let project = JuliaProject::from_toml_str(SAMPLE_TOML).unwrap();

        // Act
        let mut names = project.dependency_names();
        names.sort();

        // Assert
        assert_eq!(names, vec!["CSV", "DataFrames"]);
    }

    #[test]
    fn test_missing_uuid_error() {
        // Arrange
        let toml = r#"name = "TestPackage""#;

        // Act
        let result = JuliaProject::from_toml_str(toml);

        // Assert
        assert_eq!(result, Err(JuliaError::MissingUuid));
    }

    #[test]
    fn test_empty_package_name_error() {
        // Arrange
        let toml = r#"
name = "  "
uuid = "12345678-1234-1234-1234-123456789abc"
"#;

        // Act
        let result = JuliaProject::from_toml_str(toml);

        // Assert
        assert_eq!(result, Err(JuliaError::EmptyPackageName));
    }

    #[test]
    fn test_default_version() {
        // Arrange
        let toml = r#"
name = "Test"
uuid = "12345678-1234-1234-1234-123456789abc"
"#;

        // Act
        let project = JuliaProject::from_toml_str(toml).unwrap();

        // Assert
        assert_eq!(project.version, "0.1.0");
    }

    #[test]
    fn test_dependencies_section() {
        // Arrange
        let toml = r#"
name = "Test"
uuid = "12345678-1234-1234-1234-123456789abc"

[deps]
Package1 = "uuid1"
Package2 = "uuid2"
Package3 = "uuid3"
"#;

        // Act
        let project = JuliaProject::from_toml_str(toml).unwrap();

        // Assert
        assert_eq!(project.dependencies.len(), 3);
        assert!(project.dependencies.contains_key("Package1"));
        assert!(project.dependencies.contains_key("Package2"));
        assert!(project.dependencies.contains_key("Package3"));
    }

    #[test]
    fn test_dependencies_section_alias() {
        // Arrange
        let toml = r#"
name = "Test"
uuid = "12345678-1234-1234-1234-123456789abc"

[dependencies]
Package1 = "uuid1"
"#;

        // Act
        let project = JuliaProject::from_toml_str(toml).unwrap();

        // Assert
        assert_eq!(project.dependencies.len(), 1);
        assert!(project.dependencies.contains_key("Package1"));
    }

    #[test]
    fn test_no_dependencies() {
        // Arrange
        let toml = r#"
name = "Test"
uuid = "12345678-1234-1234-1234-123456789abc"
"#;

        // Act
        let project = JuliaProject::from_toml_str(toml).unwrap();

        // Assert
        assert!(project.dependencies.is_empty());
    }

    #[test]
    fn test_parse_toml_kv() {
        // Arrange / Act / Assert
        assert_eq!(parse_toml_kv("key = \"value\""), Some(("key", "value")));
        assert_eq!(parse_toml_kv("key=value"), Some(("key", "value")));
        assert_eq!(parse_toml_kv("no equals sign"), None);
    }

    #[test]
    fn test_dependency_names_empty() {
        // Arrange
        let toml = r#"
name = "Test"
uuid = "12345678-1234-1234-1234-123456789abc"
"#;
        let project = JuliaProject::from_toml_str(toml).unwrap();

        // Act
        let names = project.dependency_names();

        // Assert
        assert!(names.is_empty());
    }
}
