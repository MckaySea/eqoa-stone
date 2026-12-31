//! The modern PC HUD skin: the PC interface's own layer, in this folder. The
//! other files carry only these hook lines (each marked `skin`):
//!
//! - `main.rs`: `mod skin;`
//! - `hud.rs` `Hud::draw`: `skin::player`, `skin::group`, `skin::pet` and
//!   `skin::target` replace the stock PC unit frames when they return true;
//!   the stock draw runs unchanged otherwise (Controller interface, or no
//!   disc font/white texture). `Hud::note` is `pub(crate)` for their picks
//!   and `HudState::self_name`, `self_health` and `self_max_hp` carry the
//!   player's name and its stat channel's health numbers. `Hud::fx_point` and
//!   `Hud::fx_named` are `pub(crate)` so the PC party buff strip names its
//!   icons on hover through the HUD's member-effect tooltip.
//! - `play.rs` `draw_hud`'s `HudState`: the three fields set from the player.
//! - `hudlayout.rs` `pc_offset`: `Piece::Effects` (the buff rows) drawn
//!   65 frame pixels right of its stock place, clear of the unit frame, and
//!   `Piece::Target` 150 frame pixels further right, clear of the buff rows.
//! - `buffwnd.rs` `layout`: in the PC interface the player's buff rows use
//!   0.8 scale, eight to a row, so they stay between the unit frame and the
//!   target box.
//! - `viewer.rs` shot loop (its stepping loop and the shot block):
//!   `Play::pointer_view` set as the window's frame sets it, so an offline
//!   fixture can show the hover card, and the pointer's frame point handed to
//!   `Hud::member_fx_hover` as a mouse move does, so it can show a party buff
//!   icon's tooltip.
//! - `play.rs` `Play::hud`: `skin::world` draws the
//!   target brackets and hover card over the HUD.
//! - `play.rs` `Play::point`: `skin::click` toggles a party member's buff
//!   strip when its "+N" or "-" cell is clicked (`skin::unit`).
//! - `play.rs` `spell_hover`: the pointer over the start menu's rows
//!   (`StartMenu::hover`), the inventory (`ItemMenu::hover`) and the ability
//!   page (`SpellBook::hover`).
//! - `play.rs` `play_tables`, `map/mod.rs` and `pregame/host.rs`: the UI font
//!   is `skin::font::faces`' (`UiAssets::add_font`, by the theme; rasterized at
//!   3 texels a frame pixel on the disc font's 21-pixel line) instead of the disc's bitmap
//!   `ArialUI`; the disc font stays the fallback.
//! - `render/ui.rs` `Ui::add_font_dense` (a new method beside `add_font`):
//!   adds a font atlas rasterized above its displayed size.
//! - `startmenu.rs`: `MainMenu`'s `pc_skin`, `hover` and `pc_wheel` fields
//!   and methods; its `draw_self` and `StartMenu::draw` draw the modern PC
//!   menu skin (`skin::menus`) when the dense font is loaded, and the
//!   Controller interface and Bags grid keep the stock art; `point` uses the
//!   modern row geometry once drawn. The wheel scrolls the list shown
//!   (`pc_wheel`), never the selection.
//! - `itemmenu.rs`: `ItemMenu`'s `pc_skin`, hover/detail fields; `draw`
//!   calls `draw_pc` (`skin::menus`) for the PC inventory, its action menus
//!   and its quick-slot/weapon-set chooser; `point` opens an item's action
//!   menu on one click; `wheel` scrolls the inspect pane or the item list
//!   (the selection stays); the item tabs' `items`/`hits` follow the modern
//!   rows.
//! - `spellbook.rs`: `SpellBook`'s `pc_skin`, pointer and detail fields;
//!   `draw` calls `skin::book::draw` for the PC ability page (its `hits`
//!   follow the modern rows, tabs, slots and detail box); `point` opens the
//!   action menu on one click; `wheel` scrolls the list, detail pane or
//!   slots; `hover` selects the row under the pointer.
//! - `wndlist.rs`: `MiniMenu::labels` for the modern action menu, and
//!   `WndMenu::key` placing an item action menu beside its row.
//! - `viewer.rs` wheel routing: `Play::book_wheel` before the chat box, so
//!   the inventory's inspect pane, the start menu's list and the ability
//!   page's list take the wheel over a hidden chat pane (live and scripted).
//!
//! - `vi::ui`'s `Raster::skin`/`skinned` (both off by default) and `UiRaster`'s
//!   `modern` flag: every other window's stone art, glyphs and ink drawn as
//!   `skin::window` has them; `play.rs` `draw_hud` turns it on round the window
//!   layer in the PC interface.
//!
//! - `stone`: the Stone theme, the default: every shape the skin draws goes
//!   through `shape::drawn`, which makes it of the disc's art there.

