//! `game list`: what game mode would close here, touching nothing. `game only <file name>`: closes that one
//! background program and nothing else, and brings it back.
use smooth_platform::{game, wins};
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let open: Vec<String> = wins::Lister::default().list().into_iter().map(|w| w.exe).collect();
    let all = game::background(&open);
    for (name, memory) in &all {
        println!("{name}  {} MB", memory >> 20);
    }
    if let (Some("only"), Some(one)) = (a.get(1).map(|s| s.as_str()), a.get(2)) {
        let mut keep: Vec<String> = all.iter().map(|x| x.0.clone()).filter(|n| !n.eq_ignore_ascii_case(one)).collect();
        keep.push("msedgewebview2.exe".into());
        // Whatever starts in between would not be on the list, so look again just before.
        assert!(game::background(&open).iter().all(|x| x.0.eq_ignore_ascii_case(one) || keep.contains(&x.0)), "something new started, nothing was closed");
        println!("freed {} KB, waiting to come back: {}", game::stop(&keep, &open) >> 10, game::pending());
        std::thread::sleep(std::time::Duration::from_secs(2));
        game::reopen();
        println!("still waiting: {}", game::pending());
    }
}
