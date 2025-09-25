//! Contrakt Package Manager - Contract dependency management

use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::fs;

/// Package metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Package {
    pub name: String,
    pub version: String,
    pub description: String,
    pub author: String,
    pub license: String,
    pub repository: Option<String>,
    pub dependencies: HashMap<String, String>,
    pub functions: Vec<String>,
    pub language: String,
    pub size: u64,
    pub checksum: String,
}

/// Package registry
#[derive(Clone)]
pub struct PackageRegistry {
    packages: HashMap<String, Package>,
    local_path: PathBuf,
}

impl PackageRegistry {
    /// Create a new package registry
    pub fn new(local_path: &Path) -> Self {
        Self {
            packages: HashMap::new(),
            local_path: local_path.to_path_buf(),
        }
    }
    
    /// Add a package to the registry
    pub fn add_package(&mut self, package: Package) {
        self.packages.insert(package.name.clone(), package);
    }
    
    /// Get a package by name
    pub fn get_package(&self, name: &str) -> Option<&Package> {
        self.packages.get(name)
    }
    
    /// List all packages
    pub fn list_packages(&self) -> Vec<&Package> {
        self.packages.values().collect()
    }
    
    /// Search packages by name or description
    pub fn search_packages(&self, query: &str) -> Vec<&Package> {
        self.packages.values()
            .filter(|p| p.name.contains(query) || p.description.contains(query))
            .collect()
    }
    
    /// Install a package locally
    pub fn install_package(&self, name: &str, _version: &str) -> Result<PathBuf> {
        let package = self.get_package(name)
            .ok_or_else(|| anyhow::anyhow!("Package not found: {}", name))?;
        
        let install_path = self.local_path.join("packages").join(&package.name).join(&package.version);
        fs::create_dir_all(&install_path)?;
        
        // In a real implementation, this would download and extract the package
        // For now, we'll just create the directory structure
        let manifest_path = install_path.join("package.json");
        let manifest = serde_json::to_string_pretty(package)?;
        fs::write(manifest_path, manifest)?;
        
        Ok(install_path)
    }
    
    /// Uninstall a package
    pub fn uninstall_package(&self, name: &str, version: &str) -> Result<()> {
        let package_path = self.local_path.join("packages").join(name).join(version);
        if package_path.exists() {
            fs::remove_dir_all(package_path)?;
        }
        Ok(())
    }
    
    /// List installed packages
    pub fn list_installed(&self) -> Result<Vec<InstalledPackage>> {
        let packages_dir = self.local_path.join("packages");
        if !packages_dir.exists() {
            return Ok(Vec::new());
        }
        
        let mut installed = Vec::new();
        for entry in fs::read_dir(packages_dir)? {
            let entry = entry?;
            if entry.path().is_dir() {
                let _name = entry.file_name().to_string_lossy().to_string();
                for version_entry in fs::read_dir(entry.path())? {
                    let version_entry = version_entry?;
                    if version_entry.path().is_dir() {
                        let _version = version_entry.file_name().to_string_lossy().to_string();
                        let manifest_path = version_entry.path().join("package.json");
                        if manifest_path.exists() {
                            let manifest_content = fs::read_to_string(manifest_path)?;
                            let package: Package = serde_json::from_str(&manifest_content)?;
                            installed.push(InstalledPackage {
                                package,
                                install_path: version_entry.path(),
                            });
                        }
                    }
                }
            }
        }
        
        Ok(installed)
    }
}

/// Installed package information
#[derive(Debug, Clone)]
pub struct InstalledPackage {
    pub package: Package,
    pub install_path: PathBuf,
}

/// Package manager for managing contract dependencies
pub struct PackageManager {
    registry: PackageRegistry,
    project_path: PathBuf,
}

impl PackageManager {
    /// Create a new package manager
    pub fn new(registry_path: &Path, project_path: &Path) -> Self {
        Self {
            registry: PackageRegistry::new(registry_path),
            project_path: project_path.to_path_buf(),
        }
    }
    
