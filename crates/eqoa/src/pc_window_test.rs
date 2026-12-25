//! Offline real-disc interaction coverage for modal windows in both interfaces.
//! This test never connects to a server and is ignored without the user's disc.
use super::*;

fn frame(p: &mut Play, r: &mut render::Renderer, w: &crate::walker::Walker, size: (u32, u32), now: &mut i64) {
    *now += 100;
    p.hud(r.ui.as_mut().expect("disc UI"), w, *now, glam::Mat4::IDENTITY, size, true);
}

fn open(p: &mut Play, r: &mut render::Renderer, w: &mut crate::walker::Walker, size: (u32, u32), now: &mut i64, msg: u32) {
    use crate::startmenu::keys;
    // The viewer's keyboard Escape branch calls this normal entry point;
    // the PC controller's Start instead opens Settings.
    p.open_start_menu(true);
    frame(p, r, w, size, now);
    assert_eq!(p.mode, 13, "Start opens the real menu");
    let start = p.start.as_ref().expect("CLIENT start menu");
    let menu = start.menu.main.menu;
    let n = start.menus.list[menu].entries.iter().position(|e| e.msg == msg).expect("disc menu entry");
    for _ in 0..n {
        p.start_key(keys::DOWN, true);
        frame(p, r, w, size, now);
        p.start_key(keys::DOWN, false);
        frame(p, r, w, size, now);
    }
    p.start_key(keys::CROSS, true);
    frame(p, r, w, size, now);
    p.start_key(keys::CROSS, false);
    for _ in 0..8 { frame(p, r, w, size, now); }
}

#[test]
#[ignore = "manual offline GPU interaction test: requires local disc"]
fn inventory_and_book_move_resize_zoom_and_restore() {
    check_windows(false);
    check_windows(true);
}

