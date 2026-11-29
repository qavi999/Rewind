#![windows_subsystem = "windows"]

mod types;
mod native;
mod i18n;
mod settings;
mod sound;
mod wasapi;
mod engine;
mod hud;
mod tray;
mod app_ui;

fn main() {
    app_ui::run();
}