pub mod barbuttons;
pub mod book;
pub mod finder;
pub mod font;
pub mod hand;
pub mod menus;
pub mod paint;
pub mod rolls;
pub mod shape;
pub mod stone;
mod unit;
pub mod window;
mod world;

pub(crate) use unit::{class_emblem, crest as unit_crest};
pub use unit::{click, group, pet, pet_orders, player, target};
#[cfg(test)]
pub use unit::expand_party_buffs;
pub use world::world;

/// The compass, a piece of its own (`hudlayout::Piece::Compass`): where the player put it;
/// till then on the minimap's corner, or with no minimap in the player's frame, which draws
/// it (`unit::player`).
pub fn compass(hud: &mut crate::hud::Hud, r: &mut crate::ui::UiRaster, s: &crate::hud::HudState) {
    if !crate::settings::pc_mode() || unit::compass_in_frame(s) {
        return;
    }
    let Some((_, white, _)) = paint::fonts(r) else { return };
    let f = crate::map::mini::FRAME;
    // the corner toward the middle; in a narrow window the target box is
    // there, and it takes the other
    let x = if r.ui.side() >= 60.0 { f[0] + 5 } else { f[2] - 5 };
    crate::hudlayout::compass_rides(unit::compass_on_map(s).then_some([x as f32, f[1] as f32 + 5.0]));
    let was = (r.ui.anchor, r.ui.vertical);
    (r.ui.anchor, r.ui.vertical) = (render::ui::Anchor::Left, render::ui::Vertical::Top);
    unit::compass(hud, r, s, white, true);
    (r.ui.anchor, r.ui.vertical) = was;
}

#[cfg(test)]
mod tests {
    use super::paint;
    use super::unit::{con_color, exp_label, hover_right, party_buff_cell, party_buff_rows, party_buff_slots, party_buff_time, party_card_h, party_card_h_rows, party_tops, target_fx_cells, target_fx_time, value_label};
    use super::world::bracket_rect;
    use glam::Mat4;

    /// The target's face as the game's box has it (`Hud::draw_target`'s icons): 0 and 1
    /// attack, 2 and 3 do not, 4 to 6 are friends. (The frame had them the wrong way
    /// round: what attacks in a friend's green.)
    #[test]
    fn the_targets_colour_is_its_faces() {
        for f in [0, 1] {
            assert_eq!(con_color(Some(f)), paint::FOE);
        }
        for f in [2, 3] {
            assert_eq!(con_color(Some(f)), paint::WHITE);
        }
        for f in 4..=6 {
            assert_eq!(con_color(Some(f)), paint::FRIEND);
        }
        assert_eq!(con_color(None), paint::GOLD);
    }

    /// What is on the target stands in rows of eight under its frame, no wider than
    /// it, none over another, and each is timed to the second while it matters.
    #[test]
    fn the_targets_effects_stand_in_rows_under_its_frame() {
        let frame = [20.0, 348.0, 194.0, super::unit::TARGET_H];
        assert!(target_fx_cells(frame, 0, false).is_empty());
        for n in 1..=13 {
            let c = target_fx_cells(frame, n, false);
            assert!(target_fx_cells(frame, n, true).iter().all(|k| k[1] + k[3] <= frame[1] - 2.0), "{n}: over it at the screen's foot");
            assert_eq!(c.len(), n);
            for (i, k) in c.iter().enumerate() {
                assert!(k[1] >= frame[1] + frame[3] + 2.0, "{n}: {k:?}");
                assert!(k[0] >= frame[0] && k[0] + k[2] <= frame[0] + frame[2] + 0.01, "{n}: {k:?}");
                assert!(c[..i].iter().all(|o| k[0] > o[0] + o[2] + 1.0 || k[1] > o[1] + o[3] + 1.0), "{n}: apart");
            }
            assert_eq!(c.iter().filter(|k| k[1] == c[0][1]).count(), n.min(8), "{n}: eight to a row");
        }
        let t = |ms| target_fx_time(ms, true).unwrap_or_default();
        assert_eq!([t(4_200), t(59_000), t(59_500), t(92_000), t(599_000), t(720_000), t(7_200_000)], ["5s", "59s", "1:00", "1:32", "9:59", "12m", "2h"].map(String::from));
        assert_eq!((target_fx_time(net::buffs::NO_END, true), target_fx_time(9_000, false)), (None, None), "no end, or Buff Timers off");
    }