fn check_windows(pc: bool) {
    let (mut lib, source, output) = offline_assets();
    crate::settings::testing::reset(false);
    crate::hudlayout::testing_reset();
    crate::settings::set_ui_mode(pc).unwrap();
    // the full pages themselves (`floats` has its own tests)
    crate::settings::set_client(crate::settings::client().stone_with(|s| s.popups = false));
    let size = (960, 540);
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle_from_env());
    let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions::default())).unwrap();
    let (device, queue) = pollster::block_on(adapter.request_device(&render::packed::device_descriptor(&adapter))).unwrap();
    let mut renderer = render::Renderer::new(&device, &queue, render::TARGET_FORMAT);
    let mut play = fixture_play();
    for (i, item) in play.dump.inventory.items.iter_mut().enumerate() {
        item.item.name = format!("Fixture item {}", i + 1);
        item.inv_index = i as u32 + 1;
        item.quantity = 1;
    }
    play.loading.wait = None;
    play.take_modules(None);
    play.attach_ui(&mut renderer, &device, &queue, render::TARGET_FORMAT, &lib);
    let scene = source.scene(&lib);
    let (mut walker, _, _) = source.walker(&mut lib, &scene).expect("offline world walker");
    let mut now = 1000i64;
    frame(&mut play, &mut renderer, &walker, size, &mut now);
    let px = |p| render::ui::window_from_frame(size, p);
    let press = |p: &mut Play, at: [f32; 2]| {
        assert!(p.hud_press(px(at), size), "window control at {at:?}");
        assert!(p.hud_release());
    };
    let drag = |p: &mut Play, a: [f32; 2], b: [f32; 2]| {
        if !pc { return p.test_pad_drag(size, a, b); }
        assert!(p.hud_press(px(a), size), "window drag start {a:?}");
        assert!(p.hud_drag(px(b), size), "window drag move {b:?}");
        assert!(p.hud_release());
    };
    let check_controls = |p: &mut Play, r: &mut render::Renderer, now: &mut i64, mode| {
        for (command, visible) in [("", false), ("/hud", true), ("/hud lock", false)] {
            if !command.is_empty() { p.chat_line(command); }
            frame(p, r, &walker, size, now);
            assert_eq!(p.pc_windows.geometry().map(|v| v.0), (pc || visible).then_some(mode),
                "untouched Controller windows stay native outside of /hud");
            let button_drawn = r.ui.as_ref().unwrap().quads.iter().any(|q| q.color == [0.26, 0.23, 0.16, 1.0]);
            assert_eq!(button_drawn, visible, "window {mode} edit buttons");
        }
    };
    play.open_dialog(&crate::ui::wide("Welcome, adventurer."), false);
    check_controls(&mut play, &mut renderer, &mut now, 9);
    play.close_dialog();
    play.open_start_menu(true);
    check_controls(&mut play, &mut renderer, &mut now, 13);
    play.start_key(144, true);
    frame(&mut play, &mut renderer, &walker, size, &mut now);
    play.open_options();
    check_controls(&mut play, &mut renderer, &mut now, 34);
    play.panel_key(27, true);
    for _ in 0..8 { frame(&mut play, &mut renderer, &walker, size, &mut now); }
    assert_eq!(play.mode, 0, "Options closes back to play");

    play.chat_line("/hud");
    // Open via the normal Start button, then select the actual disc menu row.
    open(&mut play, &mut renderer, &mut walker, size, &mut now, 0x0200_0000);
    assert!(play.items.visible, "ordinary Start menu opened Inventory");
    let (key, before, _, zoom) = play.pc_windows.geometry().expect("Inventory frame");
    assert_eq!(key, 1013);
    assert_eq!(play.pc_windows.scrollbars(), [false; 2]);
    let header = [before[0] + 25.0, before[1] + 9.0];
    drag(&mut play, header, [header[0] + 35.0, header[1] + 20.0]);
    frame(&mut play, &mut renderer, &walker, size, &mut now);
    let (_, moved, _, _) = play.pc_windows.geometry().unwrap();
    assert_ne!(moved, before, "Inventory moved");
    let grip = [moved[2] - 5.0, moved[3] - 5.0];
    drag(&mut play, grip, [grip[0] + 30.0, grip[1] + 20.0]);
    frame(&mut play, &mut renderer, &walker, size, &mut now);
    let (_, resized, _, _) = play.pc_windows.geometry().unwrap();
    assert!(resized[2] - resized[0] > moved[2] - moved[0] || resized[3] - resized[1] > moved[3] - moved[1], "Inventory resized");
    // the page has the frame's whole height, so it is made smaller before larger
    let mut resized = resized;
    for _ in 0..2 {
        press(&mut play, [resized[2] - 127.0, resized[1] + 9.0]);
        frame(&mut play, &mut renderer, &walker, size, &mut now);
        resized = play.pc_windows.geometry().unwrap().1;
    }
    let smaller = play.pc_windows.geometry().unwrap().3;
    assert!(smaller < zoom, "Inventory zoom reduced");
    press(&mut play, [resized[2] - 71.0, resized[1] + 9.0]);
    frame(&mut play, &mut renderer, &walker, size, &mut now);
    let (_, inventory_saved, _, inventory_zoom) = play.pc_windows.geometry().unwrap();
    assert!(inventory_zoom > smaller, "Inventory zoom increased");
    eprintln!("Inventory frame: before={before:?}, saved={inventory_saved:?}, zoom={inventory_zoom}%");
    press(&mut play, [inventory_saved[2] - 45.0, inventory_saved[1] + 9.0]);
    frame(&mut play, &mut renderer, &walker, size, &mut now);
    let pinned = play.pc_windows.geometry().unwrap().1;
    let header = [pinned[0] + 25.0, pinned[1] + 9.0];
    drag(&mut play, header, [header[0] - 20.0, header[1] - 10.0]);
    frame(&mut play, &mut renderer, &walker, size, &mut now);
    assert_eq!(play.pc_windows.geometry().unwrap().1, pinned, "pin prevents moving Inventory");
    press(&mut play, [pinned[2] - 45.0, pinned[1] + 9.0]);
    frame(&mut play, &mut renderer, &walker, size, &mut now);
    // Close by Start and reopen Ability through the same real menu.
    play.start_key(27, true);
    frame(&mut play, &mut renderer, &walker, size, &mut now);
    play.start_key(144, true);
    frame(&mut play, &mut renderer, &walker, size, &mut now);
    assert_eq!(play.mode, 0, "Start closes Inventory");
    open(&mut play, &mut renderer, &mut walker, size, &mut now, 0x0801_0000);
    assert_eq!(play.mode, 5, "ordinary Start menu opened Spell Book");
    let (key, book_before, source_rect, book_zoom) = play.pc_windows.geometry().expect("Spell Book frame");
    assert_eq!(key, 5);
    let capture_book = |lib: &mut esf::Library, name: &str| {
        if !pc { return; }
        let mut snapshot = fixture_play();
        snapshot.loading.wait = None;
        snapshot.take_modules(None);
        snapshot.mode = 5;
        snapshot.book_open = true;
        let path = output.join(name);
        let script = crate::viewer::Script { ms: 1000, controls: Default::default() };
        crate::viewer::shot_with(lib, &source, None, Some(script), size, path.to_str().unwrap(), Some(snapshot)).expect("Book PNG");
    };
    assert_eq!(play.pc_windows.scrollbars(), [false; 2], "ordinary Book open has no scrollbars");
    capture_book(&mut lib, "offline-pc-window-book.png");
    frame(&mut play, &mut renderer, &walker, (640, 480), &mut now);
    assert_eq!(play.pc_windows.scrollbars(), [false; 2], "an untouched Book fits the smaller display");
    frame(&mut play, &mut renderer, &walker, size, &mut now);
    for _ in 0..7 {
        assert!(play.window_wheel(-1.0));
        frame(&mut play, &mut renderer, &walker, size, &mut now);
    }
    assert!(play.book.sel >= 6, "wheel reaches beyond the first six spells without a permanent track");
    for _ in 0..7 {
        assert!(play.window_wheel(1.0));
        frame(&mut play, &mut renderer, &walker, size, &mut now);
    }
    for (delta, bars, file) in [
        ([-76., 0.], [true, false], "offline-pc-window-book-narrow.png"),
        ([0., -60.], [false, true], "offline-pc-window-book-short.png"),
    ] {
        let corner = [book_before[2] - 5., book_before[3] - 5.];
        drag(&mut play, corner, [corner[0] + delta[0], corner[1] + delta[1]]);
        frame(&mut play, &mut renderer, &walker, size, &mut now);
        assert_eq!(play.pc_windows.scrollbars(), if pc { bars } else { [false; 2] });
        capture_book(&mut lib, file);
        let bounds = play.pc_windows.geometry().unwrap().1;
        let corner = [bounds[2] - 5., bounds[3] - 5.];
        drag(&mut play, corner, [corner[0] - delta[0], corner[1] - delta[1]]);
        frame(&mut play, &mut renderer, &walker, size, &mut now);
        assert_eq!(play.pc_windows.scrollbars(), [false; 2], "enlarging the viewport clears its track");
        let bounds = play.pc_windows.geometry().unwrap().1;
        press(&mut play, [bounds[2] - 15., bounds[1] + 9.]);
        frame(&mut play, &mut renderer, &walker, size, &mut now);
    }
    let h = [book_before[0] + 25.0, book_before[1] + 9.0];
    drag(&mut play, h, [h[0] - 24.0, h[1] + 12.0]);
    frame(&mut play, &mut renderer, &walker, size, &mut now);
    let (_, moved, _, _) = play.pc_windows.geometry().unwrap();
    assert_ne!(moved, book_before, "Spell Book moved independently");
    let grip = [moved[2] - 5.0, moved[3] - 5.0];
    drag(&mut play, grip, [grip[0] - 25.0, grip[1] - 15.0]);
    frame(&mut play, &mut renderer, &walker, size, &mut now);
    let (_, resized, _, _) = play.pc_windows.geometry().unwrap();
    assert_ne!([resized[2]-resized[0], resized[3]-resized[1]], [moved[2]-moved[0], moved[3]-moved[1]], "Spell Book resized");
    press(&mut play, [resized[2] - 71.0, resized[1] + 9.0]);
    frame(&mut play, &mut renderer, &walker, size, &mut now);
    let (_, book_saved, _, zoom) = play.pc_windows.geometry().unwrap();
    if pc {
        // as large as the frame holds already: its page has the whole height
        assert!(zoom >= book_zoom, "Spell Book zoom not reduced");
    } else {
        assert!(zoom < book_zoom, "all spell rows stay on screen after shrinking");
    }
    assert_eq!(play.pc_windows.scrollbars(), [pc; 2]);
    eprintln!("Spell Book frame: before={book_before:?}, saved={book_saved:?}, zoom={zoom}%");
    play.chat_line("/hud lock");
    frame(&mut play, &mut renderer, &walker, size, &mut now);
    assert_eq!(play.pc_windows.scrollbars(), [pc; 2], "only PC needs scrollbars");
    assert_eq!(play.pc_windows.geometry().unwrap().3, zoom, "locking keeps the saved zoom");
    if !pc {
        let selected = play.book.sel;
        play.set_key(139, true, &mut walker, 16. / 9.);
        frame(&mut play, &mut renderer, &walker, size, &mut now);
        play.set_key(139, false, &mut walker, 16. / 9.);
        frame(&mut play, &mut renderer, &walker, size, &mut now);
        assert_ne!(play.book.sel, selected, "D-pad still navigates the resized Spell Book");
    }
    // Find a real book row via its existing hit test, then send its projected
    // location through Play's normal transformed mouse path.
    let original = play.book.sel;
    let mut hit = None;
    'outer: for y in (source_rect[1] as i32..source_rect[3] as i32).step_by(3) {
        for x in (source_rect[0] as i32..source_rect[2] as i32).step_by(3) {
            let point = [x as f32, y as f32];
            let projected = play.pc_windows.project(point);
            if projected[0] < book_saved[0] || projected[0] >= book_saved[2]-10.0 || projected[1] < book_saved[1]+19.0 || projected[1] >= book_saved[3]-10.0 { continue; }
            play.book.point(point);
            if play.book.sel != original { hit = Some((point, play.book.sel)); break 'outer; }
        }
    }
    let (native, expected) = hit.expect("visible selectable spell row");
    play.book.sel = original;
    let click = px(play.pc_windows.project(native));
    assert!(play.point(crate::mouse::Click::Target(click[0] as f64, click[1] as f64), size, false));
    assert_eq!(play.book.sel, expected, "transformed click selects the intended spell");
    eprintln!("Spell Book mapped selection: native={native:?}, window={click:?}, selected={expected}");
    play.book_key(27, true);
    frame(&mut play, &mut renderer, &walker, size, &mut now);
    assert_eq!(play.mode, 13, "Escape returns from Spell Book to Start");
    play.start_key(144, true);
    frame(&mut play, &mut renderer, &walker, size, &mut now);
    assert_eq!(play.mode, 0, "Start closes the menu");
    // A new window manager must reload both layouts from the saved store,
    // rather than merely retaining the first manager's in-memory state.
    play.chat_line("/hud");
    play.pc_windows = Default::default();
    open(&mut play, &mut renderer, &mut walker, size, &mut now, 0x0200_0000);
    let (key, restored, _, restored_zoom) = play.pc_windows.geometry().unwrap();
    assert_eq!(key, 1013);
    assert_eq!((restored, restored_zoom), (inventory_saved, inventory_zoom), "Inventory placement and zoom survive reopening after editing Book");
    play.start_key(27, true);
    frame(&mut play, &mut renderer, &walker, size, &mut now);
    play.start_key(144, true);
    frame(&mut play, &mut renderer, &walker, size, &mut now);
    open(&mut play, &mut renderer, &mut walker, size, &mut now, 0x0801_0000);
    let (key, restored, _, restored_zoom) = play.pc_windows.geometry().unwrap();
    assert_eq!(key, 5);
    assert_eq!((restored, restored_zoom), (book_saved, zoom), "Spell Book placement and zoom survive reopening");
    assert_eq!(play.pc_windows.scrollbars(), [pc; 2], "a smaller saved Book retains the interface fit");
    capture_book(&mut lib, "offline-pc-window-book-small.png");
    press(&mut play, [restored[2] - 15., restored[1] + 9.]);
    frame(&mut play, &mut renderer, &walker, size, &mut now);
    assert_eq!(play.pc_windows.scrollbars(), [false; 2], "Reset returns to auto fit");
    capture_book(&mut lib, "offline-pc-window-book-restored.png");
    assert!(!crate::settings::window_layout(pc).is_empty());
    assert!(crate::settings::window_layout(!pc).is_empty());
    if !pc { return; }
    crate::settings::set_ui_mode(false).unwrap();
    capture_book(&mut lib, "offline-controller-window-book.png");
    crate::settings::set_ui_mode(true).unwrap();
    // the full pages themselves (`floats` has its own tests)
    crate::settings::set_client(crate::settings::client().stone_with(|s| s.popups = false));
}

