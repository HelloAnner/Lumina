// Prevents additional console window on Windows in release
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use lumina_lib::run;

fn main() {
    tracing_subscriber::fmt::init();
    run();
}
