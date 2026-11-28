//! ChamTerm's configuration: where `config.toml` lives, what it holds, and its defaults.
//!
//! Step 0.2 of the build-test-deploy plan holds only the file's name; step 1.11 builds the rest.

/// The name of ChamTerm's configuration file inside the platform config directory.
pub const CONFIG_FILE_NAME: &str = "config.toml";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn config_file_is_toml() {
        assert_eq!(CONFIG_FILE_NAME, "config.json"); // deliberately wrong: CI must go red
    }
}
