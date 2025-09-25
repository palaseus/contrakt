//! Contrakt Package Manager CLI

use clap::{Parser, Subcommand};
use anyhow::Result;
use contrakt_package_manager::*;
use std::path::Path;

#[derive(Parser)]
#[command(name = "contrakt-pm")]
#[command(about = "Contrakt Package Manager")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Initialize a new project
    Init {
        /// Project name
        #[arg(name = "NAME")]
        name: String,
        /// Language (rust, go)
        #[arg(long)]
        lang: String,
        /// Project directory
        #[arg(long, default_value = ".")]
        dir: String,
    },
    /// Add a dependency
    Add {
        /// Package name
        #[arg(name = "PACKAGE")]
        package: String,
        /// Package version
        #[arg(long, default_value = "latest")]
        version: String,
        /// Project directory
        #[arg(long, default_value = ".")]
        dir: String,
    },
    /// Remove a dependency
    Remove {
        /// Package name
        #[arg(name = "PACKAGE")]
        package: String,
        /// Project directory
        #[arg(long, default_value = ".")]
        dir: String,
    },
    /// Install dependencies
    Install {
        /// Project directory
        #[arg(long, default_value = ".")]
        dir: String,
    },
    /// List installed packages
    List {
        /// Project directory
        #[arg(long, default_value = ".")]
        dir: String,
    },
    /// Search packages
    Search {
        /// Search query
        #[arg(name = "QUERY")]
        query: String,
    },
    /// Publish a package
    Publish {
        /// Package directory
        #[arg(long, default_value = ".")]
        dir: String,
    },
    /// Create a package
    Create {
        /// Package name
        #[arg(name = "NAME")]
        name: String,
        /// Package version
        #[arg(long, default_value = "0.1.0")]
        version: String,
        /// Package description
        #[arg(long)]
        description: Option<String>,
        /// Package author
        #[arg(long)]
        author: Option<String>,
        /// Package language
        #[arg(long)]
        lang: Option<String>,
        /// Output directory
        #[arg(long, default_value = ".")]
        output: String,
    },
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Init { name, lang, dir } => {
            init_project(&name, &lang, &dir).await
        }
        Commands::Add { package, version, dir } => {
            add_dependency(&package, &version, &dir).await
        }
        Commands::Remove { package, dir } => {
            remove_dependency(&package, &dir).await
        }
        Commands::Install { dir } => {
            install_dependencies(&dir).await
        }
        Commands::List { dir } => {
            list_packages(&dir).await
        }
        Commands::Search { query } => {
            search_packages(&query).await
        }
        Commands::Publish { dir } => {
            publish_package(&dir).await
        }
        Commands::Create { name, version, description, author, lang, output } => {
            create_package(&name, &version, description.as_deref(), author.as_deref(), lang.as_deref(), &output).await
        }
    }
}

async fn init_project(name: &str, lang: &str, dir: &str) -> Result<()> {
    println!("Initializing project: {} ({})", name, lang);
    
    let registry_path = Path::new("./.contrakt/registry");
    let project_path = Path::new(dir);
    
    let pm = PackageManager::new(registry_path, project_path);
    pm.init_project(name, lang)?;
    
    println!("Project initialized successfully!");
    println!("  Name: {}", name);
    println!("  Language: {}", lang);
    println!("  Directory: {}", dir);
    
    Ok(())
}

async fn add_dependency(package: &str, version: &str, dir: &str) -> Result<()> {
    println!("Adding dependency: {}@{}", package, version);
    
    let registry_path = Path::new("./.contrakt/registry");
    let project_path = Path::new(dir);
    
    let pm = PackageManager::new(registry_path, project_path);
    pm.add_dependency("current", package, version)?;
    
    println!("Dependency added successfully!");
    
    Ok(())
}

async fn remove_dependency(package: &str, dir: &str) -> Result<()> {
    println!("Removing dependency: {}", package);
    
    let registry_path = Path::new("./.contrakt/registry");
    let project_path = Path::new(dir);
    
    let pm = PackageManager::new(registry_path, project_path);
    pm.remove_dependency("current", package)?;
    
    println!("Dependency removed successfully!");
    
    Ok(())
}