    /// The bar readings show the actual numbers and the whole percent, kept
    /// inside the bar's range, and the experience label stays within 0 and
    /// 100 percent (a NaN reading draws as zero).
    #[test]
    fn bar_labels_carry_the_numbers_and_stay_in_range() {
        assert_eq!(value_label(750, 1000), "750 / 1000  75%");
        assert_eq!(value_label(0, 1000), "0 / 1000  0%");
        assert_eq!(value_label(1, 3), "1 / 3  33%");
        assert_eq!(value_label(2000, 1000), "1000 / 1000  100%");
        assert_eq!(value_label(-5, 1000), "0 / 1000  0%");
        assert_eq!(value_label(5, 0), "0 / 0");
        assert_eq!(exp_label(0.457), "XP 45.7%");
        assert_eq!(exp_label(0.0), "XP 0.0%");
        assert_eq!(exp_label(1.5), "XP 100.0%");
        assert_eq!(exp_label(f32::NAN), "XP 0.0%");
    }

    /// The hover card's right label carries the level before the distance,
    /// and just the distance when the server gave no level.
    #[test]
    fn hover_right_shows_the_level_and_distance() {
        assert_eq!(hover_right(11, 1.4), "Lv 11  1m");
        assert_eq!(hover_right(0, 26.6), "27m");
    }

    /// A party card grows for its buff strip, and five cards with a full
    /// strip each still end above the chat box's top (frame y 331) from the
    /// stock group origin (93). A card without buffs keeps the short header.
    #[test]
    fn party_cards_grow_for_buffs_and_five_buffed_members_clear_the_chat() {
        assert_eq!(party_card_h(false), 26.0);
        assert_eq!(party_card_h(true), 43.0);
        let top = 93.0;
        let bare = party_tops(top, [(0, false); 5]);
        assert_eq!(bare, [93.0, 122.0, 151.0, 180.0, 209.0]);
        assert!(209.0 + party_card_h(false) < 331.0);
        let full = party_tops(top, [(16, false); 5]);
        let bottom = full[4] + party_card_h(true);
        assert_eq!(bottom, 320.0);
        assert!(bottom <= 331.0, "five buffed cards stay clear of the chat box: bottom {bottom}");
        let mixed = party_tops(top, [(0, false), (3, false)]);
        assert_eq!(mixed, [93.0, 93.0 + 26.0 + 3.0], "a buffed member moves the next card down by the strip");
    }

