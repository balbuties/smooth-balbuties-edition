//! Where the islands of one screen go.
use crate::state::State;
use crate::ui::Ctx;
use crate::views::bar;
use smooth_compose::painter::Shared;
use smooth_core::config::{Edge, Island};
use smooth_core::layout::{fit_apps, grow, push, row, settle, Item, Placed};
use smooth_core::{rect, Rect};
use std::cmp::Ordering;

pub const GAP: f32 = 8.0;
pub const MARGIN: f32 = 8.0;
/// The strip kept free for the bar.
pub const STRIP: f32 = bar::PILL_H + MARGIN * 2.0 - 4.0;

/// An island this close to the row belongs to it, and one this close to an end of the bar goes there.
const JOIN: f32 = 24.0;
const END: f32 = 14.0;

/// Where on a bar of width `w` an island goes that is dropped with its middle at `x`: its own place, as in the
/// settings, or `None` for back in the row. `bar`: the islands and their widths.
pub fn own_place(st: &State, w: f32, bar: &[(Island, f32)], i: Island, x: f32) -> Option<f32> {
    let own = bar.iter().find(|b| b.0 == i)?.1;
    let (left, right) = (x - own / 2.0, x + own / 2.0);
    // The ends come first: a full bar reaches them too, but not for ever.
    if left < MARGIN + END {
        return Some(0.0);
    }
    if right > w - MARGIN - END {
        return Some(1.0);
    }
    // Without the island itself, so that the answer does not depend on where it was a moment ago.
    let row = bar.iter().filter(|b| b.0 != i && !st.cfg.bar.places.contains_key(&b.0)).map(|b| b.1 + GAP).sum::<f32>() - GAP;
    if row > 0.0 && left < (w + row) / 2.0 + GAP + JOIN && right > (w - row) / 2.0 - GAP - JOIN {
        return None;
    }
    Some(((left - MARGIN) / (w - MARGIN * 2.0 - own).max(1.0)).clamp(0.0, 1.0))
}

/// Places in units of the interface, on a screen of `w`×`h` such units. Fills in `ctx.apps`.
/// `grown`: an island that has turned into a panel of that size; the others make room for it.
pub fn islands(st: &State, sh: &Shared, ctx: &mut Ctx, grown: Option<(Island, (f32, f32))>) -> Vec<(Island, Rect)> {
    let order = &st.cfg.bar.order;
    let mid = order.iter().position(|i| *i == Island::Pill).unwrap_or(0);
    let mut items: Vec<_> = order.iter().map(|i| Item { kind: *i, w: if *i == Island::Apps { 0.0 } else { bar::size(st, sh, *ctx, *i).0 } }).collect();
    // Keep the user's position in the order even when all favourite apps are closed.
    items.retain(|i| i.kind != Island::Tray || i.w > 0.0);
    // The apps take what the others leave.
    let n = st.tasks_on(ctx.monitor).len();
    loop {
        let others: f32 = items.iter().filter(|i| i.kind != Island::Apps).map(|i| i.w + GAP).sum();
        let (least, room) = (10.0 + bar::SLOT, ctx.w - MARGIN * 2.0 - others);
        ctx.apps = fit_apps(n, bar::SLOT, least, room);
        if ctx.apps >= n.min(4) && room >= least {
            break;
        }
        // Too tight: apps matter more than the widgets, and those furthest from the pill go first.
        let far = |i: &Item<Island>| order.iter().position(|o| *o == i.kind).unwrap_or(mid).abs_diff(mid);
        // Small buttons that are nowhere else to be found go last.
        let Some(out) = items.iter().filter(|i| !i.kind.fixed()).max_by_key(|i| (!i.kind.button(), far(i))).map(|i| i.kind) else { break };
        items.retain(|i| i.kind != out);
    }
    for i in items.iter_mut().filter(|i| i.kind == Island::Apps) {
        i.w = bar::size(st, sh, *ctx, Island::Apps).0;
    }
    // Those with a place of their own, and the others as a row in the middle.
    let places = &st.cfg.bar.places;
    let (own, rest): (Vec<_>, Vec<_>) = items.iter().partition(|i| places.contains_key(&i.kind));
    let free = !own.is_empty();
    let mut placed = row(&rest, ctx.w, GAP);
    if free {
        placed.extend(own.iter().map(|i| Placed { kind: i.kind, x: MARGIN + places[&i.kind] * (ctx.w - MARGIN * 2.0 - i.w).max(0.0), w: i.w }));
        placed = settle(&placed, ctx.w, GAP, MARGIN);
    }
    if let Some((i, s)) = grown {
        // A panel stays over its island, and one from the side opens away from the pill.
        let at = order.iter().position(|o| *o == i).unwrap_or(mid);
        let hold = match at.cmp(&mid) {
            Ordering::Less => 1.0,
            Ordering::Equal => 0.5,
            Ordering::Greater => 0.0,
        };
        placed = if free { push(&placed, i, s.0, places.get(&i).copied().unwrap_or(hold), ctx.w, GAP, MARGIN) } else { grow(&placed, i, s.0, hold, ctx.w, GAP, MARGIN) };
    }
    let bottom = st.cfg.bar.edge == Edge::Bottom;
    let line = if bottom { ctx.h - MARGIN - bar::PILL_H / 2.0 } else { MARGIN + bar::PILL_H / 2.0 };
    let place = |p: Placed<Island>| {
        let rest = if p.kind == Island::Pill { bar::PILL_H } else { bar::H };
        let h = match grown {
            Some((i, s)) if i == p.kind => s.1,
            _ if p.kind == Island::Pill => bar::pill_height(st),
            _ => bar::H,
        };
        // Panels grow away from the edge.
        (p.kind, rect(p.x, if bottom { line + rest / 2.0 - h } else { line - rest / 2.0 }, p.w, h))
    };
    placed.into_iter().map(place).collect()
}