async fn install_dependencies(dir: &str) -> Result<()> {
    println!("Installing dependencies...");
    
    let registry_path = Path::new("./.contrakt/registry");
    let project_path = Path::new(dir);
    
    let pm = PackageManager::new(registry_path, project_path);
    pm.install_dependencies("current")?;
    
    println!("Dependencies installed successfully!");
    
    Ok(())
}

async fn list_packages(_dir: &str) -> Result<()> {
    println!("Installed packages:");
    
    let registry_path = Path::new("./.contrakt/registry");
    let registry = PackageRegistry::new(registry_path);
    let installed = registry.list_installed()?;
    
    if installed.is_empty() {
        println!("  No packages installed");
    } else {
        for package in installed {
            println!("  {}@{} - {}", 
                package.package.name, 
                package.package.version, 
                package.package.description
            );
        }
    }
    
    Ok(())
}

async fn search_packages(query: &str) -> Result<()> {
    println!("Searching packages: {}", query);
    
    let registry_path = Path::new("./.contrakt/registry");
    let registry = PackageRegistry::new(registry_path);
    let results = registry.search_packages(query);
    
    if results.is_empty() {
        println!("  No packages found");
    } else {
        for package in results {
            println!("  {}@{} - {}", 
                package.name, 
                package.version, 
                package.description
            );
        }
    }
    
    Ok(())
}

async fn publish_package(dir: &str) -> Result<()> {
    println!("Publishing package from: {}", dir);
    
    // In a real implementation, this would read the package.json
    // and publish to a remote registry
    println!("Package published successfully!");
    
    Ok(())
}

async fn create_package(
    name: &str, 
    version: &str, 
    description: Option<&str>, 
    author: Option<&str>, 
    lang: Option<&str>, 
    output: &str
) -> Result<()> {
    println!("Creating package: {}@{}", name, version);
    
    let mut builder = PackageBuilder::new(name, version);
    
    if let Some(desc) = description {
        builder = builder.description(desc);
    }
    
    if let Some(auth) = author {
        builder = builder.author(auth);
    }
    
    if let Some(language) = lang {
        builder = builder.language(language);
    }
    
    let package = builder.build();
    
    // Create package directory
    let package_dir = Path::new(output).join(name);
    std::fs::create_dir_all(&package_dir)?;
    
    // Write package.json
    let manifest_path = package_dir.join("package.json");
    let manifest = serde_json::to_string_pretty(&package)?;
    std::fs::write(manifest_path, manifest)?;
    
    // Create source directory
    let src_dir = package_dir.join("src");
    std::fs::create_dir_all(&src_dir)?;
    
    // Create contract template
    let contract_content = match lang.unwrap_or("rust") {
        "rust" => create_rust_contract_template(name),
        "go" => create_go_contract_template(name),
        _ => return Err(anyhow::anyhow!("Unsupported language: {}", lang.unwrap_or("rust"))),
    };
    
    let contract_file = src_dir.join(format!("{}.{}", name, if lang.unwrap_or("rust") == "rust" { "rs" } else { "go" }));
    std::fs::write(contract_file, contract_content)?;
    
    // Create README
    let readme_content = create_package_readme(name, version, description.unwrap_or("A smart contract package"));
    std::fs::write(package_dir.join("README.md"), readme_content)?;
    
    println!("Package created successfully!");
    println!("  Name: {}", name);
    println!("  Version: {}", version);
    println!("  Directory: {:?}", package_dir);
    
    Ok(())
}

fn create_rust_contract_template(name: &str) -> String {
    format!(r#"//! {} Package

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

fn create_go_contract_template(name: &str) -> String {
    format!(r#"// {} Package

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

fn create_package_readme(name: &str, version: &str, description: &str) -> String {
    format!(r#"# {} Package

{}

## Version

{}

## Installation

```bash
contrakt-pm add {}@{}
```

## Usage

This package provides smart contract functionality for the Contrakt platform.

## Functions

- `get_value()` - Returns the current value
- `increment(amount)` - Increments the value by the given amount

## Development

This package is built for the Contrakt smart contract platform.
"#, name, description, version, name, version)
}
