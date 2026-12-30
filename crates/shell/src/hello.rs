//! What the Balbuties Edition does the first time it starts: those who come from a copy that still
//! had the original bar get the bar of this edition, and everyone gets the buttons of game mode and of screenshots.
use crate::app::file;
use smooth_core::config::Config;
use smooth_platform::util;

/// Each of these happens once for a data folder, before the settings are read.
pub fn first() {
    if std::env::var_os("SMOOTH_TEST").is_some() {
        return;
    }
    let _ = std::fs::create_dir_all(util::data_dir());
    let path = file("config.toml");
    let once = |name: &str, act: fn(&mut Config) -> bool| {
        let mark = file(name);
        if !mark.exists() {
            let mut c = Config::load(&path);
            if act(&mut c) {
                let _ = c.save(&path);
            }
            let _ = std::fs::write(mark, "done");
        }
    };
    once("layout-2.txt", Config::leave_original_bar);
    once("game-button.txt", |c| {
        c.add_game_button();
        true
    });
    once("clips-button.txt", |c| {
        c.add_clips_button();
        true
    });
}
