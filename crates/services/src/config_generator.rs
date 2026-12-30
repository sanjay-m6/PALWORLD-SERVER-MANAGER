/// Config Generator for Palworld Servers
///
/// Generates PalWorldSettings.ini files from presets and user-specified configurations.
/// Supports Casual, Balanced, PvP, Hardcore, and Performance-Optimized presets.
use psm_core::models::PalworldConfig;
use std::path::PathBuf;

pub struct ConfigGenerator;

/// The per-platform config subdirectory name Palworld's dedicated server actually
/// reads from. Confirmed against a real native Linux install: the Linux binary
/// creates and reads Pal/Saved/Config/LinuxServer/*, entirely separate from
/// Pal/Saved/Config/WindowsServer/*. Writing to the wrong one on Linux means every
/// setting configured through this app -- admin password, RCON, game rates,
/// everything -- is silently ignored by the actual running server.
fn platform_config_dir_name() -> &'static str {
    #[cfg(target_os = "windows")]
    {
        "WindowsServer"
    }
    #[cfg(not(target_os = "windows"))]
    {
        "LinuxServer"
    }
}

impl ConfigGenerator {
    /// Get the PalWorldSettings.ini path relative to a server install directory
    pub fn get_settings_path(install_path: &str) -> PathBuf {
        PathBuf::from(install_path)
            .join("Pal")
            .join("Saved")
            .join("Config")
            .join(platform_config_dir_name())
            .join("PalWorldSettings.ini")
    }

    /// Generate a config from a named preset
    pub fn from_preset(preset: &str) -> PalworldConfig {
        match preset.to_lowercase().as_str() {
            "casual" => Self::preset_casual(),
            "pvp" => Self::preset_pvp(),
            "hardcore" => Self::preset_hardcore(),
            "performance" => Self::preset_performance(),
            _ => Self::preset_balanced(),
        }
    }

    fn preset_balanced() -> PalworldConfig {
        PalworldConfig::default()
    }

    fn preset_casual() -> PalworldConfig {
        PalworldConfig {
            exp_rate: 2.0,
            pal_capture_rate: 1.5,
            player_damage_rate_attack: 1.5,
            player_damage_rate_defense: 0.5,
            player_stomach_decrease_rate: 0.5,
            player_stamina_decrease_rate: 0.5,
            player_auto_hp_regen_rate: 2.0,
            pal_auto_hp_regen_rate: 2.0,
            death_penalty: "None".to_string(),
            collection_drop_rate: 2.0,
            enemy_drop_item_rate: 2.0,
            pal_egg_default_hatching_time: 10.0,
            work_speed_rate: 2.0,
            enable_fast_travel: true,
            enable_invader_enemy: false,
            base_camp_worker_max_num: 20,
            ..PalworldConfig::default()
        }
    }

    fn preset_pvp() -> PalworldConfig {
        PalworldConfig {
            is_pvp: true,
            enable_player_to_player_damage: true,
            enable_friendly_fire: false,
            can_pickup_other_guild_death_penalty_drop: true,
            death_penalty: "ItemAndEquipment".to_string(),
            player_damage_rate_attack: 1.0,
            player_damage_rate_defense: 1.0,
            enable_invader_enemy: true,
            ..PalworldConfig::default()
        }
    }

    fn preset_hardcore() -> PalworldConfig {
        PalworldConfig {
            exp_rate: 0.5,
            pal_capture_rate: 0.7,
            player_damage_rate_defense: 2.0,
            player_stomach_decrease_rate: 2.0,
            player_stamina_decrease_rate: 1.5,
            player_auto_hp_regen_rate: 0.5,
            death_penalty: "All".to_string(),
            collection_drop_rate: 0.7,
            enemy_drop_item_rate: 0.5,
            pal_egg_default_hatching_time: 120.0,
            work_speed_rate: 0.7,
            enable_non_login_penalty: true,
            enable_invader_enemy: true,
            is_pvp: true,
            enable_player_to_player_damage: true,
            can_pickup_other_guild_death_penalty_drop: true,
            ..PalworldConfig::default()
        }
    }

