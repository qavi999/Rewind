#![windows_subsystem = "windows"]

mod app_ui;
mod engine;
mod gdrive;
mod hud;
mod i18n;
mod icons;
mod native;
mod settings;
mod sound;
mod theme;
mod tray;
mod types;
mod ui_views;
mod wasapi;

fn main() {
    app_ui::run();
}