    /// The buff strip fits ten 15-pixel cells inside the 174-pixel card with
    /// a pixel between them, and past ten effects it shows nine icons and a
    /// "+N" cell for the rest; each cell stays inside a buffed card's height.
    /// Expanded, the strip shows every effect in further rows of ten (a
    /// "-" toggle after the last icon), so the card grows by 16 pixels a row
    /// and pushes the next member down.
    #[test]
    fn party_buff_strip_fits_the_card_and_counts_the_overflow() {
        assert_eq!(party_buff_slots(0, false), (0, 0));
        assert_eq!(party_buff_slots(3, false), (3, 0));
        assert_eq!(party_buff_slots(10, false), (10, 0));
        assert_eq!(party_buff_slots(11, false), (9, 2));
        assert_eq!(party_buff_slots(16, false), (9, 7));
        assert_eq!(party_buff_slots(11, true), (11, 0), "expanded shows every icon");
        assert_eq!(party_buff_rows(0, false), 0);
        assert_eq!(party_buff_rows(11, false), 1);
        assert_eq!(party_buff_rows(11, true), 2, "eleven icons and the toggle wrap to a second row");
        assert_eq!(party_buff_rows(19, true), 2, "nineteen icons and the toggle still fit two rows");
        assert_eq!(party_buff_rows(20, true), 3, "twenty icons and the toggle take three rows");
        assert_eq!(party_card_h_rows(0), 26.0);
        assert_eq!(party_card_h_rows(1), 43.0);
        assert_eq!(party_card_h_rows(2), 59.0);
        assert_eq!(party_card_h_rows(3), 75.0);
        let (x, y) = (20.0, 93.0);
        let mut prev_right = f32::MIN;
        for i in 0..10 {
            let c = party_buff_cell(x, y, i);
            assert_eq!([c[2], c[3]], [15.0, 15.0]);
            assert!(c[0] >= x + 6.0 && c[0] + c[2] <= x + 174.0 - 6.0, "cell {i} in the card: {c:?}");
            assert!(c[1] >= y + 24.4 && c[1] + c[3] <= y + 40.0, "cell {i} in the buffed card: {c:?}");
            assert!(c[0] >= prev_right + 1.0, "cell {i} leaves a pixel after the last: {c:?}");
            prev_right = c[0] + c[2];
        }
        // expanded: the eleven icons and their toggle cell sit in two rows
        // inside the 59-pixel card, and the next member starts below it
        let h = party_card_h_rows(2);
        for i in 0..=11 {
            let c = party_buff_cell(x, y, i);
            assert!(c[1] + c[3] <= y + h - 3.0, "expanded cell {i} inside the card: {c:?}");
            if i == 11 {
                assert_eq!(c[0], x + 6.0 + 16.0, "the toggle wraps onto the second row after the eleventh icon: {c:?}");
                assert!(c[1] >= y + 40.0, "the toggle is on the second row: {c:?}");
            }
        }
        let stack = party_tops(93.0, [(11, true), (2, false)]);
        assert_eq!(stack, [93.0, 93.0 + 59.0 + 3.0], "an expanded strip pushes the next card down");
    }

    /// Clicking a member's "+N" cell toggles that member's expanded strip
    /// (the cell last drawn for it), a click beside the cells hits nothing,
    /// and the state is per member.
    #[test]
    fn clicking_a_party_buff_toggle_expands_and_folds_that_member() {
        use super::unit::{test_clear_party, test_party_expanded, test_set_party};
        test_clear_party();
        test_set_party(&[], &[(7, [20.0, 120.0, 35.0, 135.0]), (9, [36.0, 120.0, 51.0, 135.0])]);
        assert!(!super::click([100.0, 300.0]), "nowhere near a toggle cell");
        assert!(super::click([25.0, 125.0]), "the first member's +N cell");
        assert_eq!(test_party_expanded(), vec![7]);
        assert!(super::click([45.0, 130.0]), "the second member's cell");
        assert_eq!(test_party_expanded(), vec![7, 9]);
        assert!(super::click([25.0, 125.0]), "clicking the expanded cell again folds it");
        assert_eq!(test_party_expanded(), vec![9]);
        test_clear_party();
    }

    /// Buff Timers put each effect's time left on its party icon as the buff
    /// window does ("45s", "2m", "2h"), never for an effect with no end or
    /// when the setting is off.
    #[test]
    fn party_buff_timers_show_only_when_enabled_and_an_end_exists() {
        assert_eq!(party_buff_time(45_000, true).as_deref(), Some("45s"));
        assert_eq!(party_buff_time(120_000, true).as_deref(), Some("2m"));
        assert_eq!(party_buff_time(7_200_000, true).as_deref(), Some("2h"));
        assert_eq!(party_buff_time(net::buffs::NO_END, true), None);
        assert_eq!(party_buff_time(45_000, false), None);
    }

    /// The brackets surround the creature's projected upright: feet at the
    /// bottom, 2.3 units up at the top, centred where it projects. The
    /// control: one behind the camera's near plane has none.
    #[test]
    fn brackets_surround_a_creature_on_screen() {
        let size = (640, 448);
        // clip = (x, y, z, -z): w is the distance in front of the camera
        let view = Mat4::from_cols(glam::Vec4::new(1.0, 0.0, 0.0, 0.0), glam::Vec4::new(0.0, 1.0, 0.0, 0.0), glam::Vec4::new(0.0, 0.0, 1.0, -1.0), glam::Vec4::W);
        let r = bracket_rect(view, size, [0.0, 0.0, -10.0]).expect("in front of the camera");
        assert!(((r[0] + r[2]) * 0.5 - 320.0).abs() < 0.01, "{r:?}");
        assert!(r[1] < r[3] && (r[2] - r[0]) >= 16.0);
        let side = bracket_rect(view, size, [4.0, 0.0, -10.0]).expect("in front");
        assert!((side[0] + side[2]) * 0.5 > 400.0, "{side:?}");
        assert!(bracket_rect(view, size, [0.0, 0.0, 10.0]).is_none(), "behind the camera, no brackets");
    }