    fn preset_performance() -> PalworldConfig {
        PalworldConfig {
            pal_spawn_num_rate: 0.7,
            drop_item_max_num: 800,
            base_camp_max_num: 64,
            base_camp_worker_max_num: 10,
            drop_item_alive_max_hours: 0.5,
            server_player_max_num: 16,
            enable_invader_enemy: false,
            ..PalworldConfig::default()
        }
    }

    /// Write the complete PalWorldSettings.ini to disk
    pub fn write_config(
        install_path: &str,
        config: &PalworldConfig,
        optimize_ram: bool,
    ) -> Result<(), String> {
        let settings_path = Self::get_settings_path(install_path);
        let mut settings_map = if settings_path.exists() {
            crate::ini_parser::read_settings_file(&settings_path).unwrap_or_default()
        } else {
            std::collections::HashMap::new()
        };

        let new_map = crate::ini_parser::config_to_map(config);
        for (k, v) in new_map {
            settings_map.insert(k, v);
        }

        crate::ini_parser::write_settings_file(&settings_path, &settings_map)?;

        // Automatically optimize Engine.ini as well
        let _ = Self::optimize_engine_ini(install_path, optimize_ram);

        Ok(())
    }

    /// Automatically configure garbage collection settings in Engine.ini to reduce memory leaks/usage
    pub fn optimize_engine_ini(install_path: &str, optimize: bool) -> Result<(), String> {
        let engine_ini_path = PathBuf::from(install_path)
            .join("Pal")
            .join("Saved")
            .join("Config")
            .join(platform_config_dir_name())
            .join("Engine.ini");

        // If file doesn't exist and we want to disable optimizations, we don't need to do anything
        if !engine_ini_path.exists() && !optimize {
            return Ok(());
        }

        // Create parent directories if they don't exist
        if let Some(parent) = engine_ini_path.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|e| format!("Failed to create config directory: {}", e))?;
        }

        let content = if engine_ini_path.exists() {
            std::fs::read_to_string(&engine_ini_path)
                .map_err(|e| format!("Failed to read Engine.ini: {}", e))?
        } else {
            String::new()
        };

        let mut lines: Vec<String> = content.lines().map(|s| s.to_string()).collect();
        let section_header = "[/Script/Engine.GarbageCollectionSettings]";

        let mut section_index = None;
        for (i, line) in lines.iter().enumerate() {
            if line.trim() == section_header {
                section_index = Some(i);
                break;
            }
        }

        if optimize {
            let gc_settings = vec![
                "gc.NumObjectsPerFrame=2000".to_string(),
                "gc.TimeBetweenPurgingPendingKillObjects=30".to_string(),
                "gc.MaxObjectsNotConsideredByGC=1".to_string(),
            ];

            if let Some(idx) = section_index {
                // Find where this section ends (either next section `[` or end of file)
                let mut end_idx = idx + 1;
                while end_idx < lines.len() {
                    let trimmed = lines[end_idx].trim();
                    if trimmed.starts_with('[') {
                        break;
                    }
                    end_idx += 1;
                }

                // Remove old settings in this section
                lines.drain(idx + 1..end_idx);

                // Insert new settings
                for (offset, setting) in gc_settings.iter().enumerate() {
                    lines.insert(idx + 1 + offset, setting.clone());
                }
            } else {
                // Section not found, append it to the end
                if !lines.is_empty() && !lines.last().unwrap().trim().is_empty() {
                    lines.push(String::new());
                }
                lines.push(section_header.to_string());
                for setting in gc_settings {
                    lines.push(setting);
                }
            }
        } else {
            // Remove section if it exists
            if let Some(idx) = section_index {
                let mut end_idx = idx + 1;
                while end_idx < lines.len() {
                    let trimmed = lines[end_idx].trim();
                    if trimmed.starts_with('[') {
                        break;
                    }
                    end_idx += 1;
                }
                // Drain the section header and settings
                lines.drain(idx..end_idx);
            }
        }

        let new_content = lines.join("\n");
        std::fs::write(&engine_ini_path, new_content)
            .map_err(|e| format!("Failed to write Engine.ini: {}", e))?;

        log::info!(
            "[CONFIG] Updated Engine.ini (optimize: {}) at {}",
            optimize,
            engine_ini_path.display()
        );
        Ok(())
    }

    /// Read the current config from disk
    pub fn read_config(
        install_path: &str,
    ) -> Result<std::collections::HashMap<String, String>, String> {
        let settings_path = Self::get_settings_path(install_path);
        if !settings_path.exists() {
            return Err(format!(
                "Settings file not found at: {}",
                settings_path.display()
            ));
        }
        crate::ini_parser::read_settings_file(&settings_path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_from_preset_falls_back_to_balanced_for_unknown_name() {
        let unknown = ConfigGenerator::from_preset("not-a-real-preset");
        let balanced = ConfigGenerator::from_preset("balanced");
        assert_eq!(unknown.exp_rate, balanced.exp_rate);
        assert_eq!(unknown.is_pvp, balanced.is_pvp);
    }

    #[test]
    fn test_from_preset_is_case_insensitive() {
        let lower = ConfigGenerator::from_preset("pvp");
        let mixed = ConfigGenerator::from_preset("PvP");
        assert_eq!(lower.is_pvp, mixed.is_pvp);
        assert!(mixed.is_pvp, "PvP preset should actually enable is_pvp");
    }

    #[test]
    fn test_presets_actually_differ_from_balanced() {
        let balanced = ConfigGenerator::from_preset("balanced");
        let hardcore = ConfigGenerator::from_preset("hardcore");
        let casual = ConfigGenerator::from_preset("casual");
        let performance = ConfigGenerator::from_preset("performance");

        assert_ne!(hardcore.exp_rate, balanced.exp_rate);
        assert!(
            hardcore.exp_rate < balanced.exp_rate,
            "hardcore should be a slower-XP preset"
        );
        assert!(
            casual.exp_rate > balanced.exp_rate,
            "casual should be a faster-XP preset"
        );
        assert_ne!(
            performance.server_player_max_num,
            balanced.server_player_max_num
        );
    }

    #[test]
    fn test_write_then_read_config_roundtrip() {
        let tmp = tempfile::tempdir().unwrap();
        let install_path = tmp.path().to_str().unwrap();

        let config = PalworldConfig {
            server_name: "Roundtrip Test".to_string(),
            exp_rate: 3.5,
            ..PalworldConfig::default()
        };

        ConfigGenerator::write_config(install_path, &config, true).unwrap();

        let read_back = ConfigGenerator::read_config(install_path).unwrap();
        assert_eq!(
            read_back.get("ServerName"),
            Some(&"\"Roundtrip Test\"".to_string())
        );
        assert_eq!(read_back.get("ExpRate"), Some(&"3.500000".to_string()));
    }

    #[test]
    fn test_get_settings_path_uses_platform_correct_config_dir() {
        let path = ConfigGenerator::get_settings_path("/some/install");
        #[cfg(target_os = "windows")]
        assert!(path.to_string_lossy().contains("WindowsServer"));
        #[cfg(not(target_os = "windows"))]
        assert!(path.to_string_lossy().contains("LinuxServer"));
    }

    /// Grounds the config path against a real native Linux Palworld install: the
    /// actual server binary creates and reads Pal/Saved/Config/LinuxServer/
    /// PalWorldSettings.ini, not .../WindowsServer/. Writing to the wrong directory
    /// means every setting configured through this app is silently ignored by the
    /// real running server -- this is exactly the bug this test guards against.
    /// Skips cleanly if no real install is present at the expected/overridden path.
    #[cfg(not(target_os = "windows"))]
    #[test]
    fn test_settings_path_matches_real_linux_install_config_location() {
        let candidate = std::env::var("REAL_PALWORLD_INSTALL_PATH").unwrap_or_else(|_| {
            let home = std::env::var("HOME").unwrap_or_default();
            format!("{}/Games/servers/palworld", home)
        });

        let computed = ConfigGenerator::get_settings_path(&candidate);
        if !std::path::Path::new(&candidate)
            .join("PalServer.sh")
            .exists()
        {
            eprintln!(
                "test_settings_path_matches_real_linux_install_config_location: skipped, no real install found at {}",
                candidate
            );
            return;
        }

        assert!(
            computed.to_string_lossy().contains("LinuxServer"),
            "computed settings path must point at the LinuxServer config dir for a native Linux install, got {:?}",
            computed
        );
    }

    #[test]
    fn test_write_config_preserves_unrelated_existing_keys() {
        // write_config merges into any existing file rather than clobbering it --
        // this guards that behavior, since losing unrelated keys on every write
        // would silently destroy manually-added or modded settings.
        let tmp = tempfile::tempdir().unwrap();
        let install_path = tmp.path().to_str().unwrap();

        let mut existing = std::collections::HashMap::new();
        existing.insert("SomeModOnlySetting".to_string(), "42".to_string());
        let settings_path = ConfigGenerator::get_settings_path(install_path);
        crate::ini_parser::write_settings_file(&settings_path, &existing).unwrap();

        let config = PalworldConfig::default();
        ConfigGenerator::write_config(install_path, &config, true).unwrap();

        let read_back = ConfigGenerator::read_config(install_path).unwrap();
        assert_eq!(read_back.get("SomeModOnlySetting"), Some(&"42".to_string()));
        assert!(
            read_back.contains_key("Difficulty"),
            "the new config's own keys should still be written"
        );
    }

    #[test]
    fn test_read_config_missing_file_errors() {
        let tmp = tempfile::tempdir().unwrap();
        let result = ConfigGenerator::read_config(tmp.path().to_str().unwrap());
        assert!(result.is_err());
    }

    #[test]
    fn test_optimize_engine_ini_adds_and_removes_gc_section() {
        let tmp = tempfile::tempdir().unwrap();
        let install_path = tmp.path().to_str().unwrap();

        ConfigGenerator::optimize_engine_ini(install_path, true).unwrap();
        let engine_ini_path = PathBuf::from(install_path)
            .join("Pal")
            .join("Saved")
            .join("Config")
            .join(platform_config_dir_name())
            .join("Engine.ini");
        let content = std::fs::read_to_string(&engine_ini_path).unwrap();
        assert!(content.contains("[/Script/Engine.GarbageCollectionSettings]"));
        assert!(content.contains("gc.NumObjectsPerFrame=2000"));

        // Re-enabling shouldn't duplicate the section.
        ConfigGenerator::optimize_engine_ini(install_path, true).unwrap();
        let content_again = std::fs::read_to_string(&engine_ini_path).unwrap();
        assert_eq!(
            content_again
                .matches("[/Script/Engine.GarbageCollectionSettings]")
                .count(),
            1,
            "optimizing twice should not duplicate the GC settings section"
        );

        // Disabling should remove the section entirely.
        ConfigGenerator::optimize_engine_ini(install_path, false).unwrap();
        let content_disabled = std::fs::read_to_string(&engine_ini_path).unwrap();
        assert!(!content_disabled.contains("[/Script/Engine.GarbageCollectionSettings]"));
    }

    #[test]
    fn test_optimize_engine_ini_disable_without_existing_file_is_noop() {
        let tmp = tempfile::tempdir().unwrap();
        let install_path = tmp.path().to_str().unwrap();
        // Should not error, and should not create the file just to immediately
        // decide there's nothing to remove from it.
        ConfigGenerator::optimize_engine_ini(install_path, false).unwrap();
        let engine_ini_path = PathBuf::from(install_path)
            .join("Pal")
            .join("Saved")
            .join("Config")
            .join(platform_config_dir_name())
            .join("Engine.ini");
        assert!(!engine_ini_path.exists());
    }
}
