//! What the Balbuties Edition does the first time it starts: those who come from a copy that still
//! had the original bar get the bar of this edition.
use crate::app::file;
use smooth_core::config::Config;
use smooth_platform::util;

/// Once for a data folder, before the settings are read.
pub fn first() {
    let mark = file("layout-2.txt");
    if std::env::var_os("SMOOTH_TEST").is_some() || mark.exists() {
        return;
    }
    let _ = std::fs::create_dir_all(util::data_dir());
    let path = file("config.toml");
    if path.exists() {
        let mut c = Config::load(&path);
        if c.leave_original_bar() {
            let _ = c.save(&path);
        }
    }
    let _ = std::fs::write(mark, "done");
}