/// The user's report (2026-12-23): Escape, Community, and the entry clicked was
/// not the one that opened. Each of Community's entries that opens a window or a
/// menu is clicked on the real menus of the disc, the pointer moved on to the row
/// below before the game's next frame: what opens is the entry clicked, and
/// Escape goes back to Community. A window the menu did not open (a guild's
/// invitation) closes to the world.
#[test]
#[ignore = "manual offline GPU interaction test: requires local disc"]
fn community_opens_what_was_clicked_and_escape_goes_back() {
    let (mut lib, source, _) = offline_assets();
    crate::settings::testing::reset(false);
    crate::hudlayout::testing_reset();
    crate::settings::set_ui_mode(true).unwrap();
    // the full pages themselves (`floats` has its own tests)
    crate::settings::set_client(crate::settings::client().stone_with(|s| s.popups = false));
    let size = (1600, 856);
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle_from_env());
    let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions::default())).unwrap();
    let (device, queue) = pollster::block_on(adapter.request_device(&render::packed::device_descriptor(&adapter))).unwrap();
    let mut renderer = render::Renderer::new(&device, &queue, render::TARGET_FORMAT);
    let mut play = fixture_play();
    play.session.conn = None;
    play.loading.wait = None;
    play.take_modules(None);
    play.attach_ui(&mut renderer, &device, &queue, render::TARGET_FORMAT, &lib);
    let scene = source.scene(&lib);
    let (walker, _, _) = source.walker(&mut lib, &scene).expect("offline world walker");
    let mut now = 1000i64;
    let row = |i: usize| {
        use crate::skin::menus::{SROW_STEP, SROW_Y};
        render::ui::window_from_frame(size, [100.0, SROW_Y + SROW_STEP * i as f32 + 12.0])
    };
    // the click, then the pointer on the row below before the frame that takes it
    fn click(p: &mut Play, r: &mut render::Renderer, w: &crate::walker::Walker, size: (u32, u32), now: &mut i64, at: [f32; 2], then: [f32; 2]) {
        std::thread::sleep(std::time::Duration::from_millis(260));
        p.spell_hover(Some(at), size);
        frame(p, r, w, size, now);
        assert!(p.point(crate::mouse::Click::Target(at[0] as f64, at[1] as f64), size, false));
        p.spell_hover(Some(then), size);
        for _ in 0..3 { frame(p, r, w, size, now); }
    }
    let entries = |p: &Play, menu: usize| p.start.as_ref().unwrap().menus.list[menu].entries.clone();
    fn focused(p: &Play) -> Vec<String> { p.start.as_ref().unwrap().menu.main.test_trail() }
    for _ in 0..2 { frame(&mut play, &mut renderer, &walker, size, &mut now); }
    play.open_start_menu(true);
    frame(&mut play, &mut renderer, &walker, size, &mut now);
    let root = play.start.as_ref().unwrap().menu.main.menu;
    let at = entries(&play, root).iter().position(|e| e.sub.is_some_and(|s| play.start.as_ref().unwrap().menus.list[s].x04 == 420)).expect("Community");
    let community = entries(&play, root)[at].sub.unwrap();
    play.open_start_menu(true);
    frame(&mut play, &mut renderer, &walker, size, &mut now);
    click(&mut play, &mut renderer, &walker, size, &mut now, row(at), row(at + 1));
    assert_eq!(focused(&play), ["Community"]);
    let mut seen = Vec::new();
    for (i, e) in entries(&play, community).iter().enumerate() {
        // the entries that are a menu, and Who (a window); the rest are commands
        if e.msg != 0 && e.msg != 0x0B03_0004 { continue; }
        click(&mut play, &mut renderer, &walker, size, &mut now, row(i), row(i + 1));
        let word = play.words.as_ref().unwrap().get(e.word, 0).to_string();
        if e.msg == 0 {
            assert_eq!(play.mode, 13);
            assert_eq!(focused(&play), ["Community", word.as_str()], "clicked {word}");
            play.start_key(crate::startmenu::keys::ESCAPE, true);
        } else {
            assert_eq!(play.mode, 35, "clicked {word}");
            play.who_key(crate::startmenu::keys::ESCAPE, true);
        }
        for _ in 0..3 { frame(&mut play, &mut renderer, &walker, size, &mut now); }
        assert_eq!((play.mode, focused(&play)), (13, vec!["Community".to_string()]), "Escape from {word}");
        seen.push(word);
    }
    eprintln!("Community: {seen:?} each opened as clicked");
    assert!(seen.len() >= 6, "{seen:?}");
    // out to the world, and an invitation waved away there
    for _ in 0..2 {
        play.start_key(crate::startmenu::keys::ESCAPE, true);
        for _ in 0..2 { frame(&mut play, &mut renderer, &walker, size, &mut now); }
    }
    assert_eq!(play.mode, 0);
    play.open_guild(20);
    for _ in 0..2 { frame(&mut play, &mut renderer, &walker, size, &mut now); }
    assert_eq!(play.mode, 20);
    play.close_guild_menu();
    for _ in 0..2 { frame(&mut play, &mut renderer, &walker, size, &mut now); }
    assert_eq!(play.mode, 0, "an invitation closes to the world, not to a menu");
    // the windows' own keys: each opens from play, turns into the next, and its
    // Escape and its own key again are the world
    for (n, mode) in [(0, 13), (1, 5), (2, 22), (3, 18), (5, 35), (0, 13)] {
        assert!(play.open_window(n), "{}", SHORTCUTS[n].1);
        for _ in 0..3 { frame(&mut play, &mut renderer, &walker, size, &mut now); }
        assert_eq!((play.mode, play.items.visible), (mode, n == 0), "{}", SHORTCUTS[n].1);
    }
    play.start_key(crate::startmenu::keys::ESCAPE, true);
    for _ in 0..3 { frame(&mut play, &mut renderer, &walker, size, &mut now); }
    assert_eq!((play.mode, play.items.visible), (0, false), "the inventory's Escape is the world");
    for n in [1, 2, 3, 5] {
        for up in [true, false] {
            assert!(play.open_window(n));
            for _ in 0..3 { frame(&mut play, &mut renderer, &walker, size, &mut now); }
            assert_eq!(play.mode != 0, up, "{}", SHORTCUTS[n].1);
        }
    }
    // a question up is never lost to one
    play.mode = 14;
    assert!(!play.open_window(0));
    play.mode = 0;
    crate::settings::testing::reset(false);
}
