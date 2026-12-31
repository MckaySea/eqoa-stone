//! The Stone UI: what it adds to `hudmenu.rs`, kept out of the official file.

use super::*;

/// Not a bar: the windows' own keys (`binds`' win_slot rows, `play::SHORTCUTS`).
pub const WINDOWS_BAR: usize = 20;

/// The ground of a slot's name over the bars, `half` as wide as its text either
/// side of (`x`, `y`), in the modern PC skin.
pub(super) fn tip(r: &mut dyn Raster, half: i32, x: i32, y: i32) {
    let h = r.point_size();
    r.skin(vi::ui::Skin::Tip, [x - half - 7, y - h / 2], [2 * half + 14, h], 1.0);
}

/// How long a slot come ready is lit.
pub(super) const READY_MS: i64 = 520;

impl Cooldowns {
    /// The abilities still locked out.
    pub fn locked(&self) -> Vec<i64> {
        self.on.iter().filter(|&(_, &(at, total))| total - (self.now - at) > 0).map(|(&id, _)| id).collect()
    }
}

/// The buttons by the bars: the lock as it is, a row's x, and that x clicked once.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BarButton {
    #[default]
    Open,
    Shut,
    Clear,
    Sure,
}

impl BarButton {
    const FIRST: u8 = 16;

    /// As `Skin::Slot` has it, the mouse on it or not.
    fn slot(self, over: bool) -> vi::ui::Skin {
        vi::ui::Skin::Slot(Self::FIRST + self as u8 * 2 + u8::from(over))
    }

    pub fn of(n: u8) -> Option<(BarButton, bool)> {
        let n = n.checked_sub(Self::FIRST)?;
        let b = *[BarButton::Open, BarButton::Shut, BarButton::Clear, BarButton::Sure].get(usize::from(n / 2))?;
        Some((b, n % 2 == 1))
    }
}

/// Their side, the room between them and the bars, and how far past a row's x the mouse
/// still has it.
const BUTTON: i32 = 14;
const BESIDE: i32 = 3;
const PAST: i32 = 4;

impl HudMenus {
    /// The mouse at `p` (the bars' own place): the row it is on, its end's x with it.
    pub fn over_bar(&mut self, p: Option<[f32; 2]>) {
        let reach = BESIDE + BUTTON + PAST;
        self.bar_over = p.and_then(|p| {
            let (x, y) = (p[0] as i32, p[1] as i32);
            self.bar_rows.iter().find(|(_, c)| x >= c[0] - reach && x < c[2] + reach && (c[1]..c[3]).contains(&y)).map(|r| r.0)
        });
    }

    /// The lock over the bars' last slot, clear of the corner that sizes them, and at the end
    /// of the row under the mouse the x that takes everything off it; where something else
    /// is, at the other end.
    pub(super) fn draw_bar_buttons(&mut self, r: &mut dyn Raster, locked: bool, room: Option<&Room>) {
        // a row's box, how wide its last slot is, and whether it holds anything
        let mut rows: BTreeMap<usize, ([i32; 4], i32, bool)> = BTreeMap::new();
        for &(menu, n, c) in &self.stacked_hits {
            let Some(slot) = Self::slot_of(menu, n) else { continue };
            let held = self.pc_entry(menu, n).is_some_and(|e| e.msg != 0);
            let row = rows.entry((slot / 10) as usize).or_insert((c, c[2] - c[0], false));
            row.0 = [row.0[0].min(c[0]), row.0[1].min(c[1]), row.0[2].max(c[2]), row.0[3].max(c[3])];
            row.2 |= held;
        }
        self.bar_rows = rows.iter().map(|(&n, r)| (n, r.0)).collect();
        let Some(&(top, cell, _)) = rows.values().min_by_key(|r| r.0[1]) else { return };
        let square = |[x, y]: [i32; 2]| [x, y, x + BUTTON, y + BUTTON];
        let free = |c: &[i32; 4]| room.is_none_or(|room| room.free(*c));
        let first = |spots: &[[i32; 4]]| spots.iter().copied().find(&free).unwrap_or(spots[0]);
        let middle = |c: [i32; 4]| (c[1] + c[3] - BUTTON) / 2;
        let over = top[1] - BUTTON - 2;
        let lock = first(&[square([top[2] - cell + 1, over]), square([top[0] + 1, over]), square([top[2] + BESIDE, over]), square([top[0] - BESIDE - BUTTON, over])]);
        r.skin(if locked { BarButton::Shut } else { BarButton::Open }.slot(self.lock_hover), [lock[0], lock[1]], [BUTTON; 2], 1.0);
        self.lock_hit = Some(lock);
        if locked {
            return;
        }
        for (&bar, &(c, _, held)) in &rows {
            let asked = self.clear_asked == Some(bar);
            if !held || !(asked || self.clear_all || self.bar_over == Some(bar)) {
                continue;
            }
            let at = first(&[square([c[2] + BESIDE, middle(c)]), square([c[0] - BESIDE - BUTTON, middle(c)])]);
            r.skin(if asked { BarButton::Sure } else { BarButton::Clear }.slot(self.clear_hover == Some(bar)), [at[0], at[1]], [BUTTON; 2], 1.0);
            self.clear_hits.push((bar, at));
        }
    }

    /// What the button under the mouse says, and where it is (the bars' own place).
    pub fn bar_button_said(&self, locked: bool) -> Option<([i32; 4], String, &'static str)> {
        if let Some(c) = self.lock_hit.filter(|_| self.lock_hover) {
            return Some(if locked {
                (c, "Hotbars Locked".into(), "Nothing on them moves or comes off. You can still add an ability. Click to unlock.")
            } else {
                (c, "Hotbars Unlocked".into(), "Drag an ability to move it, or off the bars to take it off. Click to lock them.")
            });
        }
        let (bar, c) = self.clear_hits.iter().find(|h| Some(h.0) == self.clear_hover).copied()?;
        Some((c, format!("Clear Bar {}", bar + 1), if self.clear_asked == Some(bar) { "Click again to take everything off this bar." } else { "Takes everything off this bar. It asks first." }))
    }

    /// The abilities whose lockout ended since the last frame noted, for their
    /// slots' flash (Spell Slot Cues).
    pub(super) fn came_ready(&mut self) {
        let now = self.cooldowns.now;
        self.ready.retain(|_, &mut t| (0..READY_MS).contains(&(now - t)));
        let locked: Vec<i64> = self.cooldowns.locked();
        if crate::settings::client().spell_cues {
            for id in self.was_locked.iter().filter(|id| !locked.contains(id)) {
                self.ready.insert(*id, now);
            }
        }
        self.was_locked = locked;
    }

    /// The item quick slot at frame point `p` (the bars' own place): the game's
    /// four from 0, the second bar's after them.
    pub fn item_slot_at(&self, p: [f32; 2]) -> Option<i32> {
        match self.utility_at(p)? {
            (ITEMS, n) => Some(n),
            (SECOND_ITEMS, n) => Some(crate::itemquickbar::SLOTS as i32 + n),
            _ => None,
        }
    }

    /// The weapon set at frame point `p` (the Equipment Switch's own place); the one
    /// after them is bare hands.
    pub fn set_at(&self, p: [f32; 2]) -> Option<usize> {
        let (x, y) = (p[0] as i32, p[1] as i32);
        let (_, n, _) = self.equipment_hits.iter().find(|(_, _, c)| (c[0]..c[2]).contains(&x) && (c[1]..c[3]).contains(&y))?;
        usize::try_from(*n).ok()
    }
}
