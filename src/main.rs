mod config;
mod ui;

use std::fs;
use std::path::PathBuf;
use std::process::Command;

use config::Config;
use gtk4 as gtk;
use gtk4::gio::ApplicationFlags;
use relm4::prelude::*;
use ui::AppModel;

fn pid_file_path() -> PathBuf {
    let runtime_dir = std::env::var("XDG_RUNTIME_DIR").unwrap_or_else(|_| "/tmp".to_string());
    PathBuf::from(runtime_dir).join("rs-keybinds.pid")
}

/// If an existing instance is running, signal it to close (toggle behavior) and return true.
fn toggle_existing_instance() -> bool {
    let pid_path = pid_file_path();
    if let Ok(contents) = fs::read_to_string(&pid_path) {
        if let Ok(pid) = contents.trim().parse::<u32>() {
            if PathBuf::from(format!("/proc/{pid}")).exists() {
                let _ = Command::new("kill").args(["-TERM", &pid.to_string()]).status();
                let _ = fs::remove_file(&pid_path);
                return true;
            }
        }
    }
    let _ = fs::write(&pid_path, std::process::id().to_string());
    false
}

fn main() {
    if toggle_existing_instance() {
        return;
    }

    let config = Config::load();
    let app = gtk::Application::new(Some("dev.annmaro.rs-keybinds"), ApplicationFlags::NON_UNIQUE);
    let relm_app = RelmApp::from_app(app);
    relm_app.run::<AppModel>(config);

    let _ = fs::remove_file(pid_file_path());
}
