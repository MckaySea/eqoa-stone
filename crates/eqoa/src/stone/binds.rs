//! The Stone UI: what it adds to `binds.rs`, kept out of the official file.

use super::*;

/// The PC interface's keys for the windows in play, until they are moved.
pub(super) const PC_WINDOWS: [(&str, &str); 12] = [("win_slot1", "b"), ("win_slot8", "c"), ("win_slot2", "i"), ("win_slot3", "j"), ("win_slot4", "o"), ("win_slot6", "l"), ("win_slot7", "k"), ("win_slot9", "p"), ("win_slot10", "shift+c"), ("win_slot11", "shift+f"), ("win_slot12", "shift+x"), ("win_slot13", "shift+t")];

/// What a key on a window's row does (`play::SHORTCUTS`).
pub(super) const WINDOW_HELP: &str = "Opens the window straight from play, and closes it. In the PC interface B, C, I, J, O, L, K and P do unless moved, and with Ctrl always: Inventory, Character, Abilities, Quests, Buddy List, Who, Group Search, Auction House. Guild is Ctrl+G, Class Mastery Shift+C, Factions Shift+F, Experience Shift+X and Crafting Shift+T.";