/// Keep the whole row clear, even when a notification makes the pill taller.
pub fn popover(st: &State, ctx: Ctx, from: Rect, size: (f32, f32)) -> Rect {
    let gap = if st.cfg.bar.magnify { 16.0 } else { 10.0 };
    let inset = MARGIN + bar::pill_height(st) + gap;
    let w = size.0.min((ctx.w - 2.0 * MARGIN).max(1.0));
    let h = size.1.min((ctx.h - inset - MARGIN).max(1.0));
    let x = (from.cx() - w / 2.0).clamp(MARGIN, (ctx.w - w - MARGIN).max(MARGIN));
    let y = if st.cfg.bar.edge == Edge::Bottom { ctx.h - inset - h } else { inset };
    rect(x, y, w, h)
}

/// A panel of size `s` that floats next to `from`, away from the edge.
pub fn above(st: &State, ctx: Ctx, from: Rect, s: (f32, f32), gap: f32) -> Rect {
    let x = (from.cx() - s.0 / 2.0).clamp(MARGIN, (ctx.w - s.0 - MARGIN).max(MARGIN));
    let bottom = ctx.h - MARGIN - bar::PILL_H;
    let y = if st.cfg.bar.edge == Edge::Bottom { from.y.min(bottom + 3.0) - gap - s.1 } else { from.bottom().max(MARGIN + bar::PILL_H - 3.0) + gap };
    rect(x, y.clamp(MARGIN, (ctx.h - s.1 - MARGIN).max(MARGIN)), s.0, s.1)
}
/// A menu at a point: beside the pointer, or next to the bar, never off the screen.
pub fn at(st: &State, ctx: Ctx, x: f32, y: f32, s: (f32, f32)) -> Rect {
    let bottom = st.cfg.bar.edge == Edge::Bottom;
    if if bottom { y > ctx.h - STRIP } else { y < STRIP } {
        return above(st, ctx, rect(x, if bottom { ctx.h - STRIP } else { STRIP }, 0.0, 0.0), s, 4.0);
    }
    let top = if y + s.1 > ctx.h - MARGIN { y - s.1 } else { y };
    rect(x.clamp(MARGIN, (ctx.w - s.0 - MARGIN).max(MARGIN)), top.clamp(MARGIN, (ctx.h - s.1 - MARGIN).max(MARGIN)), s.0, s.1)
}
pub fn middle(ctx: Ctx, s: (f32, f32)) -> Rect {
    rect(((ctx.w - s.0) / 2.0).round(), ((ctx.h - s.1) / 2.0 - 12.0).max(MARGIN).round(), s.0, s.1)
}

