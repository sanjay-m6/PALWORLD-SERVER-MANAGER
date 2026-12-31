//! Framework-independent backend services extracted from Palworld Server Manager v1.11.0.
//!
//! Contains zero Tauri and zero Iced dependencies.

#![allow(dead_code)]

pub mod access_control;
pub mod backup_ops;
pub mod backup_service;
pub mod config_generator;
pub mod config_service;
pub mod directory_validation;
pub mod discord_bot;
pub mod discord_webhooks;
pub mod extended_details;
pub mod firewall;
pub mod hub;
pub mod ini_parser;
pub mod installation_engine;
pub mod installation_manager;
pub mod log_watcher;
pub mod mods_compat;
pub mod mods_local;
pub mod mods_online;
pub mod mods_workshop;
pub mod network;
pub mod palworld_rest_api;
pub mod process_manager;
pub mod rcon;
pub mod rcon_ops;
pub mod scheduler;
pub mod server_import;
pub mod server_lifecycle;
pub mod server_registration;
pub mod server_service;
pub mod settings_service;
pub mod steamcmd;
pub mod steamcmd_engine;
pub mod system_analyzer;
pub mod update_manager;

pub use hub::{AppState, ServiceContext, ServiceHub};
