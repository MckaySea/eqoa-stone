//! The Stone UI: what it adds to `pregame/client/mod.rs`, kept out of the official file.

use super::*;

impl Client {
    /// `SetActiveWindow(w)`: the windows hear it (295) at the next draw.
    /// `w` up over made-up servers and characters (a fixture's).
    #[cfg(test)]
    pub fn testing_up(&mut self, w: Wnd) {
        let shard = |name: &str, recommended, valid| ShardEntry { name: wide(name), recommended, valid, endpoint: 1 };
        self.shards = vec![shard("Castle Lightwolf", true, true), shard("Clw Community", false, true), shard("Test Server", false, false)];
        self.chars = [("Tarin", 1, 20), ("Vaelstor", 4, 60), ("Sorinthe", 9, 54), ("Brakka", 0, 12)]
            .into_iter()
            .enumerate()
            .map(|(i, (n, class, level))| CharRecord { name: n.into(), server_id: i as i64 + 1, model: create::tables::model_of(0, i as i32 % 2), class, race: 0, level, robe: -1, armor: [3; 6], ..Default::default() })
            .collect();
        self.state = 21;
        self.phase = 3;
        self.top = w;
        self.set_active(w);
    }
}