    /// The skin font keeps the disc font's 21-pixel line (the stock windows
    /// measure against it), is rasterized at 3 texels a frame pixel, and
    /// covers printable ASCII and Latin-1 with white ink.
    #[test]
    fn the_skin_font_is_dense_white_ink_at_the_disc_line_height() {
        let r = super::font::raster().expect("embedded Inter Regular parses");
        assert_eq!(r.width, 2048);
        assert_eq!(r.atlas.len(), (r.width * r.height * 4) as usize);
        for c in ['A', 'z', '0', '?', ' ', 'é', 'É'] {
            let (w, uv) = r.glyphs.get(&(c as u16)).unwrap_or_else(|| panic!("glyph {c:?}"));
            assert!(*w > 0, "{c:?} has an advance");
            let texels = (uv[3] - uv[1]) * r.height as f32;
            assert!((texels - (super::font::HEIGHT * super::font::DENSITY) as f32).abs() < 0.5, "{c:?} fills {texels} texels");
        }
        let (narrow, _) = r.glyphs[&(b'i' as u16)];
        let (wide, _) = r.glyphs[&(b'W' as u16)];
        assert!(narrow < wide, "i {narrow} narrower than W {wide}");
        let mut inked = 0;
        for px in r.atlas.chunks_exact(4) {
            if px[3] > 0 {
                assert_eq!(&px[..3], &[255, 255, 255]);
                inked += 1;
            }
        }
        assert!(inked > 10_000, "the atlas holds glyph ink: {inked}");
    }

    /// The Stone theme's words are larger in the same line, every figure as tall
    /// as the next (the family's own hang below the line), and nothing is cut.
    #[test]
    fn the_stone_font_is_whole_in_its_cells() {
        let r = super::font::carved_raster().expect("the font parses");
        let ink = |c: char| {
            let (_, uv) = r.glyphs[&(c as u16)];
            let [x0, y0, x1, y1] = [uv[0] * r.width as f32, uv[1] * r.height as f32, uv[2] * r.width as f32, uv[3] * r.height as f32].map(|v| v.round() as usize);
            let rows: Vec<usize> = (y0..y1).filter(|&y| (x0..x1).any(|x| r.atlas[(y * r.width as usize + x) * 4 + 3] > 127)).map(|y| y - y0).collect();
            (rows[0], rows[rows.len() - 1])
        };
        let (top, foot) = ink('0');
        for c in '1'..='9' {
            let (t, f) = ink(c);
            assert!(t.abs_diff(top) <= 1 && f.abs_diff(foot) <= 1, "{c}: {t}..{f}, 0 is {top}..{foot}");
        }
        let cell = (super::font::HEIGHT * super::font::DENSITY) as usize;
        for c in ['g', 'j', 'É', 'Å', '|', 'W'] {
            let (t, f) = ink(c);
            assert!(t >= 2 && f < cell, "{c}: {t}..{f} of {cell}");
        }
    }

    /// Glyphs sit inside the atlas rows with a clear texel border, so the
    /// sharp filter's mix past a glyph's edge takes no neighbour's ink.
    #[test]
    fn the_skin_font_glyph_cells_have_clear_borders() {
        let r = super::font::raster().expect("font parses");
        let at = |x: u32, y: u32| r.atlas[((y * r.width + x) * 4 + 3) as usize];
        for (code, &(_, uv)) in &r.glyphs {
            let x0 = (uv[0] * r.width as f32).round() as u32;
            let y0 = (uv[1] * r.height as f32).round() as u32;
            let x1 = (uv[2] * r.width as f32).round() as u32;
            let y1 = (uv[3] * r.height as f32).round() as u32;
            assert!(x0 >= 1 && y0 >= 1 && x1 < r.width && y1 < r.height, "glyph {code:#x} inside the atlas");
            assert!((x0 - 1..=x1).all(|x| at(x, y0 - 1) == 0 && at(x, y1) == 0), "glyph {code:#x} top/bottom border");
            assert!((y0 - 1..=y1).all(|y| at(x0 - 1, y) == 0 && at(x1, y) == 0), "glyph {code:#x} side border");
        }
    }
}