    /// Initialize a new project
    pub fn init_project(&self, name: &str, language: &str) -> Result<()> {
        let project_dir = self.project_path.join(name);
        fs::create_dir_all(&project_dir)?;
        
        // Create package.json
        let package_json = serde_json::json!({
            "name": name,
            "version": "0.1.0",
            "description": "A smart contract project",
            "author": "Developer",
            "license": "MIT",
            "language": language,
            "dependencies": {}
        });
        
        let manifest_path = project_dir.join("package.json");
        fs::write(manifest_path, serde_json::to_string_pretty(&package_json)?)?;
        
        // Create source directory
        let src_dir = project_dir.join("src");
        fs::create_dir_all(&src_dir)?;
        
        // Create contract template
        let contract_content = match language {
            "rust" => self.create_rust_template(name),
            "go" => self.create_go_template(name),
            _ => return Err(anyhow::anyhow!("Unsupported language: {}", language)),
        };
        
        let contract_file = src_dir.join(format!("{}.{}", name, if language == "rust" { "rs" } else { "go" }));
        fs::write(contract_file, contract_content)?;
        
        // Create tests directory
        let tests_dir = project_dir.join("tests");
        fs::create_dir_all(&tests_dir)?;
        
        // Create README
        let readme_content = self.create_readme_template(name, language);
        fs::write(project_dir.join("README.md"), readme_content)?;
        
        Ok(())
    }
    
    /// Add a dependency to the project
    pub fn add_dependency(&self, project_name: &str, package_name: &str, version: &str) -> Result<()> {
        let project_dir = self.project_path.join(project_name);
        let manifest_path = project_dir.join("package.json");
        
        if !manifest_path.exists() {
            return Err(anyhow::anyhow!("Project not found: {}", project_name));
        }
        
        let manifest_content = fs::read_to_string(&manifest_path)?;
        let mut manifest: serde_json::Value = serde_json::from_str(&manifest_content)?;
        
        // Add dependency
        manifest["dependencies"][package_name] = serde_json::Value::String(version.to_string());
        
        // Write updated manifest
        fs::write(manifest_path, serde_json::to_string_pretty(&manifest)?)?;
        
        // Install the package
        self.registry.install_package(package_name, version)?;
        
        Ok(())
    }
    
    /// Remove a dependency from the project
    pub fn remove_dependency(&self, project_name: &str, package_name: &str) -> Result<()> {
        let project_dir = self.project_path.join(project_name);
        let manifest_path = project_dir.join("package.json");
        
        if !manifest_path.exists() {
            return Err(anyhow::anyhow!("Project not found: {}", project_name));
        }
        
        let manifest_content = fs::read_to_string(&manifest_path)?;
        let mut manifest: serde_json::Value = serde_json::from_str(&manifest_content)?;
        
        // Remove dependency
        manifest["dependencies"].as_object_mut().unwrap().remove(package_name);
        
        // Write updated manifest
        fs::write(manifest_path, serde_json::to_string_pretty(&manifest)?)?;
        
        Ok(())
    }
    
    /// Install all project dependencies
    pub fn install_dependencies(&self, project_name: &str) -> Result<()> {
        let project_dir = self.project_path.join(project_name);
        let manifest_path = project_dir.join("package.json");
        
        if !manifest_path.exists() {
            return Err(anyhow::anyhow!("Project not found: {}", project_name));
        }
        
        let manifest_content = fs::read_to_string(&manifest_path)?;
        let manifest: serde_json::Value = serde_json::from_str(&manifest_content)?;
        
        if let Some(dependencies) = manifest["dependencies"].as_object() {
            for (name, version) in dependencies {
                if let Some(version_str) = version.as_str() {
                    self.registry.install_package(name, version_str)?;
                }
            }
        }
        
        Ok(())
    }
    
    /// Publish a package to the registry
    pub fn publish_package(&self, package: Package) -> Result<()> {
        // In a real implementation, this would upload to a remote registry
        // For now, we'll just add it to the local registry
        let mut registry = self.registry.clone();
        registry.add_package(package);
        Ok(())
    }
    
