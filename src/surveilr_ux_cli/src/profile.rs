use anyhow::{Context, Result};
use resource_serde::cmd::{ProfileArgs, ProfileCommands};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ProfileConfig {
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub state_db_fs_path: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub root_fs_path: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quiet: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub output: Option<String>,
}

#[derive(Debug, Default)]
pub struct Profile {}

impl Profile {
    pub fn execute(&self, _cli: &crate::Cli, args: &ProfileArgs) -> Result<()> {
        match &args.command {
            ProfileCommands::Save {
                name,
                state_db_fs_path,
                root_fs_path,
                quiet,
                output,
                force,
            } => self.save_profile(name, state_db_fs_path, root_fs_path, quiet, output, force),
            ProfileCommands::List => self.list_profiles(),
            ProfileCommands::Show { name } => self.show_profile(name),
            ProfileCommands::Delete { name } => self.delete_profile(name),
        }
    }

    fn validate_profile_name(name: &str) -> Result<()> {
        let trimmed = name.trim();

        if trimmed.is_empty() {
            anyhow::bail!("Profile name cannot be empty");
        }

        if trimmed.contains('/') || trimmed.contains('\\') {
            anyhow::bail!("Profile name cannot contain path separators (/ or \\)");
        }

        if trimmed.starts_with('.') {
            anyhow::bail!("Profile name cannot start with a dot (.)");
        }

        Ok(())
    }

    fn get_profile_dir() -> Result<PathBuf> {
        let home = dirs::home_dir().context("Could not determine home directory")?;
        let profile_dir = home.join(".surveilr").join("profiles");

        if !profile_dir.exists() {
            fs::create_dir_all(&profile_dir)
                .context("Failed to create profile directory")?;
        }

        Ok(profile_dir)
    }

    fn get_profile_path(name: &str) -> Result<PathBuf> {
        let profile_dir = Self::get_profile_dir()?;
        Ok(profile_dir.join(format!("{}.json", name)))
    }

    fn save_profile(
        &self,
        name: &str,
        state_db_fs_path: &Option<String>,
        root_fs_path: &Option<String>,
        quiet: &bool,
        output: &Option<String>,
        force: &bool,
    ) -> Result<()> {
        // Validate profile name
        Self::validate_profile_name(name)?;

        let profile_path = Self::get_profile_path(name)?;
        let profile_exists = profile_path.exists();

        // Check if profile already exists and force flag is not set
        if profile_exists && !force {
            anyhow::bail!(
                "Profile '{}' already exists. Use --force to overwrite.\nLocation: {}",
                name,
                profile_path.display()
            );
        }

        let config = ProfileConfig {
            name: name.to_string(),
            state_db_fs_path: state_db_fs_path.clone(),
            root_fs_path: root_fs_path.clone(),
            quiet: if *quiet { Some(true) } else { None },
            output: output.clone(),
        };

        let json = serde_json::to_string_pretty(&config)
            .context("Failed to serialize profile")?;

        fs::write(&profile_path, json)
            .context("Failed to write profile file")?;

        // Only print success message if not in quiet mode
        if !quiet {
            if profile_exists {
                println!("✓ Profile '{}' overwritten at {}", name, profile_path.display());
            } else {
                println!("✓ Profile '{}' saved to {}", name, profile_path.display());
            }
        }
        Ok(())
    }

    fn list_profiles(&self) -> Result<()> {
        let profile_dir = Self::get_profile_dir()?;

        let entries = fs::read_dir(&profile_dir)
            .context("Failed to read profile directory")?;

        let mut profiles = Vec::new();
        for entry in entries {
            let entry = entry?;
            let path = entry.path();

            if path.extension().and_then(|s| s.to_str()) == Some("json") {
                if let Some(stem) = path.file_stem().and_then(|s| s.to_str()) {
                    profiles.push(stem.to_string());
                }
            }
        }

        if profiles.is_empty() {
            println!("No profiles found. Create one with: surveilr profile save <name>");
        } else {
            println!("Available profiles:");
            for profile in profiles {
                println!("  • {}", profile);
            }
            println!("\nUse 'surveilr profile show <name>' to see profile details");
        }

        Ok(())
    }

    fn show_profile(&self, name: &str) -> Result<()> {
        // Validate profile name
        Self::validate_profile_name(name)?;

        let profile_path = Self::get_profile_path(name)?;

        if !profile_path.exists() {
            anyhow::bail!("Profile '{}' not found", name);
        }

        let contents = fs::read_to_string(&profile_path)
            .context("Failed to read profile file")?;

        let config: ProfileConfig = serde_json::from_str(&contents)
            .context("Failed to parse profile file")?;

        println!("Profile: {}", config.name);
        println!("Location: {}", profile_path.display());
        println!();
        println!("Configuration:");

        if let Some(db) = &config.state_db_fs_path {
            println!("  --state-db-fs-path: {}", db);
        }
        if let Some(root) = &config.root_fs_path {
            println!("  --root-fs-path: {}", root);
        }
        if let Some(quiet) = config.quiet {
            if quiet {
                println!("  --quiet");
            }
        }
        if let Some(output) = &config.output {
            println!("  --output: {}", output);
        }

        println!();
        println!("Use with: surveilr <command> --profile {}", name);

        Ok(())
    }

    fn delete_profile(&self, name: &str) -> Result<()> {
        // Validate profile name
        Self::validate_profile_name(name)?;

        let profile_path = Self::get_profile_path(name)?;

        if !profile_path.exists() {
            anyhow::bail!("Profile '{}' not found", name);
        }

        fs::remove_file(&profile_path)
            .context("Failed to delete profile file")?;

        println!("✓ Profile '{}' deleted", name);
        Ok(())
    }

    pub fn load_profile(name: &str) -> Result<ProfileConfig> {
        // Validate profile name
        Self::validate_profile_name(name)?;

        let profile_path = Self::get_profile_path(name)?;

        if !profile_path.exists() {
            anyhow::bail!("Profile '{}' not found. Use 'surveilr profile list' to see available profiles.", name);
        }

        let contents = fs::read_to_string(&profile_path)
            .context("Failed to read profile file")?;

        serde_json::from_str(&contents)
            .context("Failed to parse profile file")
    }

    /// Apply profile settings to command args (profile values are defaults, CLI args override)
    pub fn apply_to_cli(profile_name: &str, cli: &mut crate::Cli) -> Result<()> {
        let profile = Self::load_profile(profile_name)?;

        // Apply global settings from profile
        if let Some(quiet) = profile.quiet {
            // Only apply if CLI didn't explicitly set it
            if !cli.quiet {
                cli.quiet = quiet;
            }
        }

        Ok(())
    }

    /// Parse output format string from profile to OutputFormat enum
    pub fn parse_output_format(output_str: &str) -> Result<resource_serde::cmd::OutputFormat> {
        use resource_serde::cmd::OutputFormat;
        match output_str.to_lowercase().as_str() {
            "json" => Ok(OutputFormat::Json),
            "csv" => Ok(OutputFormat::Csv),
            "table" => Ok(OutputFormat::Table),
            "markdown" => Ok(OutputFormat::Markdown),
            _ => anyhow::bail!(
                "Invalid output format in profile: '{}'. Valid values: json, csv, table, markdown",
                output_str
            ),
        }
    }
}