#[cfg(test)]
mod tests {
    use super::*;
    use smooth_compose::Gfx;
    fn screen(w: f32, h: f32) -> (Ctx, State) {
        let look = smooth_platform::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, polish: false, accent: None };
        (Ctx { apps: 0, monitor: 0, w, h }, State::new(Default::default(), look))
    }
    fn shared() -> Shared {
        Gfx::fonts().unwrap()
    }
    #[test]
    fn tray_only_takes_space_for_visible_pins() {
        let sh = shared();
        let (mut ctx, mut st) = screen(1920.0, 1080.0);
        let original = islands(&st, &sh, &mut ctx, None);
        st.cfg.bar.toggle_tray_pin("app:chat:1");
        assert_eq!(islands(&st, &sh, &mut ctx, None), original);
        let mut icon = smooth_platform::tray::Icon::default();
        icon.pin_key = "app:chat:1".into();
        icon.image = Some(smooth_platform::image::Pixels { w: 1, h: 1, bgra: vec![255; 4] }.into());
        st.tray.push(icon);
        let shown = islands(&st, &sh, &mut ctx, None);
        assert!(shown.iter().any(|(i, r)| *i == Island::Tray && r.w > 0.0));
        st.tray[0].hidden = true;
        assert_eq!(islands(&st, &sh, &mut ctx, None), original);
        st.tray[0].hidden = false;
        assert_eq!(islands(&st, &sh, &mut ctx, None), shown);
        for i in 2..=30 {
            let mut other = st.tray[0].clone();
            other.pin_key = format!("app:chat:{i}");
            st.cfg.bar.toggle_tray_pin(&other.pin_key);
            st.tray.push(other);
        }
        let width = bar::size(&st, &sh, ctx, Island::Tray).0;
        assert!(width > 42.0 && width <= ctx.w * 0.2);
    }

    #[test]
    fn neighbours_make_room_for_an_open_panel() {
        let sh = shared();
        for (w, h) in [(1920.0, 1080.0), (2560.0, 1440.0), (1366.0, 768.0), (1080.0, 1920.0)] {
            for grown in [None, Some((Island::Pill, (456.0, 700.0))), Some((Island::Status, (384.0, 500.0)))] {
                let (mut ctx, st) = screen(w, h);
                let v = islands(&st, &sh, &mut ctx, grown);
                assert!(v.iter().any(|i| i.0 == Island::Pill));
                if let Some((i, s)) = grown {
                    let r = v.iter().find(|x| x.0 == i).unwrap().1;
                    assert_eq!((r.w, r.h), s);
                }
                for (i, r) in &v {
                    assert!(r.x >= 0.0 && r.right() <= w && r.y >= 0.0 && r.bottom() <= h, "{i:?} {r:?} on {w}x{h}");
                }
            }
        }
    }
    #[test]
    fn a_moved_island_stays_where_it_was_dropped() {
        let sh = shared();
        for w in [1366.0, 1536.0, 1920.0, 2560.0] {
            let (mut ctx, mut st) = screen(w, 1000.0);
            let row = islands(&st, &sh, &mut ctx, None);
            let widths = |v: &[(Island, Rect)]| v.iter().map(|b| (b.0, b.1.w)).collect::<Vec<_>>();
            let mine = |v: &[(Island, Rect)], i| v.iter().find(|b| b.0 == i).unwrap().1;
            // To the far right, and it is flush with the end.
            let f = own_place(&st, w, &widths(&row), Island::Desktop, w - 30.0);
            assert_eq!(f, Some(1.0), "on {w}");
            st.cfg.bar.places.insert(Island::Desktop, 1.0);
            let v = islands(&st, &sh, &mut ctx, None);
            assert_eq!(mine(&v, Island::Desktop).right(), w - MARGIN);
            // The others are in the middle without it.
            let others: Vec<_> = v.iter().filter(|b| b.0 != Island::Desktop).map(|b| b.1).collect();
            assert!((others[0].x - (w - others[others.len() - 1].right())).abs() <= 1.0, "{others:?} on {w}");
            // An open panel leaves it alone if there is room, and never covers it.
            let v = islands(&st, &sh, &mut ctx, Some((Island::Status, (384.0, 500.0))));
            if let Some(d) = v.iter().find(|b| b.0 == Island::Desktop) {
                assert_eq!(d.1.right(), w - MARGIN);
            }
            assert!(v.windows(2).all(|p| p[1].1.x >= p[0].1.right() + GAP - 0.1), "{v:?}");
            // Dropped on the row, it belongs there again.
            assert_eq!(own_place(&st, w, &widths(&row), Island::Desktop, w / 2.0), None);
        }
    }
    #[test]
    fn the_end_of_a_full_bar_is_still_the_end() {
        let sh = shared();
        let (mut ctx, mut st) = screen(1000.0, 800.0);
        let row = islands(&st, &sh, &mut ctx, None);
        let widths: Vec<_> = row.iter().map(|b| (b.0, b.1.w)).collect();
        let free = 1000.0 - widths.iter().map(|b| b.1 + GAP).sum::<f32>();
        assert!(free < 120.0, "{free}");
        assert_eq!(own_place(&st, 1000.0, &widths, Island::Desktop, 985.0), Some(1.0));
        assert_eq!(own_place(&st, 1000.0, &widths, Island::Desktop, 10.0), Some(0.0));
        assert_eq!(own_place(&st, 1000.0, &widths, Island::Desktop, 500.0), None);
        // On a wider screen it is there too.
        st.cfg.bar.places.insert(Island::Desktop, 1.0);
        let v = islands(&st, &sh, &mut screen(1920.0, 800.0).0, None);
        assert_eq!(v.last().map(|b| (b.0, b.1.right())), Some((Island::Desktop, 1920.0 - MARGIN)));
    }
    #[test]
    fn panels_of_moved_islands_open_on_the_screen() {
        let sh = shared();
        for place in [0.0, 0.1, 0.5, 0.93, 1.0] {
            for i in [Island::Status, Island::Pill] {
                let (mut ctx, mut st) = screen(1536.0, 864.0);
                st.cfg.bar.order.insert(0, Island::Reze);
                st.cfg.bar.places = [(i, place), (Island::Desktop, 1.0), (Island::Reze, 0.0)].into();
                let v = islands(&st, &sh, &mut ctx, Some((i, (456.0, 700.0))));
                assert_eq!(v.iter().find(|b| b.0 == i).unwrap().1.w, 456.0);
                assert!(v.iter().all(|b| b.1.x >= MARGIN && b.1.right() <= ctx.w - MARGIN), "{v:?}");
                assert!(v.windows(2).all(|p| p[1].1.x >= p[0].1.right() + GAP - 0.1), "{v:?}");
            }
        }
    }
    #[test]
    fn popovers_clear_the_bar_on_both_edges() {
        let sh = shared();
        for (w, h) in [(1920.0, 1080.0), (1366.0, 768.0), (800.0, 600.0), (540.0, 960.0)] {
            let (mut ctx, mut st) = screen(w, h);
            for edge in [Edge::Bottom, Edge::Top] {
                st.cfg.bar.edge = edge;
                let row = islands(&st, &sh, &mut ctx, None);
                for (_, from) in &row {
                    for size in [(640.0, 740.0), (800.0, 478.0), (384.0, 500.0)] {
                        let r = popover(&st, ctx, *from, size);
                        assert!(r.x >= MARGIN && r.right() <= w - MARGIN && r.y >= MARGIN && r.bottom() <= h - MARGIN, "{r:?} on {w}x{h}");
                        for (_, island) in &row {
                            match edge {
                                Edge::Bottom => assert!(r.bottom() + 10.0 <= island.y),
                                Edge::Top => assert!(r.y >= island.bottom() + 10.0),
                            }
                        }
                    }
                }
            }
        }
    }
    #[test]
    fn start_and_search_share_an_anchor() {
        let (ctx, mut st) = screen(1920.0, 1080.0);
        st.cfg.bar.magnify = false;
        let button = rect(902.0, 1033.0, 36.0, 32.0);
        for size in [(640.0, 615.0), (800.0, 478.0)] {
            let r = popover(&st, ctx, button, size);
            assert_eq!((r.w, r.h), size);
            assert_eq!(r.cx(), button.cx());
            assert_eq!(r.bottom(), ctx.h - MARGIN - bar::PILL_H - 10.0);
        }
    }
    #[test]
    fn a_full_bar_gives_up_widgets_before_apps() {
        let sh = shared();
        let mut st = screen(0.0, 0.0).1;
        st.cfg.bar.order = Island::ALL.to_vec();
        for w in [1920.0, 1366.0, 1080.0, 800.0] {
            let mut ctx = screen(w, 900.0).0;
            let v = islands(&st, &sh, &mut ctx, None);
            for must in [Island::Pill, Island::Status, Island::Apps] {
                assert!(v.iter().any(|i| i.0 == must), "{must:?} on {w}");
            }
            let (first, last) = (v[0].1, v[v.len() - 1].1);
            assert!(first.x >= MARGIN && (first.x - (w - last.right())).abs() <= 1.0, "{first:?} {last:?} on {w}");
        }
    }
    #[test]
    fn the_way_to_the_desktop_outlasts_the_other_widgets() {
        let sh = shared();
        let mut st = screen(0.0, 0.0).1;
        st.cfg.bar.order = Island::ALL.to_vec();
        for w in [1920.0, 1366.0, 1080.0, 800.0] {
            let v = islands(&st, &sh, &mut screen(w, 900.0).0, None);
            let others = v.iter().any(|i| !i.0.fixed() && !i.0.button());
            assert!(!others || [Island::Desktop, Island::Reze].iter().all(|b| v.iter().any(|i| i.0 == *b)), "{v:?} on {w}");
        }
    }
    #[test]
    fn panels_and_menus_stay_on_the_screen() {
        let (ctx, st) = screen(1366.0, 768.0);
        for x in [0.0, 700.0, 1366.0] {
            let r = above(&st, ctx, rect(x, 720.0, 40.0, 40.0), (400.0, 600.0), 10.0);
            assert!(r.x >= MARGIN && r.right() <= ctx.w - MARGIN && r.y >= MARGIN && r.bottom() < 720.0);
            let r = at(&st, ctx, x, 767.0, (200.0, 300.0));
            assert!(r.x >= MARGIN && r.right() <= ctx.w - MARGIN && r.bottom() <= ctx.h);
        }
    }
}