    /// Create Rust contract template
    fn create_rust_template(&self, name: &str) -> String {
        format!(r#"//! {} Contract

use contrakt_sdk::*;

#[no_mangle]
pub extern "C" fn get_value() -> i32 {{
    42
}}

#[no_mangle]
pub extern "C" fn increment(amount: i32) -> i32 {{
    get_value() + amount
}}
"#, name)
    }
    
    /// Create Go contract template
    fn create_go_template(&self, name: &str) -> String {
        format!(r#"// {} Contract

package main

import "C"

//export get_value
func get_value() C.int {{
    return 42
}}

//export increment
func increment(amount C.int) C.int {{
    return get_value() + amount
}}

func main() {{}}
"#, name)
    }
    
    /// Create README template
    fn create_readme_template(&self, name: &str, language: &str) -> String {
        format!(r#"# {} Contract

A smart contract project written in {}.

## Development

This project uses the Contrakt package manager for dependency management.

## Functions

- `get_value()` - Returns the current value
- `increment(amount)` - Increments the value by the given amount

## Testing

Run tests with:

```bash
contrakt-test test --lang {} --file src/{}.{}
```

## Building

Build the contract with:

```bash
contrakt compile --lang {} --file src/{}.{}
```
"#, name, language, language, name, if language == "rust" { "rs" } else { "go" }, language, name, if language == "rust" { "rs" } else { "go" })
    }
}

/// Package builder for creating packages
pub struct PackageBuilder {
    package: Package,
}

impl PackageBuilder {
    /// Create a new package builder
    pub fn new(name: &str, version: &str) -> Self {
        Self {
            package: Package {
                name: name.to_string(),
                version: version.to_string(),
                description: String::new(),
                author: String::new(),
                license: "MIT".to_string(),
                repository: None,
                dependencies: HashMap::new(),
                functions: Vec::new(),
                language: String::new(),
                size: 0,
                checksum: String::new(),
            },
        }
    }
    
    /// Set the package description
    pub fn description(mut self, description: &str) -> Self {
        self.package.description = description.to_string();
        self
    }
    
    /// Set the package author
    pub fn author(mut self, author: &str) -> Self {
        self.package.author = author.to_string();
        self
    }
    
    /// Set the package license
    pub fn license(mut self, license: &str) -> Self {
        self.package.license = license.to_string();
        self
    }
    
    /// Set the package repository
    pub fn repository(mut self, repository: &str) -> Self {
        self.package.repository = Some(repository.to_string());
        self
    }
    
    /// Add a dependency
    pub fn dependency(mut self, name: &str, version: &str) -> Self {
        self.package.dependencies.insert(name.to_string(), version.to_string());
        self
    }
    
    /// Set the package language
    pub fn language(mut self, language: &str) -> Self {
        self.package.language = language.to_string();
        self
    }
    
    /// Add a function
    pub fn function(mut self, function: &str) -> Self {
        self.package.functions.push(function.to_string());
        self
    }
    
    /// Build the package
    pub fn build(self) -> Package {
        self.package
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_package_registry() {
        let temp_dir = std::env::temp_dir().join("test_registry");
        let registry = PackageRegistry::new(&temp_dir);
        
        let package = Package {
            name: "test-package".to_string(),
            version: "1.0.0".to_string(),
            description: "A test package".to_string(),
            author: "Test Author".to_string(),
            license: "MIT".to_string(),
            repository: None,
            dependencies: HashMap::new(),
            functions: vec!["get_value".to_string()],
            language: "rust".to_string(),
            size: 1024,
            checksum: "abc123".to_string(),
        };
        
        let mut registry = registry;
        registry.add_package(package.clone());
        
        assert!(registry.get_package("test-package").is_some());
        assert_eq!(registry.list_packages().len(), 1);
    }
    
    #[test]
    fn test_package_builder() {
        let package = PackageBuilder::new("test", "1.0.0")
            .description("A test package")
            .author("Test Author")
            .language("rust")
            .function("get_value")
            .build();
        
        assert_eq!(package.name, "test");
        assert_eq!(package.version, "1.0.0");
        assert_eq!(package.description, "A test package");
        assert_eq!(package.author, "Test Author");
        assert_eq!(package.language, "rust");
        assert_eq!(package.functions.len(), 1);
    }
}
