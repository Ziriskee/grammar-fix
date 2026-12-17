// Prevents additional console window on Windows in release, DO NOT REMOVE!!
// Gated on `windows` so non-Windows targets never see the attribute.
#![cfg_attr(all(not(debug_assertions), windows), windows_subsystem = "windows")]

fn main() {
    grammar_fix_lib::run()
}
