//! `traffic look <file>`: what the meter sees for some seconds. `traffic allow <sid>`: give the permission.
use smooth_platform::traffic::*;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let out = match a.get(1).map(|s| s.as_str()) {
        Some("allow") => format!("{:?}", allow(&a[2])),
        _ => {
            let mut w = Watch::default();
            let mut s = format!("allowed: {}\nfirst: {:?}\n", allowed(), w.look(6));
            for _ in 0..5 {
                std::thread::sleep(std::time::Duration::from_secs(1));
                s += &format!("{:?}\n", w.look(6));
            }
            w.end();
            s
        }
    };
    println!("{out}");
    if let (Some("look"), Some(f)) = (a.get(1).map(|s| s.as_str()), a.get(2)) {
        let _ = std::fs::write(f, out);
    }
}
