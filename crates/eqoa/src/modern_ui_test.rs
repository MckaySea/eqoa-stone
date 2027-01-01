//! The PC interface's additions (`extras`, `chatlook`, `hudlayout`'s handles),
//! drawn over the world at the size of a desktop's screen, for the eye. Manual,
//! as `offline_hud_test`'s fixtures; `EQOA_ONLY=<name>` takes one.

use super::*;

use crate::extras::{marks, temper::Temper, toast::Kind};

const SIZE: (u32, u32) = (2560, 1369);

fn thing(name: &str, value: i64, wear: i64, quantity: i64, level: i64, icon: i64) -> net::dump::NetItem {
    net::dump::NetItem { quantity, equip_slot: -1, quick_slot: -1, cur_hp: 90, item: net::dump::Item { id: name.len() as i64 * 31 + value, name: name.into(), value, wear_slot: wear, level_req: level, max_stack: 20, max_hp: 100, icon, icon2: icon, class_mask: -1, race_mask: -1, desc: "A keepsake of a long road.".into(), ..Default::default() }, ..Default::default() }
}

fn pack() -> Vec<net::dump::NetItem> {
    // icons the disc's own abilities have, so that each has a picture
    let icon = |i: usize| FIXTURE_SPELLS[i % FIXTURE_SPELLS.len()].2;
    [("Runed Bastard Sword", 5200, 12, 1, 30), ("Cracked Gnoll Fang", 12, 0, 14, 0), ("Traveler's Cloak", 340, 9, 1, 12), ("Rusty Dagger", 8, 12, 1, 1), ("Bone Chips", 2, 0, 20, 0),
        ("Bracer of the Tides", 2750, 7, 1, 28), ("Healing Potion", 60, 0, 6, 5), ("Tattered Map", 15, 0, 1, 0), ("Oak Short Bow", 890, 14, 1, 20), ("Snake Scales", 4, 0, 18, 0), ("Silver Ring", 410, 5, 1, 10), ("Loaf of Bread", 1, 0, 12, 0)]
        .into_iter().enumerate().map(|(i, (n, v, w, q, l))| net::dump::NetItem { inv_index: i as u32 + 1, ..thing(n, v, w, q, l, icon(i)) }).collect()
}

fn build() -> Play {
    let mut p = fixture_play();
    p.dump.player.name = "Tarin".into();
    p.session.conn = None;
    p.loading.wait = None;
    p.entities.slots[1].as_mut().unwrap().creature.as_mut().unwrap().name = "Gnoll Scout".into();
    let actor = |id, name: &str, hp| net::entity::Entity { id, kind: net::entity::TYPE_CREATURE, p19: hp, creature: Some(net::entity::Creature { name: name.into(), p256: 2, ..Default::default() }), ..Default::default() };
    p.entities.slots[2] = Some(actor(0x300, "Vaelstor", 240));
    p.entities.slots[3] = Some(actor(0x301, "Sorinthe", 150));
    p.entities.slots[4] = Some(actor(0x400, "Feral Spirit", 200));
    for (slot, class, level) in [(2, 9, 52), (3, 13, 48)] {
        let c = p.entities.slots[slot].as_mut().unwrap().creature.as_mut().unwrap();
        (c.class, c.level) = (class, level);
    }
    p.pet_id = 0x400;
    p.pet_name = "Feral Spirit".into();
    let m = |id: u32, name: &str, hp: u8| crate::group::Member { id, name: name.into(), active: true, hp_known: 1, hp, ..Default::default() };
    p.group.in_group = true;
    p.group.members = vec![m(0x100, "Tarin", 191), m(0x300, "Vaelstor", 240), m(0x301, "Sorinthe", 150)];
    p.chat_pending.clear();
    for (s, c) in [
        ("Halvor shouts: Yes", [0.25, 1.0, 0.25, 1.0]),
        ("Mirelda shouts: its very good for what it is for sure, and I would run it again tomorrow", [0.25, 1.0, 0.25, 1.0]),
        ("Vaelstor: ready when you are", [1.0; 4]),
        ("Sorinthe tells the group: pulling two, heal me at half", [0.502, 0.502, 1.0, 1.0]),
        ("Edrulian tells the guild: anyone for Permafrost tonight?", [0.25, 1.0, 0.8, 1.0]),
        ("You hit Gnoll Scout for 24 damage.", [1.0; 4]),
        ("You receive 14 tunar.", [1.0; 4]),
        ("Isolde tells you, 'got room for one more?'", [1.0, 0.498, 1.0, 1.0]),
        ("Thornwick shouts: LFG 35 cleric", [0.25, 1.0, 0.25, 1.0]),
    ] {
        p.add_chat(s.into(), c);
    }
    let goal = |t: &str, have, need| net::session::QuestGoal { text: t.into(), have, need };
    p.session.quest_progress = vec![
        net::session::TrackedQuest { name: "Froglok Scalps".into(), goals: vec![goal("Froglok Scalp", 1, 4)], ability: false },
        net::session::TrackedQuest { name: "Specialization".into(), goals: vec![goal("Bag of seeds", 3, 3), goal("Speak with Kellina", 0, 0)], ability: true },
    ];
    p.dump.inventory.items = pack();
    p.dump.player.p34 = 4210;
    p
}

fn take(lib: &mut esf::Library, src: &crate::viewer::Source, out: &std::path::Path, name: &str, ms: u32, p: Play) {
    if std::env::var("EQOA_ONLY").is_ok_and(|o| !name.contains(&o)) {
        return;
    }
    let script = crate::viewer::Script { ms: ms as _, controls: Default::default() };
    crate::viewer::shot_with(lib, src, None, Some(script), SIZE, out.join(format!("ui-{name}.png")).to_str().unwrap(), Some(p)).expect("capture");
}

#[test]
#[ignore = "manual offline GPU fixture: requires local disc and output directory"]
fn offline_modern_ui_png() {
    let (mut lib, src, out) = offline_assets();
    crate::settings::testing::reset(false);
    crate::settings::set_ui_mode(true).unwrap();
    let icons = item_icons(&lib);
    let mut shot = |name: &str, ms: u32, p: Play| take(&mut lib, &src, &out, name, ms, p);
    // the HUD as it is played: the unit frames' column, the chat's tabs
    shot("hud", 1500, build());
    // the Icon Bar with the mouse on one, a window of another up
    let mut p = build();
    up(&mut p, &Win::Bags);
    p.extras.pointer = Some([680.0, 429.0]);
    shot("icons", 1500, p);
    // the flat theme, its own faces and shapes
    let stone = crate::settings::client();
    crate::settings::set_client(stone.clone().stone_with(|s| s.theme = crate::skin::stone::Theme::Slate));
    shot("slate", 1500, build());
    crate::settings::set_client(stone);
    // the handles: the pointer on the minimap's place and on the chat
    for (name, at) in [("handles-chat", [-40.0, 400.0]), ("handles-pet", [30.0, 78.0])] {
        let mut p = build();
        p.extras.pointer = Some(at);
        shot(name, 1500, p);
    }
    // what the player has on the target, timed: a few with the mouse on one, then as
    // many as there can be with the Target of Target under them
    let harms = |p: &mut Play, n: usize| {
        let fx = [("Clashing Verses", 3, 92_000), ("Root", 5, 26_000), ("Unstable Mixture", 0, 5_400), ("Fire Bolt", 7, 640_000), ("Nimble Strike", 1, 48_000), ("Chant of Battle", 2, net::buffs::NO_END)];
        let on = (0..n).map(|k| {
            let (name, icon, left_ms) = fx[k % fx.len()];
            net::session::NpcDebuff { icon: FIXTURE_SPELLS[icon].2 as u32, whose: u8::from(k == 3), left_ms, name: name.into() }
        });
        p.session.npc_debuffs = vec![(p.target, on.collect())];
        p.session.npc_debuffs_at = p.session.now();
        p.session.buffs_offer = true;
        p.session.buffs = [("Minor Healing", 4, 95_000), ("Excite", 6, 1_700_000), ("Chant of Battle", 2, 41_000)].map(|(name, icon, left_ms)| net::buffs::Line { whose: net::buffs::ON_PLAYER, removable: true, id: icon as u32 + 1, icon: FIXTURE_SPELLS[icon].2 as u32, left_ms, name: name.into(), stacks: 0 }).to_vec();
        p.session.buffs_at = p.session.now();
    };
    let kept = crate::settings::client();
    for (name, theme, n) in [("harms", kept.theme, 5), ("harms-ally", kept.theme, 3), ("harms-most", kept.theme, 12), ("harms-slate", crate::skin::stone::Theme::Slate, 5)] {
        crate::settings::set_client(crate::settings::ClientOptions { target_of_target_bar: n == 12, ..kept.clone() }.stone_with(|s| s.theme = theme));
        let mut p = build();
        harms(&mut p, n);
        p.pointer = (name != "harms-most").then_some((1640.0, 195.0));
        if name == "harms-ally" {
            assert!(p.pick_ally(0x301));
        }
        if n == 12 {
            let (at, world) = (p.target, p.player.world as u8);
            p.entities.slots[1].as_mut().unwrap().creature.as_mut().unwrap().target = 0x100;
            let mut king = vec![11, 1, 0, 0, 0];
            king.extend_from_slice(&at.to_le_bytes());
            king.extend_from_slice(&[world, 9]);
            p.cutscene.message(&king, 0);
        }
        shot(name, 1500, p);
    }
    crate::settings::set_client(kept);
    // a teammate picked for the heals, the enemy the target
    let mut p = build();
    assert!(p.pick_ally(0x301));
    p.add_chat("Sorinthe: thanks".into(), [1.0; 4]);
    shot("ally", 1500, p);
    let mut p = build();
    p.stats.stat[7] = 160;
    p.notice_item(&thing("Runed Bastard Sword", 1, 12, 1, 30, FIXTURE_SPELLS[1].2), "Looted");
    p.notice_item(&thing("Bone Chips", 1, 0, 4, 0, FIXTURE_SPELLS[4].2), "Looted");
    p.notice(Kind::Level, "Level up", "You are now level 36");
    p.notice(Kind::Mail, "Mail", "You have new mail");
    p.notice(Kind::Quest, "New quest", "Froglok Scalps");
    shot("notices", 900, p);
    // a mastery point and training points, among them
    for look in [crate::skin::stone::Theme::Stone, crate::skin::stone::Theme::Slate] {
        let kept = crate::settings::client();
        crate::settings::set_client(kept.clone().stone_with(|s| s.theme = look));
        let mut p = build();
        for _ in 0..2 {
            p.point_come("mastery", 1, "You have earned 1 mastery point.".into());
        }
        p.point_come("training", 5, "You have received more training points!".into());
        shot(if look == crate::skin::stone::Theme::Slate { "points-slate" } else { "points" }, 900, p);
        crate::settings::set_client(kept);
    }
    let mut p = build();
    p.open_player_menu("Vaelstor", Some(0x300), [120.0, 150.0]);
    shot("player", 1500, p);
    marks::testing(&[("bone chips", marks::Mark::Junk), ("rusty dagger", marks::Mark::Junk), ("runed bastard sword", marks::Mark::Locked)]);
    let mut p = build();
    p.npcw.shop = crate::merchant::Shop { id: Some(0x500), sell_rate: 100, buy_rate: 40, wares: net::dump::ItemList { p04: 0, items: pack().into_iter().rev().take(9).collect() }, greeting: crate::ui::wide("Merchant Tolvan\nFine goods for the road."), pending: false };
    p.npcw.merchant_open = true;
    p.mode = 10;
    p.extras.pick_at = Some(([520.0, 189.0], false));
    shot("merchant", 1500, p);
    let mut p = build();
    p.npcw.shop = crate::merchant::Shop { id: Some(0x500), sell_rate: 100, buy_rate: 40, wares: net::dump::ItemList { p04: 0, items: pack().into_iter().rev().take(9).collect() }, greeting: Vec::new(), pending: false };
    p.npcw.merchant_open = true;
    p.mode = 10;
    p.extras.pick_at = Some(([520.0, 123.0], true));
    shot("merchant-howmany", 1500, p);
    let mut p = build();
    p.dump.bank.items.items = pack().into_iter().skip(4).collect();
    p.dump.player.p38 = 88_120;
    p.bank_opcode(0x124D, &[]);
    shot("bank", 1500, p);
    for (name, which, words) in [
        ("find-place", crate::extras::finder::Which::Places, "qeynos"),
        ("find-near", crate::extras::finder::Which::Nearby, ""),
    ] {
        let mut p = build();
        p.extras.finds = Some((which, words));
        shot(name, 1500, p);
    }
    for (name, wins, at) in FLOATS {
        let mut p = build();
        dress(&mut p, &icons);
        for w in wins {
            up(&mut p, w);
        }
        p.extras.float_at = at;
        if name.contains("least") {
            for (i, w) in wins.iter().enumerate() {
                let at = [[0.0, 0.0], [1.0, 0.0], [1.0, 0.9], [0.1, 0.95]][i];
                let size = Some(w.least());
                p.floats.place(*w);
                p.floats.places.insert(*w, crate::floats::Place { at, percent: 100, size });
            }
        }
        let theme = if name.starts_with("float-slate") { crate::skin::stone::Theme::Slate } else { crate::skin::stone::Theme::Stone };
        crate::settings::set_client(crate::settings::client().stone_with(|s| s.theme = theme));
        match name {
            "float-menu" => {
                p.floats.menu = Some(crate::floats::Menu { item: 5, at: [490.0, 215.0], rows: vec![("Put On", crate::floats::Do::Use), ("Quick Slot 3", crate::floats::Do::Quick(2)), ("Link in Chat", crate::floats::Do::Link), ("Mark as Junk", crate::floats::Do::Junk), ("Lock", crate::floats::Do::Lock), ("Destroy", crate::floats::Do::Destroy)] });
            }
            "float-auction-slots" => p.floats.house.open = Some(0),
            "float-auction-bids" => {
                p.floats.house.go(crate::floats::auction::BIDS);
                p.floats.house.want = None;
                p.floats.house.found[2] = p.floats.house.found[0].clone();
                p.floats.house.found[2].lots.retain(|l| matches!(l.it.lot_id, 900 | 898));
                p.floats.house.choose(898);
            }
            "float-auction-sell" => {
                p.floats.house.go(crate::floats::auction::SELL);
                let it = p.dump.bank.items.items.iter().find(|i| i.quantity > 1).unwrap().clone();
                p.floats.house.put(&it);
            }
            "float-pick" => p.floats.picker = Some(crate::floats::Picker { ability: 3, at: [300.0, 200.0] }),
            "float-settings" | "float-slate-settings" => p.floats.settings.choose(3),
            "float-settings-sound" => p.floats.settings.choose(1),
            "float-settings-keys" => p.floats.settings.choose(crate::options::groups().len() - 2),
            "float-settings-find" => p.floats.settings.field.text = "health".into(),
            "float-loot-full" => {
                let cap = crate::inventory::pack_cap();
                while p.dump.inventory.items.len() < cap {
                    let n = p.dump.inventory.items.len();
                    p.dump.inventory.items.push(net::dump::NetItem { inv_index: 2000 + n as u32, ..thing(&format!("Odd Stone {n}"), 1, -1, 1, 0, icons[n % icons.len()]) });
                }
                p.npcw.corpse.as_mut().unwrap().items[2].item.lore = 1;
                let twin = p.npcw.corpse.as_ref().unwrap().items[2].item.id;
                p.dump.inventory.items[30].item.id = twin;
            }
            "float-loot-master" => {
                let names = ["Tarin", "Vaelstor", "Sorinthe", "Mirelda", "Halvor", "Thornwick", "Edrulian", "Darkness", "Isolde", "Kestrila", "Fenwyck", "Annabel"];
                p.npcw.loot.ml.set(Some(net::raid::MasterLoot { seconds: 90, members: names.iter().enumerate().map(|(i, n)| (0x700 + i as u32, n.to_string())).collect() }));
                p.floats.loot.picked = Some(803);
            }
            "float-char-full" => {
                for (n, i) in p.dump.inventory.items.iter_mut().enumerate() {
                    i.item.stats = [(0, 15), (1, 12), (2, 4), (4, 9), (8, 60), (10, 25), (14, 138), (24, 8), (12, 2), (25, 10)].map(|(id, value)| net::dump::ItemStat { id, value: if n % 2 == 0 { value } else { value * 2 - 11 } }).to_vec();
                    (i.item.no_trade, i.item.durability) = (1, 50);
                    i.item.desc = "Taken from the vault beneath the frozen keep, it hums softly when its bearer is near the northern lights.".into();
                }
            }
            "float-char-mods" | "float-slate-mods" => modified(&mut p),
            "float-char" | "float-slate-char" => {
                let it = p.dump.inventory.items.iter_mut().find(|i| i.item.name == "Studded Tunic").unwrap();
                it.item.stats = [(0, 15), (1, 12), (2, 4), (8, 60), (10, 25), (14, 138), (24, 8), (12, 2)].map(|(id, value)| net::dump::ItemStat { id, value }).to_vec();
                (it.item.no_trade, it.item.durability) = (1, 50);
            }
            "float-drops-open" => {
                p.floats.drops.toggle("uncommon");
                p.floats.drops.top = 11;
            }
            "float-drops-likely" => {
                p.floats.drops.sift.choose(crate::floats::sift::Pick::Sort, 1);
                p.floats.drops.top = 8;
            }
            "float-drops-class" => p.floats.drops.sift.toggle(crate::floats::sift::Pick::Class),
            "float-drops-slot" => {
                let s = &mut p.floats.drops.sift;
                s.choose(crate::floats::sift::Pick::Class, 13);
                (s.levels, s.picked[1]) = ([Some(10), Some(25)], 0);
                s.toggle(crate::floats::sift::Pick::Slot);
            }
            "float-drops-chance" => p.floats.drops.sift.toggle(crate::floats::sift::Pick::Band),
            "float-drops-set" => {
                let s = &mut p.floats.drops.sift;
                s.choose(crate::floats::sift::Pick::Class, 13);
                s.levels = [Some(10), Some(25)];
                s.type_level(1);
                s.num.text = "25".into();
            }
            "float-drops-none" => {
                let s = &mut p.floats.drops.sift;
                s.choose(crate::floats::sift::Pick::Race, 5);
                s.levels = [Some(55), None];
            }
            "float-drops-least" => {
                p.floats.drops.sift.choose(crate::floats::sift::Pick::Class, 3);
                p.floats.drops.sift.toggle(crate::floats::sift::Pick::Slot);
            }
            "float-find" | "float-slate-find" => p.floats.find.field.text = "gnoll".into(),
            "float-find-item" => p.find_item("Icebear Fetish"),
            "float-find-quest" => (p.floats.find.field.text, p.floats.find.tab) = ("venathorn".into(), 6),
            "float-find-spells" => (p.floats.find.field.text, p.floats.find.tab) = ("wizard fire".into(), 4),
            "float-escape" | "float-least-4" => p.floats.settings.tab(1),
            "float-escape-find" => {
                p.floats.settings.tab(1);
                p.floats.settings.field.text = "invite".into();
            }
            "float-merchant-many" => {
                p.floats.count = Some(crate::floats::count::Count::new("Healing Potion", icons[2], "Buy", crate::floats::count::What::Buy(5), 6, 20, Some(66)));
            }
            "float-merchant" => marks::testing(&[("bone chips", marks::Mark::Junk), ("rusty dagger", marks::Mark::Junk)]),
            "float-trade" => p.npcw.trade.they_accepted = true,
            "float-prepare" | "float-slate-prepare" => {
                let id = |n: &str| p.dump.inventory.items.iter().find(|i| i.item.name == n).unwrap().item.id as u32;
                let (dagger, bow) = (id("Rusty Dagger"), id("Oak Short Bow"));
                p.gear.set(0, "Dagger".into(), dagger, u32::MAX);
                p.gear.set(2, "Bow".into(), bow, u32::MAX);
                p.gear.set(1, String::new(), u32::MAX, u32::MAX);
                let i = p.dump.inventory.items.iter().position(|i| i.item.name == "Runed Bastard Sword").unwrap();
                p.ask_prepare(i, None);
            }
            "float-ask" => {
                let answers = [("Destroy One", 1), ("Destroy All 20", 20), ("Keep It", 0)];
                p.floats.ask = Some(crate::floats::Ask { words: "Destroy Bone Chips? This cannot be undone.".into(), answers: answers.into_iter().map(|(w, n)| (w.to_string(), crate::floats::Answer::Destroy(5, n))).collect() });
            }
            _ => {}
        }
        shot(name, 2600, p);
    }
    for (name, keys) in [("inventory", "odde"), ("palette", "")] {
        unsafe { std::env::set_var("EQOA_START_KEYS", keys) };
        let mut p = build();
        if name == "palette" {
            p.extras.typed = Some("m".into());
        }
        shot(name, 3200, p);
    }
    unsafe { std::env::remove_var("EQOA_START_KEYS") };
    crate::settings::testing::reset(false);
}

use crate::floats::Win;

/// The pop-up windows' shots: which are up, and where the pointer is.
const FLOATS: [(&str, &[Win], Option<[f32; 2]>); 60] = [
    ("float-bags", &[Win::Character, Win::Bags], Some([610.0, 205.0])),
    ("float-char", &[Win::Character], Some([85.9, 181.4])),
    ("float-char-full", &[Win::Character, Win::Bags], Some([610.0, 205.0])),
    ("float-slate-char", &[Win::Character], Some([85.9, 181.4])),
    ("float-char-mods", &[Win::Character], Some([237.0, 338.0])),
    ("float-slate-mods", &[Win::Character], Some([237.0, 349.0])),
    ("float-abilities", &[Win::Quests, Win::Abilities], Some([190.0, 190.0])),
    ("float-lists", &[Win::Guild, Win::Friends], None),
    ("float-who", &[Win::Ignore, Win::Who], Some([330.0, 210.0])),
    ("float-group", &[Win::Group], Some([170.0, 200.0])),
    ("float-factions", &[Win::Factions], Some([330.0, 220.0])),
    ("float-guild", &[Win::Quests, Win::Guild], Some([300.0, 240.0])),
    ("float-menu", &[Win::Guild, Win::Bags], Some([500.0, 215.0])),
    ("float-ask", &[Win::Character, Win::Bags], None),
    ("float-prepare", &[Win::Character, Win::Bags], Some([362.0, 172.0])),
    ("float-slate-prepare", &[Win::Character, Win::Bags], Some([362.0, 172.0])),
    ("float-pick", &[Win::Abilities], Some([426.0, 233.0])),
    ("float-mastery", &[Win::Mastery], Some([150.0, 212.0])),
    ("float-auction", &[Win::Auction], Some([420.0, 190.0])),
    ("float-auction-slots", &[Win::Auction], Some([210.0, 260.0])),
    ("float-auction-bids", &[Win::Auction], Some([300.0, 420.0])),
    ("float-auction-sell", &[Win::Auction], Some([500.0, 230.0])),
    ("float-least-3", &[Win::Auction], None),
    // each as small as it goes
    ("float-least-1", &[Win::Mastery, Win::Quests, Win::Guild, Win::Friends], None),
    ("float-least-2", &[Win::Group, Win::Factions, Win::Abilities, Win::Bags], None),
    ("float-slate", &[Win::Quests, Win::Group], None),
    ("float-escape", &[Win::Options], Some([420.0, 190.0])),
    ("float-escape-find", &[Win::Options], None),
    ("float-merchant", &[Win::Merchant], Some([200.0, 200.0])),
    ("float-merchant-many", &[Win::Merchant], Some([300.0, 190.0])),
    ("float-bank", &[Win::Bank], Some([610.0, 205.0])),
    ("float-trade", &[Win::Trade], Some([180.0, 190.0])),
    ("float-slate-shop", &[Win::Merchant], None),
    ("float-least-4", &[Win::Options, Win::Merchant], None),
    ("float-settings", &[Win::Options], Some([400.0, 232.0])),
    ("float-settings-sound", &[Win::Options], Some([470.0, 160.0])),
    ("float-settings-keys", &[Win::Options], Some([450.0, 200.0])),
    ("float-settings-find", &[Win::Options], None),
    ("float-training", &[Win::Training], Some([150.0, 170.0])),
    ("float-least-5", &[Win::Options, Win::Training], None),
    ("float-slate-settings", &[Win::Options], None),
    ("float-loot", &[Win::Loot], Some([330.0, 206.0])),
    ("float-loot-full", &[Win::Loot], Some([330.0, 180.0])),
    ("float-loot-master", &[Win::Loot], Some([495.0, 214.0])),
    ("float-slate-loot", &[Win::Loot], None),
    ("float-drops", &[Win::Drops], Some([430.0, 190.0])),
    ("float-drops-open", &[Win::Drops], Some([430.0, 246.0])),
    ("float-drops-likely", &[Win::Drops], None),
    ("float-slate-drops", &[Win::Drops], None),
    ("float-drops-class", &[Win::Drops], Some([404.0, 236.0])),
    ("float-drops-slot", &[Win::Drops], Some([470.0, 262.0])),
    ("float-drops-chance", &[Win::Drops], None),
    ("float-drops-set", &[Win::Drops], None),
    ("float-drops-none", &[Win::Drops], None),
    ("float-drops-least", &[Win::Drops], None),
    ("float-find", &[Win::Find], Some([200.0, 200.0])),
    ("float-find-item", &[Win::Find], None),
    ("float-find-quest", &[Win::Find], None),
    ("float-find-spells", &[Win::Find], None),
    ("float-slate-find", &[Win::Find, Win::Drops], None),
];

/// The disc's own pictures of things (114 by 44 of 128 by 64).
fn item_icons(lib: &esf::Library) -> Vec<i64> {
    let f = &lib.files[lib.file_named("ITEMICON.ESF").unwrap()].1;
    f.surfaces.iter().filter(|s| s.width == 128 && s.height == 64).map(|s| i64::from(s.dict_id)).collect()
}

/// The fixture's things with real pictures, some of them worn, and the player in
/// them.
fn dress(p: &mut Play, icons: &[i64]) {
    let worn = [("Iron Helm", 1, 0), ("Ring of the Tides", 8, 9), ("Traveler's Cloak", 9, 11), ("Studded Tunic", 5, 5), ("Studded Leggings", 10, 12), ("Studded Boots", 11, 13), ("Leather Gloves", 19, 1), ("Bracers of Might", 7, 8), ("Oak Short Bow", 16, 18), ("Runed Bastard Sword", 12, 14), ("Round Shield", 13, 17)];
    for (k, (name, wear, slot)) in worn.into_iter().enumerate() {
        let mut it = thing(name, 100 + k as i64, wear, 1, 10, 0);
        it.equip_slot = slot;
        it.inv_index = 100 + k as u32;
        it.item.stats = vec![net::dump::ItemStat { id: 0, value: 4 }, net::dump::ItemStat { id: 1, value: 2 }];
        p.dump.inventory.items.push(it);
    }
    for (k, it) in p.dump.inventory.items.iter_mut().enumerate() {
        let icon = icons[(k * 37 + 11) % icons.len()];
        (it.item.icon, it.item.icon2) = (icon, icon);
    }
    p.quests.titles = p.session.quest_progress.iter().map(|q| crate::ui::wide(&q.name)).collect();
    for (k, v) in [75, 82, 60, 71, 45, 40, 38].into_iter().enumerate() {
        (p.stats.stat[k], p.stats.base[k]) = (v + 6 * (k as i32 % 3 - 1), v);
    }
    p.stats.stat[14] = 412;
    for (k, n) in ["Vaelstor", "Sorinthe", "Darkness", "Mirelda", "Thornwick", "Halvor", "Edrulian"].into_iter().enumerate() {
        let (id, level, class, online) = (k as i32 + 1, 60 - 7 * k as i32, (k as i32 * 3) % 15, k % 3 != 2);
        p.buddies.map.insert(id, crate::social::Buddy { id, name: n.into(), class, race: k as i32 % 9, level, online, world: "Knights of Qeynos".into() });
        p.guild.members.insert(id, crate::guild::Member { id, name: n.into(), class, race: k as i32 % 9, level, rank: (k as i32 + 1) % 4, online });
        p.who.list.push(crate::wholist::WhoRow { race: k as u8 % 9, class: class as u8, level: level as u8, name: n.into(), x1c: 0x900 + k as u32 });
    }
    p.guild.in_guild = true;
    p.guild.motd = "Permafrost tonight at nine, bring cold gear.".into();
    p.ignore.list.push(crate::social::IgnoreRow { name: "Goldseller".into(), id: 5 });
    p.floats.people.entry(Win::Friends).or_default().chosen = Some("Vaelstor".into());
    p.floats.people.entry(Win::Who).or_default().chosen = Some("Mirelda".into());
    for a in p.abilities.values_mut().filter(|a| a.id > 26) {
        (a.valid, a.slot) = (0, -1);
    }
}

/// Masteries and a buff that change the offence and the defence, and what a server
/// says they come to.
fn modified(p: &mut Play) {
    (p.cm.m.stats[19], p.cm.m.stats[20]) = (4, -2);
    p.session.buffs_offer = true;
    p.session.buffs = [("Hero's Mantle", 1), ("Center", 4)].map(|(name, icon)| net::buffs::Line { whose: net::buffs::ON_PLAYER, removable: true, id: icon as u32 + 1, icon: FIXTURE_SPELLS[icon].2 as u32, left_ms: net::buffs::NO_END, name: name.into(), stacks: 0 }).to_vec();
    p.session.buffs_at = p.session.now();
    p.session.stat_figures = net::statfig::Figures { melee: Some([118, 306]), ranged: None, defence: Some([42, 171]) };
}

/// Some masteries: one owned, some to be had, one opened.
fn masteries(p: &mut Play) {
    use crate::classmastery::{Node, Skill};
    p.floats.mastery.open();
    let sk = |id: i32, parent: i32, name: &str, cost: i32, on: bool, known: bool| Skill { x00: id, on, known: known as i32, id, parent, category: 0, cost, name: crate::ui::wide(name) };
    p.cm.skills = vec![
        sk(1, 0, "Endurance I", 1, true, true),
        sk(2, 1, "Endurance II", 2, false, true),
        sk(3, 2, "Endurance III", 3, false, true),
        sk(4, 0, "Beauty I", 1, true, true),
        sk(5, 0, "Fleet of Foot", 4, false, true),
        sk(6, 0, "Iron Will", 2, false, true),
        sk(7, 0, "Natural Healing", 9, false, true),
        sk(8, 0, "Quick Study", 1, true, true),
        sk(9, 0, "Hidden", 6, false, false),
        sk(10, 0, "Hidden", 6, false, false),
    ];
    (p.cm.m.x0c, p.cm.m.x10, p.cm.m.x08) = (7, 12, 40);
    p.cm.base = [75, 82, 60, 71, 45, 40, 38];
    let mut n = Node { x08: 2, x05: 1, x11: 20, x18: 10, title: crate::ui::wide("Endurance II"), ..Default::default() };
    n.text = crate::ui::wide("Long marches have hardened you. Your stamina and your health are greater than others of your kind.");
    n.mins[1] = 80;
    n.reqs = vec![(1, 10), (14, 50), (16, 2)];
    n.entries = vec![(crate::ui::wide("Second Wind"), 1)];
    n.lines = vec![crate::ui::wide("Endurance I")];
    p.cm.node = Some(n);
    p.floats.mastery.choose(2);
    // asked about, and answered
    let _ = p.floats.mastery.settle(&p.cm, false);
}

/// `w` among the pop-ups, as its key brings it up.
fn up(p: &mut Play, w: &Win) {
    p.floats.raise(*w);
    match w {
        Win::Group => {
            p.floats.groups.open(false, (17, 31));
            (p.floats.groups.picked, p.floats.groups.asked) = ([1 << 9 | 1 << 7, 0], true);
            p.session.group_reg = Some(net::session::GroupReg { registered: true, invites_open: false, members_invite: false });
            for (k, n) in ["Mirelda", "Thornwick", "Isolde", "Kestrila", "Fenwyck"].into_iter().enumerate() {
                let k = k as i32;
                p.live.part.found.push(crate::groupsearch::Found { name: n.into(), race: k * 2 % 10, class: [9, 7][k as usize % 2], level: 18 + 3 * k as u8, id: 0x900 + k as u32, ..Default::default() });
            }
            p.floats.people.entry(Win::Group).or_default().chosen = Some("Isolde".into());
        }
        Win::Factions => {
            let s = &mut p.floats.standings;
            s.begin();
            let all = [("Freeport Militia", -1240), ("Knights of Qeynos", 812), ("Guards of Qeynos", 455), ("Dark Bargainers", -410), ("Highpass Guards", 60), ("Merchants of Qeynos", 220), ("Clan Runnyeye", -760), ("Deathfist Orcs", -2000), ("Arcane Scientists", -180), ("Steel Warriors", 0), ("Residents of Rivervale", 1650), ("Coalition of Tradefolk", -35), ("Priests of Life", 330), ("Wolves of the North", 140), ("Mayor Gubbin", 95), ("Kelethin Merchants", 12), ("Emerald Warriors", -5), ("Circle of Unseen Hands", -640)];
            s.take(0, 1, &all.map(|(n, v)| (crate::ui::wide(n), v)));
            s.chosen = Some("Highpass Guards".into());
            p.faction_follow.set("Knights of Qeynos");
        }
        Win::Mastery => masteries(p),
        Win::Auction => auctions(p),
        // as the server brings each up: beside the bags
        Win::Merchant => {
            p.floats.close(Win::Merchant);
            p.npcw.shop = tolvan();
            p.mode = 10;
        }
        Win::Bank => {
            p.floats.close(Win::Bank);
            p.dump.bank.items.items = pack().into_iter().skip(3).map(|mut it| { it.inv_index += 500; it }).collect();
            p.dump.player.p38 = 88_120;
            p.dump.bank.p78cc = true;
            p.mode = 11;
        }
        Win::Loot => {
            p.floats.close(Win::Loot);
            p.npcw.corpse = Some(remains());
            p.floats.loot = Default::default();
            p.floats.loot.asked = 0x200;
            p.floats.pointer = Some([330.0, 180.0]);
            p.floats.raise(Win::Loot);
            p.adopt_loot();
            // the target's name, the target's place
            p.floats.loot.who = None;
        }
        Win::Find => {
            p.floats.close(Win::Find);
            p.open_find();
        }
        Win::Drops => {
            p.mobwnd.open(0x300, "Gnoll Scout");
            p.mobwnd.record(net::mobdetails::Answer { id: 0x300, status: net::mobdetails::Status::Shown, details: Some(gnoll()) });
            p.open_drops(0x300);
        }
        Win::Options => {
            p.options_wnd.begin_pop(&p.options);
            p.floats.settings.begun = true;
        }
        Win::Training => {
            for (k, v) in [75, 62, 48, 51, 40, 38, 33].into_iter().enumerate() {
                p.stats.base[k] = v;
                p.stats.stat[k] = v + [12, 6, 0, 3, 0, 0, 0][k];
            }
            (p.dump.player.p40, p.dump.player.p44) = (12, 120);
            p.floats.training.add = [3, 2, 0, 0, 0, 0, 0];
        }
        Win::Trade => {
            p.floats.close(Win::Trade);
            p.npcw.trade_state.with = 0x300;
            p.npcw.trade_state.partner = 0x300;
            p.npcw.trade_state.asked = true;
            p.npcw.trade_state.setup(&p.dump.inventory, p.dump.player.p34 as i32);
            p.npcw.trade_state.add_slot(1, 1);
            p.npcw.trade_state.add_slot(2, 9);
            p.npcw.trade_state.set_money(250, 4210);
            for (k, it) in pack().into_iter().skip(5).take(3).enumerate() {
                p.npcw.trade_state.add_item(net::dump::NetItem { inv_index: 700 + k as u32, ..it });
            }
            p.npcw.trade_state.their_money = 1200;
            p.mode = 15;
        }
        _ => {}
    }
}

/// What a server says a gnoll drops: its own things, and eqoa-server's kinds for it.
fn gnoll() -> net::mobdetails::Details {
    use net::mobdetails::{Details, Row, Source};
    let row = |source, chance, pattern, text: &str| Row { source, chance, pattern, text: text.into() };
    Details {
        name: "Gnoll Scout".into(),
        level: 21,
        class: "Ranger".into(),
        con: 3,
        hp: 412,
        max_hp: 610,
        lines: vec!["Hits for 18 to 41, sees from 12.".into()],
        rows: vec![
            row(Source::Own, 10000, 1, "Rusty Dagger"),
            row(Source::Table, 5100, 2, "Cracked Gnoll Fang"),
            row(Source::Table, 3000, 3, "Bone Chips"),
            row(Source::Table, 900, 4, "Deer Horn"),
            row(Source::Table, 420, 5, "Green Globe of Living"),
            row(Source::Table, 85, 6, "Deathfist Tunic"),
            row(Source::Category, 7500, 0, "trash: one of 2 items"),
            row(Source::Category, 300, 0, "gems: one of 30 items"),
            row(Source::Category, 300, 0, "modifiers: one of 42 items"),
            row(Source::Category, 333, 0, "uncommon: one of 213 items"),
            row(Source::Category, 42, 0, "rare: one of 11 items"),
            row(Source::Category, 8, 0, "super rare: one of 1 item"),
            row(Source::Category, 1, 0, "global: one of 9 items"),
            row(Source::Every, 1, 8, "Rose of Renewal"),
            row(Source::Quest, 5000, 7, "Slashed Belt (your quest)"),
        ],
        left_out: false,
    }
}

/// What a gnoll had on it.
fn remains() -> net::dump::ItemList {
    let p = pack();
    let take = |i: usize, q: i64| net::dump::NetItem { inv_index: 800 + i as u32, quantity: q, ..p[i].clone() };
    let mut items = vec![take(4, 3), take(1, 2), take(5, 1), take(3, 1), take(8, 1)];
    items[2].item.no_trade = 1;
    items[2].item.wear_slot = -1;
    (items[0].item.wear_slot, items[1].item.wear_slot) = (-1, -1);
    net::dump::ItemList { p04: 0, items }
}

/// A merchant with a few things to sell.
fn tolvan() -> crate::merchant::Shop {
    crate::merchant::Shop { id: Some(0x500), sell_rate: 40, buy_rate: 110, wares: net::dump::ItemList { p04: 0, items: pack().into_iter().rev().collect() }, greeting: crate::ui::wide("Well met, %p. Fine goods for the road, and a fair price for whatever you have found on it."), pending: false }
}

/// The auction house with a page of a search in it, two of them bid on, and a banker
/// beside the player.
fn auctions(p: &mut Play) {
    let now = p.session.now() as i64;
    // prices of each item, as the server has them
    crate::live::set_features(crate::live::Features(Some(0xFF)));
    p.dump.bank.p78cc = true;
    p.dump.player.p38 = 88_120;
    let things: Vec<_> = p.dump.inventory.items.iter().filter(|i| i.equip_slot == -1).cloned().map(|mut i| { i.item.rent = 1; i }).collect();
    p.dump.bank.items.items = things.clone();
    p.dump.bank.bids = vec![net::dump::Bid { auction_id: 900, x08: 150, x10: 150, x0c: 1, ..Default::default() }, net::dump::Bid { auction_id: 898, x08: 900, x0c: 1, ..Default::default() }];
    p.entities.slots[4].as_mut().unwrap().pos = p.floats.here;
    p.bank.banker = Some(0x400);
    p.floats.house = Default::default();
    p.open_house(crate::floats::auction::BROWSE);
    p.floats.house.want = None;
    p.floats.house.waiting = Some((crate::floats::auction::Want::Search, now));
    let sellers = ["Vaelstor", "Mirelda", "Darkness", "Fenwyck", "Halvor"];
    let a = &mut p.bank.auction;
    a.results = things.iter().enumerate().map(|(i, t)| {
        let v = t.item.value.max(1) * 3;
        net::dump::AuctionItem { lot_id: 900 - i as i64, quantity: t.quantity, cur_hp: 90, p2f4: v, p2f8: v * [2, 3, 5][i % 3], p2fc: 1000 + [44, 131, 760, 2990, 4100, 1505, 305][i % 7], seller: sellers[i % 5].into(), item: t.item.clone(), ..Default::default() }
    }).collect();
    let n = a.results.len();
    a.cols = [vec![0; n], (0..n).map(|i| if i % 3 == 0 { a.results[i].p2f4 + 12 } else { -1 }).collect(), (0..n).map(|i| a.results[i].p2f4 + if i % 3 == 0 { 13 } else { 0 }).collect()];
    (a.minutes, a.arrived, a.p7860) = (1000, now, 0);
    p.house_told(&[129]);
    (p.floats.house.found[0].more, p.floats.house.want) = (false, None);
    p.floats.house.choose(897);
}

/// A window's key leaves the camera alone: one opened from play is not a menu closed,
/// with the camera of the last time that was up; and the auction house by hand.
#[test]
#[ignore = "manual offline GPU interaction test: requires local disc"]
fn the_auction_house_by_hand() {
    use crate::extras::field::Typed;
    use crate::floats::auction::{self as house, Do, Line};
    use crate::floats::Act;
    let mut d = Desk::new();
    let sent = |d: &mut Desk| std::mem::take(d.p.session.record.get_or_insert_with(Vec::new)).into_iter().map(|m| format!("{m:?}")).collect::<Vec<_>>();
    // the login's own connection, for what is sent to be seen
    d.p.session.conn = fixture_play().session.conn;
    // the group search is the live client's
    crate::live::set_features(crate::live::Features(Some(0xFF)));
    for letter in ['K', 'L', 'P'] {
        // framed by the Escape menu and let go of, then the camera moved since
        (d.p.race_framed, d.p.cam_preset) = (true, crate::camstyle::save(&d.w.cam));
        d.p.race_frame_due.push(false);
        d.p.start_menu_camera(&mut d.w.cam, &mut d.w.scene);
        d.w.cam.set_orbit_distance(F::new(5.5));
        d.p.dump.bank.p78cc = true;
        let was = d.w.cam.cur.dist.0;
        assert!(d.p.open_window(SHORTCUTS.iter().position(|s| s.0 == letter).unwrap()), "{letter}");
        assert_eq!(d.p.mode, 0, "{letter}: play is not left for it");
        d.p.start_menu_camera(&mut d.w.cam, &mut d.w.scene);
        assert_eq!(d.w.cam.cur.dist.0, was, "{letter}: the camera where it was");
        d.frames(2);
        d.p.floats.close_all();
        d.frames(2);
    }
    auctions(&mut d.p);
    sent(&mut d);
    d.frames(2);
    #[track_caller]
    fn find(d: &Desk, want: &dyn Fn(Do) -> bool) -> [f32; 2] {
        let h = d.p.floats.hits.iter().rev().find(|h| matches!(h.act, Act::House(a) if want(a)));
        mid(h.unwrap_or_else(|| panic!("not on the window, which says {:?}", d.p.floats.house.said)).rect)
    }
    // two classes and a slot picked, a name typed and Enter: one search
    for c in [9, 7] {
        let at = find(&d, &|a| a == Do::Pick(0, c));
        d.click(at, false);
    }
    let at = find(&d, &|a| a == Do::Open(0));
    d.click(at, false);
    let at = find(&d, &|a| a == Do::Choose(0, 12));
    d.click(at, false);
    assert_eq!((d.p.floats.house.slot, d.p.floats.house.open), (12, None));
    let at = find(&d, &|a| a == Do::Open(0));
    d.click(at, false);
    let at = find(&d, &|a| matches!(a, Do::Lot(_)));
    d.click(at, false);
    assert!(d.p.floats.house.open.is_none() && d.p.floats.house.lot().unwrap().it.lot_id == 897, "a click off it only puts it away");
    let at = mid(d.p.floats.hits.iter().find(|h| h.act == Act::Field).unwrap().rect);
    d.click(at, false);
    assert!(d.p.extras_typing());
    d.typed("bow");
    d.key(Typed::Enter);
    d.frames(2);
    let m = sent(&mut d);
    let h = &d.p.floats.house;
    assert_eq!((d.p.floats.typing(), m.len()), (false, 1), "{m:?} {:?} {:?} {:?} {} {}", h.want, h.waiting, h.typing, h.name, d.p.bank.state);
    let q = d.p.bank.auction.query.clone();
    assert_eq!((q.p9c, q.pb4, q.text.as_str()), (1 << 9 | 1 << 7, 12, "bow"));
    d.p.house_told(&[128]);
    d.p.bank.state = 0;
    // one chosen, a bid typed, asked, and sent once
    let at = find(&d, &|a| a == Do::Lot(897));
    d.click(at, false);
    let at = find(&d, &|a| a == Do::Line(Line::Bid));
    d.click(at, false);
    d.typed("1100");
    d.key(Typed::Enter);
    let bid = d.p.floats.house.offer().unwrap();
    let at = find(&d, &|a| a == Do::Bid);
    d.click(at, false);
    assert!(d.p.floats.ask.is_some() && sent(&mut d).is_empty(), "asked first");
    let yes = d.p.floats.hits.iter().find(|h| h.act == Act::Answer(0)).unwrap().rect;
    d.click(mid(yes), false);
    assert_eq!((sent(&mut d).len(), d.p.bank.state), (1, 4), "{bid:?}");
    d.p.server_line("You are the high bidder.".into(), crate::auction::CYAN);
    d.p.bank_opcode(0x00D7, &[]);
    d.frames(2);
    assert_eq!(d.p.floats.house.said.as_ref().map(|s| s.0.as_str()), Some("You are the high bidder."));
    // more than the bank holds is not asked at all
    d.p.dump.player.p38 = 1;
    let at = find(&d, &|a| a == Do::Buy);
    d.click(at, false);
    assert!(d.p.floats.ask.is_none() && d.p.floats.house.said.is_some());
    d.p.dump.player.p38 = 90_000;
    d.frames(1);
    // Tab goes through the pages; one of the bank's put up beside the banker
    for t in [1, 2, 3] {
        assert!(d.p.floats_key("tab"));
        d.p.house_told(&[128]);
        d.p.bank.state = 0;
        d.frames(2);
        assert_eq!(d.p.floats.house.tab, t);
    }
    sent(&mut d);
    let at = find(&d, &|a| matches!(a, Do::Item(_)));
    d.click(at, false);
    let at = find(&d, &|a| a == Do::Hours(48));
    d.click(at, false);
    let at = find(&d, &|a| a == Do::PutUp);
    d.click(at, false);
    let yes = d.p.floats.hits.iter().find(|h| h.act == Act::Answer(0)).unwrap().rect;
    d.click(mid(yes), false);
    assert_eq!((sent(&mut d).len(), d.p.bank.state, d.p.floats.house.hours), (1, 3, 48));
    d.p.bank_opcode(0x00D7, &[]);
    d.p.bank.banker = None;
    d.frames(2);
    assert!(!d.p.floats.hits.iter().any(|h| h.act == Act::House(Do::PutUp)), "no banker, no sale");
    assert_eq!(d.p.floats.house.tab, house::SELL);
    // Escape, then its key again
    assert!(d.key(Typed::Escape) && !d.p.floats.is_open(Win::Auction));
    let n = SHORTCUTS.iter().position(|s| s.0 == 'P').unwrap();
    assert!(d.p.open_window(n) && d.p.floats.is_open(Win::Auction));
    assert!(d.p.open_window(n) && !d.p.floats.is_open(Win::Auction));
    d.p.dump.bank.p78cc = false;
    crate::live::set_features(crate::live::Features(None));
    d.p.open_window(n);
    assert!(!d.p.floats.is_open(Win::Auction), "a server without one");
    crate::live::set_features(crate::live::Features(None));
    crate::settings::testing::reset(false);
}

/// What things go for: a scan with its window closed, begun and stopped by its button and
/// by its command, the price of a thing looked up as it is picked to be sold, its buttons,
/// and what is said of it wherever it is pointed at.
#[test]
#[ignore = "manual offline GPU interaction test: requires local disc"]
fn auction_prices_by_hand() {
    use crate::auction::Auction;
    use crate::floats::auction::{self as house, Do};
    use crate::floats::Act;
    use net::dump::AuctionItem;
    let mut d = Desk::new();
    let forget = |d: &mut Desk| {
        crate::settings::store_write(crate::extras::prices::FILE, b"").unwrap();
        d.p.extras.prices = Default::default();
    };
    d.p.session.conn = fixture_play().session.conn;
    auctions(&mut d.p);
    forget(&mut d);
    d.frames(2);
    let asks = |d: &mut Desk| std::mem::take(d.p.session.record.get_or_insert_with(Vec::new)).into_iter().map(|m| m.1).filter(|m| m.len() > 3 && m[..2] == 0x1205u16.to_le_bytes() && m[2] == 7).collect::<Vec<_>>();
    #[track_caller]
    fn find(d: &Desk, want: Do) -> [f32; 2] {
        mid(d.p.floats.hits.iter().rev().find(|h| h.act == Act::House(want)).unwrap_or_else(|| panic!("no {want:?}")).rect)
    }
    let page_of = |m: &[u8]| net::stream::Reader::new(&m[3..]).signed();
    let bank: Vec<_> = d.p.dump.bank.items.items.iter().map(|i| i.item.clone()).collect();
    let sold = bank.iter().find(|i| i.value > 0).unwrap().clone();
    let lot = |id: i64, item: &net::dump::Item, buy: i64, seller: &str| AuctionItem { lot_id: id, quantity: 1, p2f4: buy, p2f8: buy, p2fc: 2000, seller: seller.into(), item: item.clone(), ..Default::default() };
    asks(&mut d);
    // begun by its button, and the window put away
    let at = find(&d, Do::Scan);
    d.click(at, false);
    d.p.floats.close_all();
    d.frames(2);
    let m = asks(&mut d);
    assert_eq!((m.len(), d.p.extras.scan.running()), (1, Some(0)));
    d.frames(5);
    assert!(asks(&mut d).is_empty(), "one page at a time");
    let me = d.p.dump.player.name.clone();
    let full: Vec<AuctionItem> = (0..20).map(|k| lot(500 - k, &sold, sold.value * 10 + k, if k == 0 { &me } else { "Tolvan" })).collect();
    assert!(d.p.bank_opcode(0x1206, &Auction::write_page(page_of(&m[0]), 400, &full)));
    assert_eq!(d.p.extras.scan.running(), Some(20));
    d.p.extras.scan.hurry();
    d.frames(2);
    let m = asks(&mut d);
    assert_eq!(m.len(), 1, "the next page");
    assert!(d.p.bank_opcode(0x1206, &Auction::write_page(page_of(&m[0]), 400, &[lot(400, bank.iter().find(|i| i.name != sold.name).unwrap(), 77, "Tolvan")])));
    assert_eq!((d.p.extras.scan.running(), d.p.extras.prices.scanned.map(|s| s.1)), (None, Some(21)));
    let p = d.p.extras.prices.of(&sold.name).unwrap();
    assert_eq!((p.low, p.count), (sold.value * 10 + 1, 19), "not the player's own");
    // said wherever it is pointed at
    let it = d.p.dump.bank.items.items.iter().find(|i| i.item.name == sold.name).unwrap().clone();
    let said = d.p.price_lines(&it);
    assert!(said[0].0.starts_with("Lowest on AH: ") && said[1].0 == "19 listed, just now", "{said:?}");
    let bound = net::dump::NetItem { item: net::dump::Item { no_trade: 1, ..it.item.clone() }, ..it.clone() };
    assert!(d.p.price_lines(&bound).is_empty());
    // straight again: not yet; and by its command once it may, then stopped
    d.p.chat_line("/ahscan");
    assert!(d.p.extras.scan.running().is_none());
    d.p.extras.scan = Default::default();
    d.p.chat_line("/ahscan");
    d.frames(2);
    assert!(d.p.extras.scan.running().is_some() && asks(&mut d).len() == 1);
    d.p.chat_line("/ahscan");
    assert!(d.p.extras.scan.running().is_none() && !d.p.extras.scan.waiting());
    // picked to be sold, it is looked up, and the lowest is there to match or go under
    forget(&mut d);
    d.p.open_house(house::SELL);
    d.frames(2);
    asks(&mut d);
    let at = find(&d, Do::Item(it.inv_index));
    d.click(at, false);
    d.frames(2);
    let m = asks(&mut d);
    assert!(m.len() == 1 && d.p.extras.scan.looking(&sold.name));
    let low = sold.value * 5;
    assert!(d.p.bank_opcode(0x1206, &Auction::write_page(page_of(&m[0]), 400, &[lot(9, &sold, low, "Tolvan"), lot(8, &sold, low * 3, "Halvor")])));
    d.frames(2);
    assert!(asks(&mut d).is_empty(), "once");
    let at = find(&d, Do::Match(false));
    d.click(at, false);
    assert_eq!((i64::from(d.p.floats.house.start), i64::from(d.p.floats.house.buyout)), (low, low));
    let at = find(&d, Do::Match(true));
    d.click(at, false);
    assert_eq!(i64::from(d.p.floats.house.buyout), low - (low / 100).max(1));
    // kept, and there again the next time
    let known = d.p.extras.prices.of(&sold.name);
    d.p.extras.prices = Default::default();
    d.frames(1);
    assert!(known.is_some() && d.p.extras.prices.of(&sold.name) == known);
    forget(&mut d);
    // a server without an auction house
    d.p.dump.bank.p78cc = false;
    crate::live::set_features(crate::live::Features(None));
    assert!(d.p.price_lines(&it).is_empty());
    d.p.chat_line("/ahscan");
    assert!(d.p.extras.scan.running().is_none());
    crate::settings::testing::reset(false);
}

/// The scan's button, the price on a card and the form with it, to be looked at.
#[test]
#[ignore = "offline GPU images: requires local disc"]
fn offline_auction_prices_png() {
    use crate::extras::prices::{Sheaf, Whole, clock};
    let (mut lib, src, out) = offline_assets();
    crate::settings::testing::reset(false);
    crate::settings::set_ui_mode(true).unwrap();
    let icons = item_icons(&lib);
    let kept = crate::settings::client();
    for (name, theme) in [("", kept.theme), ("-slate", crate::skin::stone::Theme::Slate)] {
        crate::settings::set_client(kept.stone_with(|s| s.theme = theme));
        let going = |odd: bool| {
            let mut p = build();
            dress(&mut p, &icons);
            auctions(&mut p);
            p.dump.inventory.items.iter_mut().for_each(|i| i.item.rent = 1);
            let mut s = Sheaf::default();
            let mut id = 0;
            for i in &p.dump.inventory.items {
                for k in 0..4 {
                    id += 1;
                    let v = i.item.value.max(1) * if odd && k == 0 { 2 } else { 9 + k };
                    s.add(&[net::dump::AuctionItem { lot_id: id, quantity: 1, p2f8: v, item: i.item.clone(), ..Default::default() }], true, &|_| false);
                }
            }
            p.extras.prices.at(&crate::settings::server().unwrap_or_default());
            p.extras.prices.take(&s, Whole::All, clock() - 7300);
            p
        };
        let mut shot = |n: &str, p: Play| take(&mut lib, &src, &out, &format!("ah-{n}{name}"), 1500, p);
        shot("browse", going(false));
        let mut p = going(false);
        p.extras.scan.begin(crate::floats::auction::everything(""));
        p.extras.float_at = Some([622.0, 79.5]);
        shot("scanning", p);
        for (n, odd, small) in [("sell", false, false), ("sell-odd", true, true)] {
            let mut p = going(odd);
            p.floats.house.go(crate::floats::auction::SELL);
            let it = p.dump.bank.items.items.iter().filter(|i| i.quantity > 1 && i.item.value > 0).chain(&p.dump.bank.items.items).next().unwrap().clone();
            p.floats.house.put(&it);
            p.extras.priced = Some(it.inv_index);
            if small {
                p.floats.places.insert(Win::Auction, crate::floats::Place { at: [0.46, 0.30], percent: 100, size: Some(Win::Auction.least()) });
            }
            shot(n, p);
        }
        let mut p = going(false);
        p.floats.close_all();
        up(&mut p, &Win::Bags);
        p.extras.float_at = Some([456.0, 208.0]);
        shot("bags", p);
    }
    crate::live::set_features(crate::live::Features(None));
    crate::settings::testing::reset(false);
}

/// The Icon Bar, the game's menu, a merchant, the bank, a trade, training and the
/// settings by hand: what each click does, what goes to the server, and play never
/// left for any of them.
#[test]
#[ignore = "manual offline GPU interaction test: requires local disc"]
fn icons_menu_shops_and_settings_by_hand() {
    use crate::extras::field::Typed;
    use crate::floats::{Act, count, escape, settings, shop, swap, training};
    use crate::iconbar::Icon;
    let mut d = Desk::new();
    dress(&mut d.p, &[1, 2, 3]);
    d.p.session.conn = fixture_play().session.conn;
    d.p.dump.bank.p78cc = true;
    d.frames(3);
    let sent = |d: &mut Desk| std::mem::take(d.p.session.record.get_or_insert_with(Vec::new)).into_iter().map(|m| m.1).collect::<Vec<Vec<u8>>>();
    // only what these windows send
    let asked = |d: &mut Desk| -> Vec<Vec<u8>> { sent(d).into_iter().filter(|m| m.len() > 1 && matches!(u16::from_le_bytes([m[0], m[1]]), 0x004A | 0x004B | 0x1254 | 0x1255 | 0x0056 | 0x001D | 0x000B)).collect() };
    #[track_caller]
    fn find(d: &Desk, w: Option<Win>, want: &dyn Fn(Act) -> bool) -> [f32; 2] {
        mid(d.p.floats.hits.iter().rev().find(|h| h.win == w && want(h.act)).unwrap_or_else(|| panic!("nothing like it in {w:?}: {:?}", d.p.floats.hits.iter().filter(|h| h.win == w).map(|h| h.act).collect::<Vec<_>>())).rect)
    }
    let icon = |d: &Desk, i: Icon| mid(d.p.hud.as_ref().unwrap().2.icon_at(i).unwrap());
    // ---- the icons: each its window up, and away again; what each is, over it
    for (i, w) in [(Icon::Bags, Win::Bags), (Icon::Character, Win::Character), (Icon::Abilities, Win::Abilities), (Icon::Quick, Win::Quick), (Icon::Quests, Win::Quests), (Icon::Friends, Win::Friends), (Icon::Guild, Win::Guild), (Icon::Auction, Win::Auction), (Icon::Craft, Win::Craft), (Icon::Settings, Win::Options), (Icon::Menu, Win::Options)] {
        for up in [true, false] {
            let at = icon(&d, i);
            d.click(at, false);
            assert_eq!((d.p.floats.is_open(w), d.p.mode), (up, 0), "{i:?}");
        }
        assert_eq!(d.p.floats.icon_tip.map(|t| t.0), Some(i), "said under the mouse");
    }
    let at = icon(&d, Icon::Map);
    d.click(at, false);
    assert!(d.p.map.open);
    d.p.map.open = false;
    d.frames(2);
    // ---- the menu: Escape brings it, a category laid open, one of its entries done
    assert!(!d.key(Typed::Escape), "nothing up: the menu's");
    d.p.open_start_menu(true);
    d.frames(2);
    assert_eq!((d.p.mode, d.p.floats.open.clone()), (0, vec![Win::Options]));
    assert!(d.p.floats.settings.in_menu);
    // its categories down the left, the settings on the tab beside it and back
    let pet = d.p.floats.settings.rows.iter().position(|r| matches!(r, escape::Row::Category(n, _) if n == "Pet")).unwrap();
    let at = find(&d, Some(Win::Options), &|a| a == Act::Escape(escape::Do::Category(pet)));
    d.click(at, false);
    d.frames(2);
    assert_eq!(d.p.floats.settings.category, pet);
    for (t, menu) in [(0, false), (1, true)] {
        let at = find(&d, Some(Win::Options), &|a| a == Act::Tab(t));
        d.click(at, false);
        d.frames(2);
        assert_eq!((d.p.floats.settings.in_menu, d.p.floats.settings.category), (menu, pet));
        assert_eq!(d.p.floats.hits.iter().any(|h| matches!(h.act, Act::Escape(escape::Do::Category(_)))), menu);
    }
    // Quick Actions, with its key, by the menu's own row and by the search
    for words in ["", "quick actions"] {
        d.p.floats.settings.field.text = words.into();
        d.frames(2);
        let at = find(&d, Some(Win::Options), &|a| a == Act::Escape(escape::Do::Send(escape::QUICK, 0)));
        d.click(at, false);
        d.frames(2);
        assert!(d.p.floats.is_open(Win::Quick) && !d.p.floats.is_open(Win::Options), "{words:?}");
        d.p.close_float(Win::Quick);
        d.p.open_start_menu(true);
        d.frames(2);
    }
    assert!(d.p.floats.settings.rows.iter().any(|r| matches!(r, escape::Row::Now(e) if e.msg == escape::QUICK && e.key.as_deref() == Some("Z"))));
    // every entry the old menu led to is somewhere in it
    let hud = d.p.hud.take().unwrap();
    let laid: Vec<(u32, i32)> = d.p.escape_rows(&hud.0).iter().flat_map(|r| match r {
        escape::Row::Now(e) => vec![(e.msg, e.id)],
        escape::Row::Category(_, s) => s.iter().flat_map(|s| s.entries.iter().map(|e| (e.msg, e.id))).collect(),
    }).chain([(escape::OPTIONS, 0), (escape::QUIT, 0)]).collect();
    d.p.hud = Some(hud);
    let s = d.p.start.as_ref().unwrap();
    let (mut stack, mut n) = (vec![s.menu.main.menu], 0);
    while let Some(m) = stack.pop() {
        for e in &s.menus.list[m].entries {
            match (e.msg, e.sub) {
                (0, Some(sub)) => stack.push(sub),
                (0, None) => {}
                (msg, _) => {
                    n += 1;
                    assert!(laid.iter().any(|l| l.0 == msg && (l.1 == e.id || matches!(msg, escape::OPTIONS | escape::QUIT))), "{msg:#x} {}", e.id);
                }
            }
        }
    }
    assert!(n > 45, "{n}");
    let at = mid(d.p.floats.hits.iter().find(|h| h.act == Act::Field).unwrap().rect);
    d.click(at, false);
    d.typed("who");
    d.frames(2);
    let at = find(&d, Some(Win::Options), &|a| matches!(a, Act::Escape(escape::Do::Send(0x0B03_0004, _))));
    d.click(at, false);
    assert!(d.p.floats.is_open(Win::Who) && !d.p.floats.is_open(Win::Options) && d.p.mode == 0);
    d.key(Typed::Escape);
    // a page the menu opens comes back to it
    d.p.start_actions(vec![(0x0B0B_0002, 0)]);
    d.frames(2);
    assert_ne!(d.p.mode, 0, "the mail");
    d.p.open_start_menu(false);
    d.frames(2);
    assert!(d.p.mode == 0 && d.p.floats.is_open(Win::Options) && d.p.floats.settings.in_menu);
    d.key(Typed::Escape);
    assert!(d.p.floats.open.is_empty());
    // ---- a merchant, beside the bags it brings
    marks::testing(&[("bone chips", marks::Mark::Junk), ("oak short bow", marks::Mark::Locked)]);
    up(&mut d.p, &Win::Merchant);
    d.p.npcw.merchant_open = true;
    d.frames(3);
    assert_eq!(d.p.mode, 0);
    assert!(d.p.floats.is_open(Win::Merchant) && d.p.floats.is_open(Win::Bags) && d.p.look_free());
    let rect = |d: &Desk, w: Win| d.p.floats.shown.iter().find(|s| s.win == w).unwrap().rect;
    assert!(rect(&d, Win::Merchant)[2] <= rect(&d, Win::Bags)[0], "side by side");
    asked(&mut d);
    // a right click buys one; not another until that is answered
    let at = find(&d, Some(Win::Merchant), &|a| a == Act::Ware(0));
    d.click(at, true);
    d.click(at, true);
    let msg = |op: u16, f: &dyn Fn(&mut net::stream::Writer)| {
        let mut w = net::stream::Writer::op(op);
        f(&mut w);
        w.data
    };
    let bought = |i: i64, n: i64| msg(0x004A, &|w| { w.signed(i).signed(n).u32(0x500); });
    assert_eq!(asked(&mut d), vec![bought(0, 1)]);
    assert!(d.p.npcw_opcode(0x00D7, &[]));
    // a click asks how many: typed, and Enter
    d.click(at, false);
    assert!(d.p.floats.count.is_some() && d.p.extras_typing());
    d.typed("12");
    assert!(d.key(Typed::Enter));
    assert_eq!(asked(&mut d), vec![bought(0, 12)]);
    d.p.npcw.shop.pending = false;
    // more than can be paid for is not asked of them
    let dear = d.p.npcw.shop.wares.items.iter().position(|i| i.item.name == "Runed Bastard Sword").unwrap();
    d.p.buy(dear, false);
    assert!(asked(&mut d).is_empty() && !d.p.npcw.shop.pending);
    // sold with a right click: at once what is only loot, all of the stack
    let slot = |d: &Desk, name: &str| d.p.dump.inventory.items.iter().position(|i| i.item.name == name).unwrap();
    let sold = |id: u32, n: i64| msg(0x004B, &|w| { w.u32(id).signed(n).u32(0x500); });
    let (i, id) = (slot(&d, "Bone Chips"), d.p.dump.inventory.items[slot(&d, "Bone Chips")].inv_index);
    let at = find(&d, Some(Win::Bags), &|a| a == Act::Item(i));
    d.click(at, true);
    assert_eq!(asked(&mut d), vec![sold(id, 20)]);
    d.p.npcw.shop.pending = false;
    // locked, it is kept
    let i = slot(&d, "Oak Short Bow");
    let at = find(&d, Some(Win::Bags), &|a| a == Act::Item(i));
    d.click(at, true);
    assert!(asked(&mut d).is_empty());
    // gear is asked about first; dragged onto the merchant is the same
    let (i, id) = (slot(&d, "Traveler's Cloak"), d.p.dump.inventory.items[slot(&d, "Traveler's Cloak")].inv_index);
    let at = find(&d, Some(Win::Bags), &|a| a == Act::Item(i));
    let to = mid(rect(&d, Win::Merchant));
    d.drag(at, to);
    if d.p.floats.ask.is_some() {
        assert!(asked(&mut d).is_empty());
        let yes = find(&d, None, &|a| a == Act::Answer(0));
        d.click(yes, false);
    }
    assert_eq!(asked(&mut d), vec![sold(id, 1)]);
    d.p.npcw.shop.pending = false;
    d.frames(1);
    // Sell Junk, asked, then one after another
    let at = find(&d, Some(Win::Merchant), &|a| a == Act::Shop(shop::Do::Junk));
    d.click(at, false);
    let yes = find(&d, None, &|a| a == Act::Answer(0));
    d.click(yes, false);
    d.frames(2);
    assert_eq!(asked(&mut d).len(), 1);
    d.p.npcw.shop.pending = false;
    d.frames(3);
    // Escape puts it away, and the bags it brought
    d.key(Typed::Escape);
    assert!(d.p.floats.open.is_empty() && d.p.npcw.shop.id.is_none());
    // far from where the server last put them, as a player who has walked is
    d.walk(400.0);
    assert!(d.p.floats.far(d.p.player.pos) > 300.0);
    // it stays while they stand there, and goes by itself as they walk off
    d.p.target = 0x400;
    d.beside(0x400);
    up(&mut d.p, &Win::Merchant);
    d.p.npcw.shop.id = Some(0x400);
    d.frames(30);
    assert!(d.p.floats.is_open(Win::Merchant) && d.p.floats.shop.who == Some(0x400));
    d.walk(6.0);
    assert!(d.p.floats.is_open(Win::Merchant));
    d.walk(60.0);
    assert!(!d.p.floats.is_open(Win::Merchant) && !d.p.floats.is_open(Win::Bags));
    // ---- the bank, by the banker it was opened by though another is targeted since
    d.beside(0x400);
    assert!(d.p.bank_opcode(0x124D, &[]));
    d.p.dump.bank.items.items = vec![net::dump::NetItem { inv_index: 900, ..thing("Snake Scales", 4, 0, 18, 0, 1) }];
    (d.p.dump.player.p34, d.p.dump.player.p38) = (4210, 88_120);
    d.frames(30);
    assert!(d.p.mode == 0 && d.p.floats.vault.who == Some(0x400) && d.p.floats.is_open(Win::Bank) && d.p.floats.is_open(Win::Bags));
    d.p.target = 0x300;
    asked(&mut d);
    let moved = |from: u8, id: u32, n: i64| msg(0x1254, &|w| { w.u32(0x400).u8(from).u32(id).signed(n); });
    let (i, id) = (slot(&d, "Healing Potion"), d.p.dump.inventory.items[slot(&d, "Healing Potion")].inv_index);
    let at = find(&d, Some(Win::Bags), &|a| a == Act::Item(i));
    d.click(at, true);
    assert_eq!(asked(&mut d), vec![moved(0, id, 6)]);
    d.p.bank.state = 0;
    let at = find(&d, Some(Win::Bank), &|a| a == Act::Vault(0));
    d.click(at, false);
    d.typed("5");
    let yes = find(&d, None, &|a| a == Act::Count(count::Do::Yes));
    d.click(yes, false);
    assert_eq!(asked(&mut d), vec![moved(1, 900, 5)]);
    d.p.bank.state = 0;
    let to = mid(rect(&d, Win::Bags));
    d.drag(at, to);
    assert_eq!(asked(&mut d), vec![moved(1, 900, 18)]);
    d.p.bank.state = 0;
    d.frames(1);
    for (act, dir, n, word) in [(shop::Do::Deposit, 0u8, 1000, "1000"), (shop::Do::Withdraw, 1, 88_120, "")] {
        let at = find(&d, Some(Win::Bank), &|a| a == Act::Shop(act));
        d.click(at, false);
        d.typed(word);
        d.key(Typed::Enter);
        assert_eq!(asked(&mut d), vec![msg(0x1255, &|w| { w.u32(0x400).u8(dir).signed(n); })]);
        d.p.bank.state = 0;
        d.frames(1);
    }
    let at = find(&d, Some(Win::Bank), &|a| a == Act::Shop(shop::Do::Page(1)));
    d.click(at, false);
    assert_eq!(asked(&mut d).len(), 1, "the next page said");
    d.key(Typed::Escape);
    assert!(d.p.floats.open.is_empty());
    // ---- a trade: asked, agreed to, filled, accepted, called off
    let mut ask = 0x99u32.to_le_bytes().to_vec();
    ask.extend(0x300u32.to_le_bytes());
    assert!(d.p.npcw_opcode(0x0057, &ask));
    d.frames(2);
    assert!(d.p.mode == 0 && d.p.floats.ask.is_some());
    let yes = find(&d, None, &|a| a == Act::Answer(0));
    d.click(yes, false);
    assert!(d.p.floats.is_open(Win::Trade) && d.p.floats.is_open(Win::Bags));
    let sub = |s: u8| { let mut v = vec![0x56, 0, s]; v.extend(0x99u32.to_le_bytes()); v };
    assert_eq!(asked(&mut d), vec![sub(2)]);
    let (i, id) = (slot(&d, "Silver Ring"), d.p.dump.inventory.items[slot(&d, "Silver Ring")].inv_index);
    let at = find(&d, Some(Win::Bags), &|a| a == Act::Item(i));
    d.click(at, true);
    let put = asked(&mut d);
    assert_eq!((put.len(), &put[0][..7]), (1, &sub(3)[..]));
    // the server says it is in, and the other side is ready
    d.p.npcw.trade_state.add_slot(id, 1);
    d.p.trade_message(crate::trade::TradeMsg::TheyAccepted);
    d.frames(2);
    assert!(d.p.npcw.trade.they_accepted);
    let at = find(&d, Some(Win::Trade), &|a| a == Act::Swap(swap::Do::Tunar));
    d.click(at, false);
    d.typed("75");
    d.key(Typed::Enter);
    assert_eq!(asked(&mut d)[0][..7], sub(5)[..]);
    let at = find(&d, Some(Win::Trade), &|a| a == Act::Swap(swap::Do::Accept(true)));
    d.click(at, false);
    assert_eq!(asked(&mut d), vec![sub(6)]);
    let at = find(&d, Some(Win::Trade), &|a| a == Act::Swap(swap::Do::Accept(false)));
    d.click(at, false);
    assert_eq!(asked(&mut d), vec![sub(7)]);
    let at = find(&d, Some(Win::Trade), &|a| a == Act::Swap(swap::Do::Mine(0)));
    d.click(at, false);
    assert_eq!(asked(&mut d)[0][..7], sub(4)[..]);
    d.key(Typed::Escape);
    assert_eq!(asked(&mut d), vec![sub(1)]);
    assert!(d.p.floats.open.is_empty() && d.p.npcw.trade_state.with == u32::MAX);
    // one waved away with Escape is refused
    assert!(d.p.npcw_opcode(0x0057, &ask));
    d.frames(2);
    d.key(Typed::Escape);
    assert_eq!(asked(&mut d), vec![sub(1)]);
    assert!(d.p.floats.ask.is_none());
    // one the player asked for, taken up by the other
    d.p.trade_message(crate::trade::TradeMsg::Accepted(0x99));
    d.frames(2);
    assert!(d.p.mode == 0 && d.p.floats.is_open(Win::Trade));
    d.p.trade_message(crate::trade::TradeMsg::Done);
    d.frames(2);
    assert!(d.p.floats.open.is_empty());
    asked(&mut d);
    // ---- training
    d.p.start_actions(vec![(0x0302_0000, 0)]);
    d.frames(2);
    assert!(d.p.mode == 0 && d.p.floats.is_open(Win::Training));
    up(&mut d.p, &Win::Training);
    d.p.floats.training.begin();
    d.frames(1);
    let at = find(&d, Some(Win::Training), &|a| a == Act::Train(training::Do::Add(2, 1)));
    d.click(at, false);
    d.click(at, true);
    assert_eq!(d.p.floats.training.add, [0, 0, 6, 0, 0, 0, 0], "one, and five with the right button");
    let at = find(&d, Some(Win::Training), &|a| a == Act::Train(training::Do::Train));
    d.click(at, false);
    d.click(at, false);
    assert_eq!(asked(&mut d), vec![crate::trainer::train_stats(&[0, 0, 6, 0, 0, 0, 0], 12).unwrap()], "sent once");
    (d.p.dump.player.p40, d.p.trainer_refresh) = (6, true);
    d.frames(2);
    assert_eq!((d.p.floats.training.spent(), d.p.floats.training.sent), (0, None));
    d.key(Typed::Escape);
    // ---- the settings
    let opts = |n: &str| crate::options::groups().iter().position(|g| g.0 == n).unwrap();
    d.p.open_options();
    d.frames(2);
    assert!(d.p.mode == 0 && d.p.floats.is_open(Win::Options) && d.p.look_free());
    let at = find(&d, Some(Win::Options), &|a| a == Act::Set(settings::Do::Group(opts("HUD"))));
    d.click(at, false);
    let scale = crate::settings::client().hud_scale;
    let bar = d.p.floats.hits.iter().find_map(|h| match h.act {
        Act::Set(settings::Do::Slide(_, [a, b])) => Some((a, b, (h.rect[1] + h.rect[3]) / 2.0)),
        _ => None,
    }).expect("HUD Size");
    d.drag([bar.0 + 2.0, bar.2], [bar.0 + (bar.1 - bar.0) * 0.6, bar.2]);
    assert_ne!(crate::settings::client().hud_scale, scale);
    // unsaved, it asks; Go Back leaves it up, Undo puts all of it back
    d.key(Typed::Escape);
    assert!(d.p.floats.ask.is_some() && d.p.floats.is_open(Win::Options));
    d.key(Typed::Escape);
    assert!(d.p.floats.ask.is_none() && d.p.floats.is_open(Win::Options));
    d.key(Typed::Escape);
    let at = find(&d, None, &|a| a == Act::Answer(1));
    d.click(at, false);
    assert_eq!((crate::settings::client().hud_scale, d.p.floats.is_open(Win::Options)), (scale, false));
    // saved, it is kept
    d.p.open_options();
    d.frames(2);
    let at = find(&d, Some(Win::Options), &|a| a == Act::Set(settings::Do::Group(opts("Game"))));
    d.click(at, false);
    let at = find(&d, Some(Win::Options), &|a| a == Act::Set(settings::Do::Step(9, 1)));
    d.click(at, false);
    let at = find(&d, Some(Win::Options), &|a| a == Act::Set(settings::Do::Save));
    d.click(at, false);
    assert_eq!(d.p.options.no_loot, 1);
    // a key given to a control, taken off again
    let at = find(&d, Some(Win::Options), &|a| a == Act::Set(settings::Do::Group(opts("Controls"))));
    d.click(at, false);
    let bar = crate::binds::row_named("win_slot11").unwrap();
    let at = mid(d.p.floats.hits.iter().find(|h| h.act == Act::Field).unwrap().rect);
    d.click(at, false);
    d.typed("factions");
    d.key(Typed::Enter);
    let at = find(&d, Some(Win::Options), &|a| a == Act::Set(settings::Do::Bind(bar, 0)));
    d.click(at, false);
    assert!(d.p.capturing().is_some());
    d.p.capture_key("f7");
    d.frames(2);
    let key = |r: usize| crate::settings::with_binds(|b| b.profile_key(r, true).map(str::to_string));
    assert_eq!((d.p.capturing(), key(bar).as_deref()), (None, Some("f7")));
    assert_eq!(Icon::Factions.key().as_deref(), Some("F7"), "said on its icon");
    d.click(at, true);
    assert!(key(bar).is_none_or(|k| k.is_empty()));
    let at = find(&d, Some(Win::Options), &|a| a == Act::Set(settings::Do::Undo));
    d.click(at, false);
    assert_eq!(key(bar).as_deref(), Some("shift+f"));
    // the macros' own page, and back
    let at = find(&d, Some(Win::Options), &|a| a == Act::Set(settings::Do::Group(opts("Macros"))));
    d.click(at, false);
    let at = find(&d, Some(Win::Options), &|a| a == Act::Set(settings::Do::Macros));
    d.click(at, false);
    assert_eq!(d.p.mode, 34);
    d.p.panel_key(132, true);
    d.frames(3);
    assert!(d.p.mode == 0 && d.p.floats.is_open(Win::Options));
    // F1's: straight to the controls
    d.key(Typed::Escape);
    d.p.open_controls();
    d.frames(2);
    assert!(d.p.floats.settings.controls() && d.p.floats.is_open(Win::Options));
    d.key(Typed::Escape);
    // Move HUD: out of the way of it
    d.p.open_options();
    d.frames(2);
    let at = find(&d, Some(Win::Options), &|a| a == Act::Set(settings::Do::Group(opts("HUD"))));
    d.click(at, false);
    let at = find(&d, Some(Win::Options), &|a| a == Act::Set(settings::Do::Step(76, 1)));
    d.click(at, false);
    assert!(crate::hudlayout::unlocked() && d.p.floats.open.is_empty());
    crate::hudlayout::set_unlocked(false);
    marks::testing(&[]);
    crate::settings::testing::reset(false);
}

/// The whole of it by hand: a play on the disc's own files, drawn a frame at a
/// time, pressed and typed at as the window does.
struct Desk {
    p: Play,
    r: render::Renderer,
    w: crate::walker::Walker,
    now: i64,
    lib: esf::Library,
    device: wgpu::Device,
    queue: wgpu::Queue,
}

impl Desk {
    fn new() -> Desk {
        let (mut lib, source, _) = offline_assets();
        crate::settings::testing::reset(false);
        crate::hudlayout::testing_reset();
        crate::settings::set_ui_mode(true).unwrap();
        crate::hudlayout::testing_reset();
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle_from_env());
        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions::default())).unwrap();
        let (device, queue) = pollster::block_on(adapter.request_device(&render::packed::device_descriptor(&adapter))).unwrap();
        let mut r = render::Renderer::new(&device, &queue, render::TARGET_FORMAT);
        let mut p = build();
        p.session.quest_progress.clear();
        p.take_modules(None);
        p.attach_ui(&mut r, &device, &queue, render::TARGET_FORMAT, &lib);
        let scene = source.scene(&lib);
        let (w, _, _) = source.walker(&mut lib, &scene).expect("offline world walker");
        let mut d = Desk { p, r, w, now: 1000, lib, device, queue };
        d.frames(4);
        d
    }
    /// As `frames`, the map's own work with them, as the viewer has them.
    fn maps(&mut self, n: usize) {
        for _ in 0..n {
            self.now += 40;
            let mut g = Gpu { renderer: &mut self.r, device: &self.device, queue: &self.queue };
            self.p.frame_doll(&self.lib, &mut g, self.now, true);
            self.p.hud(self.r.ui.as_mut().expect("disc UI"), &self.w, self.now, glam::Mat4::IDENTITY, SIZE, true);
            self.p.map_frame(&self.w, &self.lib, &self.device, &self.queue, render::TARGET_FORMAT, SIZE, 0.04, [0.0; 4]);
        }
    }
    /// The player walks to `by` from where they are: the walk's own place, as a player's
    /// is (`Play::player`'s stays where the server last put them).
    fn walk(&mut self, by: f32) {
        let p = self.w.cam.walk.phys.position;
        self.w.place([p.x.0 + by, p.y.0, p.z.0], 0.0);
        self.frames(2);
    }
    /// Someone put beside the player.
    fn beside(&mut self, id: u32) {
        let here = self.p.floats.here;
        self.p.entities.slots.iter_mut().flatten().find(|e| e.id == id).unwrap().pos = here;
    }
    fn frames(&mut self, n: usize) {
        for _ in 0..n {
            self.now += 40;
            self.p.hud(self.r.ui.as_mut().expect("disc UI"), &self.w, self.now, glam::Mat4::IDENTITY, SIZE, true);
        }
    }
    fn wait(&mut self, ms: u64) {
        std::thread::sleep(std::time::Duration::from_millis(ms));
        self.frames(2);
    }
    fn point(&mut self, f: [f32; 2]) -> [f32; 2] {
        let at = render::ui::window_from_frame(SIZE, f);
        self.p.chat_moved((at[0] as f64, at[1] as f64), SIZE);
        self.p.spell_hover(Some(at), SIZE);
        self.frames(1);
        at
    }
    /// A click as the window makes one: the press, the let go, the click it was.
    fn click(&mut self, f: [f32; 2], right: bool) {
        let at = self.point(f);
        let c = (at[0] as f64, at[1] as f64);
        if !right {
            if self.p.hud_press(at, SIZE) {
                self.p.hud_release();
                self.frames(3);
                return;
            }
            if self.p.chat_press(c, SIZE, true) {
                let _ = self.p.chat_release();
                self.frames(3);
                return;
            }
        }
        let click = if right { crate::mouse::Click::Right(c.0, c.1) } else { crate::mouse::Click::Target(c.0, c.1) };
        self.p.point(click, SIZE, false);
        self.frames(3);
    }
    fn drag(&mut self, from: [f32; 2], to: [f32; 2]) {
        let a = self.point(from);
        assert!(self.p.hud_press(a, SIZE), "a press at {from:?} is taken");
        for k in 1..=6 {
            let t = k as f32 / 6.0;
            let at = render::ui::window_from_frame(SIZE, [from[0] + (to[0] - from[0]) * t, from[1] + (to[1] - from[1]) * t]);
            self.p.hud_drag(at, SIZE);
            self.p.spell_hover(Some(at), SIZE);
            self.frames(1);
        }
        assert!(self.p.hud_release());
        self.frames(3);
    }
    fn typed(&mut self, s: &str) {
        for c in s.chars() {
            assert!(self.p.extras_key(&crate::extras::field::Typed::Text(c.to_string()), false), "{c} is the field's");
            self.frames(1);
        }
    }
    fn key(&mut self, k: crate::extras::field::Typed) -> bool {
        let took = self.p.extras_key(&k, false);
        self.frames(3);
        took
    }
}

fn mid(r: [f32; 4]) -> [f32; 2] {
    [(r[0] + r[2]) / 2.0, (r[1] + r[3]) / 2.0]
}

/// A party card clicked with an enemy targeted is whom the heals go to, green on
/// its card and named under the target; the player's own frame and the ally's card
/// clicked let them go, and with nobody targeted the card targets as ever.
#[test]
#[ignore = "manual offline GPU interaction test: requires local disc"]
fn a_teammate_clicked_in_a_fight_is_healed_not_targeted() {
    use crate::hudlayout::{self as hud, Piece};
    let mut d = Desk::new();
    let foe = d.p.target;
    assert!(d.p.hostile(foe), "the fixture's enemy");
    let party = hud::drawn(Piece::Group).expect("the party's cards");
    let first = [party[0] + 40.0, party[1] + 8.0];
    let own = hud::drawn(Piece::Player).expect("the player's frame");
    let me = [own[2] - 40.0, (own[1] + own[3]) / 2.0];
    for how in ["again", "myself", "card"] {
        d.click(first, false);
        assert_eq!((d.p.target, d.p.ally_id()), (foe, Some(0x300)), "{how}");
        let card = d.p.ally_card().expect("their card under the target");
        d.click(match how { "again" => first, "myself" => me, _ => mid(card) }, false);
        assert_eq!((d.p.target, d.p.ally_id()), (foe, None), "{how}");
        assert!(d.p.ally_card().is_none());
    }
    d.p.clear_target();
    d.click(first, false);
    assert_eq!((d.p.target, d.p.ally_id()), (0x300, None), "nobody targeted: as ever");
    crate::settings::testing::reset(false);
}

/// Things of each kind in the bags and the bank: `icons` for their pictures.
fn of_all_kinds(p: &mut Play, icons: &[i64]) {
    let make = |from: u32, all: &[(&str, i64, i64, i64)]| -> Vec<net::dump::NetItem> {
        all.iter().enumerate().map(|(k, &(name, wear, p4c, q))| {
            let mut it = net::dump::NetItem { inv_index: from + k as u32, ..thing(name, 40 + k as i64, wear, q, 1, icons[(k * 29 + from as usize) % icons.len()]) };
            (it.item.p4c, it.item.class_mask, it.item.max_hp) = (p4c, 0x7FFF, 0);
            match name {
                n if n.starts_with("Scroll") => (it.item.class_mask, it.item.icon, it.item.icon2) = (1 << 13, -607649328, -607649328),
                "Bronze Bar" | "Spider Silk" | "Leather Gloves Pattern" => it.item.p54 = 1,
                "Klick Key" | "Tattered Order" => it.item.no_trade = 1,
                _ => {}
            }
            it
        }).collect()
    };
    p.dump.inventory.items.retain(|i| i.equip_slot != -1);
    p.dump.inventory.items.extend(make(1, &[("Bone Chips Nobody Wants", -1, 0, 20), ("Runed Bastard Sword", 12, 0, 1), ("Healing Potion", -1, 2, 6), ("Silver Ring", 8, 0, 1), ("Scroll: Frost Bolt", -1, 2, 1), ("Bronze Bar", -1, 0, 14), ("Iron Helm", 1, 0, 1), ("Klick Key", -1, 0, 1), ("Rusty Dagger", 12, 0, 1), ("Studded Boots", 11, 0, 1), ("Raisin Bread", -1, 2, 12), ("Oak Short Bow", 16, 0, 1), ("Round Shield", 13, 0, 1), ("Spider Silk", -1, 0, 18), ("Scroll: Ember", -1, 2, 1)]));
    p.dump.bank.items.items = make(900, &[("Fire Emerald", -1, 0, 3), ("Plate Greaves", 10, 0, 1), ("Yew Staff", 15, 0, 1), ("Leather Gloves Pattern", -1, 0, 2), ("Jade Earring", 3, 0, 1), ("Tattered Order", -1, 0, 1), ("Cracked Fang Nobody Wants", -1, 0, 9), ("Scroll: Sleet", -1, 2, 1), ("Chain Coif", 1, 0, 1), ("Elven Wine", -1, 2, 5), ("Amber Necklace", 4, 0, 1), ("Steel Mace", 12, 0, 1)]);
    (p.dump.player.p34, p.dump.player.p38) = (4210, 88_120);
}

/// The bags and the bank narrowed to a kind and in their orders, by hand; nothing goes to
/// the server for any of it, and nothing is moved.
#[test]
#[ignore = "manual offline GPU interaction test: requires local disc"]
fn the_bags_and_the_bank_by_kind_by_hand() {
    use crate::extras::field::Typed;
    use crate::floats::{Act, kinds::Kind};
    let mut d = Desk::new();
    let icons: Vec<i64> = FIXTURE_SPELLS.iter().map(|s| s.2).collect();
    dress(&mut d.p, &icons);
    (d.p.keyboard, d.p.touched) = (true, false);
    d.p.session.conn = fixture_play().session.conn;
    for w in [Win::Bank, Win::Bags] {
        up(&mut d.p, &w);
    }
    of_all_kinds(&mut d.p, &icons);
    d.frames(3);
    d.p.session.record = Some(Vec::new());
    let kept: Vec<u32> = d.p.dump.inventory.items.iter().map(|i| i.inv_index).collect();
    let find = |d: &Desk, w: Win, act: Act| mid(d.p.floats.hits.iter().rev().find(|h| h.win == Some(w) && h.act == act).unwrap_or_else(|| panic!("{act:?} in {w:?}")).rect);
    let shown = |d: &Desk, w: Win| -> Vec<String> {
        d.p.floats.hits.iter().filter(|h| h.win == Some(w)).filter_map(|h| match h.act {
            Act::Item(i) => Some(d.p.dump.inventory.items[i].item.name.clone()),
            Act::Vault(i) => Some(d.p.dump.bank.items.items[i].item.name.clone()),
            _ => None,
        }).collect()
    };
    assert_eq!(shown(&d, Win::Bags).len(), 15);
    // one kind alone, in the bags; the bank is not narrowed with them
    let at = find(&d, Win::Bags, Act::Kind(Kind::Weapons));
    d.click(at, false);
    assert_eq!(shown(&d, Win::Bags), ["Runed Bastard Sword", "Rusty Dagger", "Oak Short Bow"]);
    assert_eq!(shown(&d, Win::Bank).len(), 12);
    let at = find(&d, Win::Bank, Act::Kind(Kind::Jewelry));
    d.click(at, false);
    assert_eq!(shown(&d, Win::Bank), ["Jade Earring", "Amber Necklace"]);
    // what is shown is what is clicked
    let i = d.p.dump.inventory.items.iter().position(|i| i.item.name == "Oak Short Bow" && i.equip_slot == -1).unwrap();
    let at = find(&d, Win::Bags, Act::Item(i));
    d.click(at, false);
    assert_eq!(d.p.floats.menu.as_ref().map(|m| m.item), Some(d.p.dump.inventory.items[i].inv_index));
    d.key(Typed::Escape);
    // the search within the kind; the same stone again, all of it
    let at = find(&d, Win::Bags, Act::Field);
    d.click(at, false);
    d.typed("rust");
    d.frames(2);
    assert_eq!(shown(&d, Win::Bags), ["Rusty Dagger"]);
    d.p.floats.bags.field.clear();
    d.frames(2);
    let at = find(&d, Win::Bags, Act::Kind(Kind::Weapons));
    d.click(at, false);
    assert_eq!(shown(&d, Win::Bags).len(), 15);
    // an order from its list; a press off the list only puts it away
    let at = find(&d, Win::Bags, Act::Sort);
    d.click(at, false);
    assert!(d.p.floats.bags.sorting.open);
    let off = find(&d, Win::Bags, Act::Kind(Kind::Quest));
    d.click(off, false);
    assert!(!d.p.floats.bags.sorting.open && d.p.floats.bags.sorting.kind == Kind::All);
    d.click(at, false);
    assert!(d.key(Typed::Escape) && !d.p.floats.bags.sorting.open && d.p.floats.is_open(Win::Bags), "Escape the list alone");
    d.click(at, false);
    let by = find(&d, Win::Bags, Act::Order(1));
    d.click(by, false);
    assert_eq!(crate::settings::bag_sort(), crate::bags::Sort::Type);
    assert_eq!(shown(&d, Win::Bags)[..6], ["Runed Bastard Sword", "Rusty Dagger", "Oak Short Bow", "Iron Helm", "Studded Boots", "Round Shield"].map(String::from));
    // down to the last of it
    for _ in 0..30 {
        d.p.floats.bags.scroll(1);
        d.frames(1);
    }
    assert_eq!(shown(&d, Win::Bags).last().map(String::as_str), Some("Bone Chips Nobody Wants"));
    let at = find(&d, Win::Bank, Act::Sort);
    d.click(at, false);
    let by = find(&d, Win::Bank, Act::Order(4));
    d.click(by, false);
    assert_eq!((crate::settings::bank_sort(), shown(&d, Win::Bank)), (crate::bank::Sort::ZA, vec!["Jade Earring".to_string(), "Amber Necklace".into()]));
    // nothing sent, nothing moved; closed and opened, whole again
    assert!(d.p.session.record.as_ref().unwrap().iter().all(|m| ![61u16, 0x1254, 0x3E].contains(&u16::from_le_bytes([m.1[0], m.1[1]]))));
    assert_eq!(d.p.dump.inventory.items.iter().map(|i| i.inv_index).collect::<Vec<_>>(), kept);
    d.p.floats.close(Win::Bank);
    assert_eq!(d.p.floats.vault.sorting, Default::default());
    crate::settings::testing::reset(false);
}

/// The coin over the bags and the bank by hand: what a shop pays on every card, or on none,
/// kept as it is left; a merchant's own ware has its price already, and nothing is asked of
/// the server for any of it.
#[test]
#[ignore = "manual offline GPU interaction test: requires local disc"]
fn the_shop_prices_by_hand() {
    use crate::extras::shelf::thousands;
    use crate::floats::Act;
    let mut d = Desk::new();
    let icons: Vec<i64> = FIXTURE_SPELLS.iter().map(|s| s.2).collect();
    dress(&mut d.p, &icons);
    (d.p.keyboard, d.p.touched) = (true, false);
    d.p.session.conn = fixture_play().session.conn;
    for w in [Win::Bank, Win::Bags] {
        up(&mut d.p, &w);
    }
    of_all_kinds(&mut d.p, &icons);
    d.frames(3);
    d.p.session.record = Some(Vec::new());
    let find = |d: &Desk, w: Win, act: Act| mid(d.p.floats.hits.iter().rev().find(|h| h.win == Some(w) && h.act == act).unwrap_or_else(|| panic!("{act:?} in {w:?}")).rect);
    let said = |d: &Desk, act: Act| -> Vec<String> {
        let h = *d.p.floats.hits.iter().rev().find(|h| h.act == act).unwrap();
        let vui = &d.p.hud.as_ref().unwrap().0;
        d.p.float_tip(vui, Some(h)).unwrap().lines.into_iter().map(|l| l.0).collect()
    };
    let price = |l: &[String]| l.iter().filter(|s| s.starts_with("Shop price")).cloned().collect::<Vec<_>>();
    let i = d.p.dump.inventory.items.iter().position(|i| i.item.name == "Healing Potion" && i.equip_slot == -1).unwrap();
    let (n, v) = (d.p.dump.inventory.items[i].quantity, d.p.dump.inventory.items[i].item.value);
    assert!(n > 1 && price(&said(&d, Act::Item(i))).is_empty() && said(&d, Act::Worth) == ["Show shop prices on tooltips"]);
    let at = find(&d, Win::Bags, Act::Worth);
    d.click(at, false);
    assert!(crate::settings::client().shop_prices && said(&d, Act::Worth) == ["Hide shop prices on tooltips"]);
    assert_eq!(price(&said(&d, Act::Item(i))), [format!("Shop price: {}, {} each", thousands(n * v), thousands(v))]);
    assert_eq!(price(&said(&d, Act::Vault(1))).len(), 1);
    // what is only read of, by the list; and a merchant's own ware
    let read = net::dump::NetItem { quantity: 1, item: net::dump::Item { name: "Sublime Belt".into(), rent: 1, ..Default::default() }, ..Default::default() };
    let card = |ware: bool| d.p.lines_told(&d.p.hud.as_ref().unwrap().0, &read, false, ware).into_iter().map(|l| l.0).collect::<Vec<_>>();
    assert_eq!((price(&card(false)), price(&card(true))), (vec!["Shop price: 8,647".to_string()], vec![]));
    // the bank's coin is the same one
    let at = find(&d, Win::Bank, Act::Worth);
    d.click(at, false);
    assert!(!crate::settings::client().shop_prices && price(&said(&d, Act::Item(i))).is_empty());
    assert!(d.p.session.record.as_ref().unwrap().iter().all(|m| ![0x4A_u16, 0x4B, 0x4C, 0x1205].contains(&u16::from_le_bytes([m.1[0], m.1[1]]))));
    crate::settings::testing::reset(false);
}

/// The coin, and the shop's price on a card, for the eye.
#[test]
#[ignore = "manual offline GPU fixture: requires local disc and output directory"]
fn offline_shop_prices_png() {
    use crate::floats::Act;
    // where the coin and the first of the things lie
    let (coin, first) = {
        let mut d = Desk::new();
        let icons: Vec<i64> = FIXTURE_SPELLS.iter().map(|s| s.2).collect();
        dress(&mut d.p, &icons);
        for w in [Win::Bank, Win::Bags] {
            up(&mut d.p, &w);
        }
        of_all_kinds(&mut d.p, &icons);
        d.frames(3);
        let at = |f: &dyn Fn(Act) -> bool| mid(d.p.floats.hits.iter().find(|h| h.win == Some(Win::Bags) && f(h.act)).unwrap().rect);
        (at(&|a| a == Act::Worth), at(&|a| matches!(a, Act::Item(_))))
    };
    let (mut lib, src, out) = offline_assets();
    crate::settings::testing::reset(false);
    crate::settings::set_ui_mode(true).unwrap();
    let kept = crate::settings::client();
    let icons = item_icons(&lib);
    for (name, theme) in [("", kept.theme), ("-slate", crate::skin::stone::Theme::Slate)] {
        for (n, on, at) in [("off", false, Some(coin)), ("on", true, Some(coin)), ("card", true, Some(first)), ("least", true, None)] {
            crate::settings::set_client(kept.stone_with(|s| (s.theme, s.shop_prices) = (theme, on)));
            let mut p = build();
            dress(&mut p, &icons);
            for w in [Win::Bank, Win::Bags] {
                up(&mut p, &w);
            }
            of_all_kinds(&mut p, &icons);
            p.dump.inventory.items.iter_mut().for_each(|i| i.item.rent = 1);
            if n == "card" {
                let mut lots = crate::extras::prices::Sheaf::default();
                for (k, i) in p.dump.inventory.items.iter().enumerate() {
                    lots.add(&[net::dump::AuctionItem { lot_id: k as i64 + 1, quantity: 1, p2f8: i.item.value * 7 + 5, item: i.item.clone(), ..Default::default() }], true, &|_| false);
                }
                p.extras.prices.at(&crate::settings::server().unwrap_or_default());
                p.extras.prices.take(&lots, crate::extras::prices::Whole::All, crate::extras::prices::clock() - 7300);
            }
            p.extras.float_at = at;
            if at.is_none() {
                for (w, at) in [(Win::Bags, [0.9, 0.7]), (Win::Bank, [0.2, 0.4])] {
                    p.floats.place(w);
                    p.floats.places.insert(w, crate::floats::Place { at, percent: 100, size: Some(w.least()) });
                }
            }
            take(&mut lib, &src, &out, &format!("shop-{n}{name}"), 1500, p);
        }
    }
    crate::settings::testing::reset(false);
}

/// The kinds and the orders for the eye.
#[test]
#[ignore = "manual offline GPU fixture: requires local disc and output directory"]
fn offline_kinds_png() {
    use crate::floats::kinds::Kind;
    let (mut lib, src, out) = offline_assets();
    crate::settings::testing::reset(false);
    crate::settings::set_ui_mode(true).unwrap();
    let kept = crate::settings::client();
    let icons = item_icons(&lib);
    for (name, theme) in [("", kept.theme), ("-slate", crate::skin::stone::Theme::Slate)] {
        let set = |bags: crate::bags::Sort, bank: crate::bank::Sort| {
            let mut c = kept.stone_with(|s| s.theme = theme);
            (c.bag_sort, c.bank_sort) = (bags, bank);
            crate::settings::set_client(c);
        };
        let both = || {
            let mut p = build();
            dress(&mut p, &icons);
            for w in [Win::Bank, Win::Bags] {
                up(&mut p, &w);
            }
            of_all_kinds(&mut p, &icons);
            p
        };
        let mut shot = |n: &str, p: Play| take(&mut lib, &src, &out, &format!("kinds-{n}{name}"), 1500, p);
        use crate::{bags, bank};
        set(bags::Sort::Pack, bank::Sort::Bank);
        shot("all", both());
        let mut p = both();
        p.floats.bags.sorting.kind = Kind::Weapons;
        p.floats.vault.sorting = crate::floats::kinds::Sorting { kind: Kind::All, open: true };
        shot("weapons", p);
        set(bags::Sort::Type, bank::Sort::Type);
        shot("parts", both());
        let mut p = both();
        for w in [Win::Bags, Win::Bank] {
            p.floats.place(w);
            let at = if w == Win::Bags { [0.9, 0.7] } else { [0.2, 0.4] };
            p.floats.places.insert(w, crate::floats::Place { at, percent: 100, size: Some(w.least()) });
        }
        p.floats.bags.sorting.kind = Kind::Quest;
        shot("least", p);
    }
    crate::settings::testing::reset(false);
}

/// The pet's buttons by hand: beside its card wherever that is, on its other side at the
/// screen's edge; dragged off by their own handle the card stays, and the card moved they
/// do; hidden from their own menu.
#[test]
#[ignore = "manual offline GPU interaction test: requires local disc"]
fn the_pets_buttons_move_alone_by_hand() {
    use crate::floats::Act;
    use crate::hudlayout::{self as hud, Piece};
    let mut d = Desk::new();
    (d.p.keyboard, d.p.touched) = (true, false);
    let near = |a: [f32; 4], b: [f32; 4]| a.iter().zip(b).all(|(a, b)| (a - b).abs() < 1.5);
    let both = || (hud::drawn(Piece::Pet).expect("the pet's card"), hud::drawn(Piece::PetBar).expect("its buttons"));
    let beside = |(pet, bar): ([f32; 4], [f32; 4])| (0.0..6.0).contains(&(bar[0] - pet[2])) && (bar[1] - pet[1]).abs() < 1.5 && (bar[3] - pet[3]).abs() < 1.5;
    assert!(beside(both()), "{:?}", both());
    let (pet, bar) = both();
    d.point(mid(bar));
    d.wait(420);
    let (piece, mover, ..) = hud::testing_handles().expect("handles");
    assert_eq!(piece, Piece::PetBar);
    d.drag(mover, [mover[0] + 90.0, mover[1] + 70.0]);
    let (still, went) = both();
    assert!(near(still, pet) && near(went, [bar[0] + 90.0, bar[1] + 70.0, bar[2] + 90.0, bar[3] + 70.0]), "{still:?} {went:?}");
    // its buttons are where it is, and the card moved leaves them
    assert!(crate::extras::petbar::testing_hits().iter().all(|r| r[0] >= went[0] && r[3] <= went[3]));
    hud::testing_put(Piece::Pet, [70.0, 120.0]);
    d.frames(3);
    assert!(near(both().1, went) && !near(both().0, pet));
    // put back they go with it, at any size, and never off the screen
    hud::reset_piece(Piece::PetBar);
    d.frames(3);
    assert!(beside(both()), "{:?}", both());
    hud::set_piece_scale_percent(Piece::Pet, 150);
    d.frames(3);
    let (p, b) = both();
    assert!((0.0..7.0).contains(&(b[0] - p[2])) && (b[1] - p[1]).abs() < 1.5, "{p:?} {b:?}");
    hud::set_piece_scale_percent(Piece::Pet, 100);
    hud::testing_put(Piece::Pet, [2000.0, 120.0]);
    d.frames(4);
    let (p, b) = both();
    assert!((0.0..6.0).contains(&(p[0] - b[2])), "on its other side: {p:?} {b:?}");
    hud::reset_piece(Piece::Pet);
    d.frames(3);
    let at = mid(crate::extras::petbar::testing_hits()[1]);
    d.click(at, true);
    let yes = mid(d.p.floats.hits.iter().rev().find(|h| h.act == Act::Answer(0)).expect("asked").rect);
    d.click(yes, false);
    assert!(!crate::settings::client().pet_buttons && hud::drawn(Piece::PetBar).is_none() && hud::drawn(Piece::Pet).is_some());
    crate::settings::testing::reset(false);
}

/// The compass by hand: on the minimap's corner and as large as the map makes it, until it
/// is dragged off by its own handle; then where it was put, whatever becomes of the map;
/// a click on it opens the map, and one on the class's emblem does not; put back, it rides
/// again; the same in either theme.
#[test]
#[ignore = "manual offline GPU interaction test: requires local disc"]
fn the_compass_moves_alone_by_hand() {
    use crate::hudlayout::{self as hud, Piece};
    use crate::mouse::Click;
    let mut d = Desk::new();
    (d.p.keyboard, d.p.touched) = (true, false);
    let near = |a: [f32; 4], b: [f32; 4]| a.iter().zip(b).all(|(a, b)| (a - b).abs() < 1.6);
    let by = |r: [f32; 4], x: f32, y: f32| [r[0] + x, r[1] + y, r[2] + x, r[3] + y];
    let at = |p: Piece| hud::drawn(p).unwrap_or_else(|| panic!("{p:?} is not there"));
    let wide = |r: [f32; 4]| r[2] - r[0];
    let rides = |d: &Desk| {
        let (c, m) = (mid(hud::drawn(Piece::Compass).unwrap()), hud::drawn(Piece::Minimap).unwrap());
        let k = wide(m) / 118.0;
        assert!((c[0] - m[0] - 8.0 * k).abs() < 2.5 && (c[1] - m[1] - 10.0 * k).abs() < 3.5, "{c:?} {m:?} {}", d.now);
    };
    rides(&d);
    let small = wide(at(Piece::Compass));
    hud::set_piece_scale_percent(Piece::Minimap, 150);
    d.frames(4);
    rides(&d);
    let (dial, map) = (at(Piece::Compass), at(Piece::Minimap));
    assert!((wide(dial) / small - 1.5).abs() < 0.03, "{} {small}", wide(dial));
    // a press on its handle alone does not take it off
    let grab = |d: &mut Desk, r: [f32; 4]| {
        d.point(mid(r));
        d.wait(420);
        let (piece, mover, corner, way) = hud::testing_handles().expect("handles");
        assert_eq!(piece, Piece::Compass);
        (mover, corner, way)
    };
    let (mover, ..) = grab(&mut d, dial);
    d.drag(mover, mover);
    assert!(!hud::placed(Piece::Compass));
    // off it, as large as it was, and the map where it was
    d.drag(mover, [mover[0] - 150.0, mover[1] + 120.0]);
    let gone = by(dial, -150.0, 120.0);
    assert!(hud::placed(Piece::Compass) && near(at(Piece::Compass), gone) && near(at(Piece::Minimap), map), "{:?} {gone:?}", at(Piece::Compass));
    hud::set_piece_scale_percent(Piece::Minimap, 100);
    hud::testing_put(Piece::Minimap, [-40.0, 60.0]);
    d.frames(3);
    assert!(near(at(Piece::Compass), gone));
    let kept = crate::settings::client();
    crate::settings::set_client(crate::settings::ClientOptions { minimap: false, ..kept });
    d.frames(3);
    assert!(near(at(Piece::Compass), gone) && hud::drawn(Piece::Minimap).is_none());
    // it opens the map; the emblem, where the compass is in the game's own frame, does not
    let press = |d: &mut Desk, f: [f32; 2]| {
        let w = render::ui::window_from_frame(SIZE, f);
        d.p.point(Click::Target(f64::from(w[0]), f64::from(w[1])), SIZE, false);
        std::mem::replace(&mut d.p.map.open, false)
    };
    assert!(press(&mut d, mid(gone)));
    let me = at(Piece::Player);
    let k = crate::settings::client().hud_scale as f32 / 100.0;
    assert!(!press(&mut d, [me[0] + 24.0 * k, me[1] + 38.0 * k]));
    // sized by its corner, where it is
    let (_, corner, way) = grab(&mut d, gone);
    d.drag(corner, [corner[0] + way[0] * 20.0, corner[1] + way[1] * 20.0]);
    assert!(wide(at(Piece::Compass)) > wide(gone) + 12.0);
    // put back: with no map to ride on it is in the player's frame, and with one on that
    hud::reset();
    d.frames(3);
    let (c, me) = (at(Piece::Compass), at(Piece::Player));
    assert!((wide(c) - small).abs() < 0.5 && c[0] >= me[0] - 0.5 && c[3] <= me[3] + 0.5 && c[0] < me[0] + 6.0, "{c:?} {me:?}");
    crate::settings::set_client(kept);
    d.frames(3);
    rides(&d);
    // and the Slate theme has it where Stone does
    crate::skin::stone::as_if(false, || {
        d.frames(4);
        rides(&d);
        let (c, map) = (at(Piece::Compass), at(Piece::Minimap));
        let (mover, ..) = grab(&mut d, c);
        d.drag(mover, [mover[0] - 200.0, mover[1] + 150.0]);
        assert!(near(at(Piece::Compass), by(c, -200.0, 150.0)) && near(at(Piece::Minimap), map), "{:?} {c:?}", at(Piece::Compass));
    });
    hud::reset();
    crate::settings::testing::reset(false);
}

/// The compass on the minimap, alone, larger, and with no minimap, for the eye.
#[test]
#[ignore = "manual offline GPU fixture: requires local disc and output directory"]
fn offline_compass_png() {
    use crate::hudlayout::{self as hud, Piece};
    let (mut lib, src, out) = offline_assets();
    crate::settings::testing::reset(false);
    crate::settings::set_ui_mode(true).unwrap();
    let kept = crate::settings::client();
    for (name, theme) in [("", kept.theme), ("-slate", crate::skin::stone::Theme::Slate)] {
        crate::settings::set_client(kept.stone_with(|s| s.theme = theme));
        let mut shot = |n: &str| take(&mut lib, &src, &out, &format!("compass-{n}{name}"), 1500, build());
        shot("rides");
        hud::testing_put(Piece::Compass, [330.0, 40.0]);
        shot("alone");
        hud::set_piece_scale_percent(Piece::Compass, 170);
        crate::settings::set_client(crate::settings::ClientOptions { minimap: false, ..crate::settings::client() });
        shot("large");
        hud::reset();
        shot("frame");
    }
    crate::settings::testing::reset(false);
}

/// The party's cards with each one's emblem, what is said of who is under the mouse, one
/// dead, one whose class is not known, and the pet's buttons beside its card, put
/// elsewhere, and gone; in both themes.
#[test]
#[ignore = "manual offline GPU fixture: requires local disc and output directory"]
fn offline_party_png() {
    use crate::hudlayout::{self as hud, Piece};
    let (mut lib, src, out) = offline_assets();
    crate::settings::testing::reset(false);
    crate::settings::set_ui_mode(true).unwrap();
    let kept = crate::settings::client();
    let party = || {
        let mut p = build();
        for (id, name, class, hp) in [(0x302, "Mirelda", 3, 200), (0x303, "Halvor", 5, 0), (0x304, "Thornwickle of the Long Name", 11, 90)] {
            p.group.members.push(crate::group::Member { id, name: name.into(), active: true, hp_known: 1, hp, ..Default::default() });
            let c = net::entity::Creature { name: name.into(), p256: 2, class, level: 40, ..Default::default() };
            *p.entities.slots.iter_mut().find(|s| s.is_none()).unwrap() = Some(net::entity::Entity { id, kind: net::entity::TYPE_CREATURE, p19: hp, creature: Some(c), ..Default::default() });
        }
        p
    };
    for (name, theme) in [("", kept.theme), ("-slate", crate::skin::stone::Theme::Slate)] {
        crate::settings::set_client(kept.stone_with(|s| s.theme = theme));
        let mut shot = |n: &str, p: Play| take(&mut lib, &src, &out, &format!("party-{n}{name}"), 1500, p);
        crate::extras::petbar::testing_reset();
        shot("cards", party());
        let group = hud::drawn(Piece::Group).unwrap_or_default();
        let mut p = party();
        let at = render::ui::window_from_frame(SIZE, [group[0] + 60.0, group[1] + 8.0]);
        p.pointer = Some((f64::from(at[0]), f64::from(at[1])));
        shot("hover", p);
        hud::testing_put(Piece::PetBar, [130.0, 90.0]);
        shot("moved", party());
        hud::reset_piece(Piece::PetBar);
        crate::settings::set_client(kept.stone_with(|s| (s.theme, s.pet_buttons) = (theme, false)));
        shot("off", party());
    }
    crate::extras::petbar::testing_reset();
    crate::settings::testing::reset(false);
}

/// Prepare by hand: from a weapon's menu and by letting go of it on the Equipment
/// Switch; the server asked for the set once the weapon is in hand, and not before.
#[test]
#[ignore = "manual offline GPU interaction test: requires local disc"]
fn a_weapon_is_prepared_by_hand() {
    use crate::extras::field::Typed;
    use crate::floats::{Act, Do, Win, prepare};
    use crate::hudlayout::{self as hud, Piece};
    let mut d = Desk::new();
    let icons: Vec<i64> = FIXTURE_SPELLS.iter().map(|s| s.2).collect();
    dress(&mut d.p, &icons);
    // the login's own connection, for what is sent to be seen
    d.p.session.conn = fixture_play().session.conn;
    (d.p.keyboard, d.p.touched) = (true, false);
    let slot = |d: &Desk, name: &str| d.p.dump.inventory.items.iter().position(|i| i.item.name == name).unwrap();
    let asked = |d: &mut Desk| std::mem::take(d.p.session.record.get_or_insert_with(Vec::new)).into_iter().map(|m| m.1).filter(|m| m.len() > 1 && matches!(u16::from_le_bytes([m[0], m[1]]), 62 | 0x21 | 10)).collect::<Vec<_>>();
    let find = |d: &Desk, act: Act| mid(d.p.floats.hits.iter().rev().find(|h| h.act == act).unwrap_or_else(|| panic!("{act:?}")).rect);
    let menu = |d: &mut Desk, name: &str| {
        let at = find(d, Act::Item(slot(d, name)));
        d.click(at, false);
        d.p.floats.menu.as_ref().expect("its menu").rows.iter().position(|r| r.1 == Do::Prepare)
    };
    let put_on = |id: u32| { let mut w = net::stream::Writer::op(62); w.u32(id); w.data };
    let made = |k: u8, name: &str| { let mut w = net::stream::Writer::op(0x21); w.u8(k).wide(name); w.data };
    for i in &mut d.p.dump.inventory.items {
        (i.item.level_req, i.item.wear_slot) = (0, if i.item.name == "Oak Short Bow" { 16 } else { i.item.wear_slot });
    }
    up(&mut d.p, &Win::Bags);
    d.frames(3);
    // a server without the sets has no such bar
    d.p.gear = Default::default();
    d.frames(2);
    assert_eq!(menu(&mut d, "Rusty Dagger"), None);
    d.key(Typed::Escape);
    d.p.gear.set(0, String::new(), u32::MAX, u32::MAX);
    d.frames(2);
    // not a cloak's
    assert_eq!(menu(&mut d, "Traveler's Cloak"), None);
    d.key(Typed::Escape);
    asked(&mut d);
    let n = menu(&mut d, "Rusty Dagger").expect("Prepare on a weapon's menu");
    let at = find(&d, Act::Row(n));
    d.click(at, false);
    assert!(d.p.floats.prepare.is_some() && d.p.extras_typing() && d.p.look_free());
    // the keys are the name's; the second slot clicked; Never Mind lets it be
    d.typed("Stab");
    let at = find(&d, Act::Prepare(prepare::Do::Slot(1)));
    d.click(at, false);
    let q = d.p.floats.prepare.clone().unwrap();
    assert_eq!((q.slot, q.called().as_deref()), (1, Some("Stab")));
    let i = slot(&d, "Rusty Dagger");
    let (key, of) = (d.p.dump.inventory.items[i].inv_index, d.p.dump.inventory.items[i].item.id as u32);
    let at = find(&d, Act::Prepare(prepare::Do::Yes));
    d.click(at, false);
    let sent = asked(&mut d);
    assert!(d.p.floats.prepare.is_none() && sent.len() == 1 && sent[0].starts_with(&put_on(key)), "put on, and nothing else yet: {sent:?}");
    crate::inventory::equip(&mut d.p.dump.inventory, i, 14);
    d.frames(2);
    assert_eq!(asked(&mut d), vec![made(1, "Stab")]);
    d.p.gear.set(1, "Stab".into(), of, u32::MAX);
    d.frames(2);
    assert!(d.p.floats.making.is_none() && d.p.gear.icon(1, &d.p.dump.inventory) != -1);
    // let go of on the bar's third: that one asked about, Enter takes it
    let bar = hud::drawn(Piece::EquipmentBar).expect("the Equipment Switch");
    let cell = |k: f32| [bar[0] + (bar[2] - bar[0]) * (k + 0.5) / 5.0, (bar[1] + bar[3]) / 2.0];
    let from = find(&d, Act::Item(slot(&d, "Oak Short Bow")));
    d.drag(from, cell(2.0));
    let q = d.p.floats.prepare.clone().expect("asked about");
    assert_eq!((q.slot, q.called().as_deref()), (2, Some("Oak Short Bow")));
    d.key(Typed::Enter);
    asked(&mut d);
    // never put on: said, and no set made of what is in hand instead
    d.wait(3600);
    assert!(d.p.floats.making.is_none() && asked(&mut d).is_empty());
    // a cloak there, or a weapon on bare hands: neither, and not dropped in the world
    let from = find(&d, Act::Item(slot(&d, "Traveler's Cloak")));
    d.drag(from, cell(0.0));
    assert!(d.p.floats.prepare.is_none() && d.p.floats.ask.is_none());
    let from = find(&d, Act::Item(slot(&d, "Oak Short Bow")));
    d.drag(from, cell(4.0));
    assert!(d.p.floats.prepare.is_none() && d.p.floats.ask.is_none());
    // Escape lets it be, the bags still up
    d.drag(from, cell(3.0));
    assert!(d.p.floats.prepare.is_some() && d.key(Typed::Escape));
    assert!(d.p.floats.prepare.is_none() && d.p.floats.is_open(Win::Bags) && asked(&mut d).is_empty());
    crate::settings::testing::reset(false);
}

/// The offence and the defence on the character: the masteries' the server sent, a
/// buff's by its words, gone as it goes; pointed at, where each is from and what the
/// server says it comes to.
#[test]
#[ignore = "manual offline GPU interaction test: requires local disc"]
fn the_combat_mods_by_hand() {
    use crate::floats::{Act, Win};
    let mut d = Desk::new();
    d.p.session.buffs_offer = true;
    d.p.session.agree_buffs(true);
    d.frames(2);
    d.p.floats.raise(Win::Character);
    d.frames(2);
    let tip = |d: &mut Desk, n: usize| -> String {
        let at = d.p.floats.hits.iter().find(|h| h.act == Act::Mod(n)).expect("its row").rect;
        d.point(mid(at));
        d.frames(1);
        let t = d.p.floats.tip.clone().expect("said");
        format!("{}|{}", t.title, t.lines.iter().map(|l| l.0.as_str()).collect::<Vec<_>>().join("|"))
    };
    let t = tip(&mut d, 0);
    assert!(t.starts_with("Offense Mod|None yet") && !t.contains("You hit for"), "{t}");
    modified(&mut d.p);
    d.frames(2);
    assert_eq!([d.p.combat_mods().of(0), d.p.combat_mods().of(1)], [6, -2]);
    let t = tip(&mut d, 0);
    for s in ["+4 from class masteries", "+2 from Hero's Mantle", "were 6 levels lower", "You hit for: 118-306"] {
        assert!(t.contains(s), "{s}: {t}");
    }
    let t = tip(&mut d, 1);
    for s in ["Defense Mod", "-2 from class masteries", "were 2 levels higher", "They hit for: 42-171"] {
        assert!(t.contains(s), "{s}: {t}");
    }
    assert!(!t.contains("Mantle"));
    d.p.session.buffs.clear();
    assert_eq!(d.p.combat_mods().of(0), 4, "the buff over with");
    // a spell the player has says it in the server's own words, before the guide's
    let id = *d.p.abilities.keys().next().unwrap();
    let a = d.p.abilities.get_mut(&id).unwrap();
    a.desc = "Self, Increase Offensive Mod by 3, 30min".into();
    let line = net::buffs::Line { whose: net::buffs::ON_PLAYER, name: a.name.clone(), left_ms: 60_000, ..Default::default() };
    d.p.session.buffs = vec![net::buffs::Line { whose: net::buffs::ON_PET, name: "Hero's Mantle".into(), ..line.clone() }, line];
    d.p.session.buffs_at = d.p.session.now();
    assert_eq!(d.p.combat_mods().of(0), 7, "and the pet's is not the player's");
    crate::settings::testing::reset(false);
}

/// What the player has on the target is under its frame as long as it lasts, the
/// ally's card under that; with the frame at the screen's foot it is over it, and the
/// frame stays where it was put.
/// What attacks on sight, in the world: a red name, a white one, a friend's green and one
/// not looked at yet, with the target's frame, and the mouse on another.
#[test]
#[ignore = "manual offline GPU fixture: requires local disc and output directory"]
fn offline_what_attacks_png() {
    const WOLF: u32 = 0x30F8_E15A;
    const BEAR: u32 = 0x1517_DBC3;
    let (mut lib, src, out) = offline_assets();
    crate::settings::testing::reset(false);
    crate::settings::set_ui_mode(true).unwrap();
    for f in ["CHAR.ESF"] {
        if lib.file_named(f).is_none() {
            lib.add(f, esf::Container::open(crate::disc(None).unwrap().read(f).unwrap()).unwrap());
        }
    }
    let scene = src.scene(&lib);
    let (w, _, _) = src.walker(&mut lib, &scene).expect("offline world walker");
    let (at, eye) = (glam::Vec3::from(w.cam.walk.phys.position.to_array()), glam::Vec3::from(w.eye_position()));
    let fwd = glam::Vec3::new(at.x - eye.x, 0.0, at.z - eye.z).normalize();
    let side = fwd.cross(glam::Vec3::Y);
    for (name, face, con, target, hover) in [("attacks", 0, 1, 0x200, None), ("low", 0, 5, 0x200, None), ("neutral", 2, 3, 0x202, None), ("friend", 4, 2, 0x203, None), ("hover", 0, 1, 0x203, Some((1200.0, 570.0))), ("hover-unknown", 0, 1, 0x203, Some((1880.0, 540.0))), ("hover-player", 0, 1, 0x200, Some((1200.0, 570.0)))] {
        let mut p = build();
        p.dump.player.name = "Tarynjopy".into();
        p.group = Default::default();
        p.pet_id = u32::MAX;
        p.session.quest_progress.clear();
        let mob = |id: u32, name: &str, model: u32, x: f32, z: f32| {
            let pos = (at + side * x + fwd * z).to_array();
            net::entity::Entity { id, kind: net::entity::TYPE_CREATURE, p18: 1, p19: 255, model, drawn_model: model, scale: 1.0, pos, actor_pos: pos, creature: Some(net::entity::Creature { name: name.into(), level: 34, ..Default::default() }), ..Default::default() }
        };
        for (slot, e) in [mob(0x200, "goblin novice", WOLF, -3.4, 5.0), mob(0x201, "goblin novice", WOLF, -0.9, 9.0), mob(0x202, "Forest Bear", BEAR, 1.6, 6.5), mob(0x203, "Grizzly pygmy", BEAR, 4.0, 7.5), mob(0x204, "Strange Wolf", WOLF, 6.0, 9.0)].into_iter().enumerate() {
            p.entities.slots[slot + 1] = Some(e);
        }
        if name == "hover-player" {
            for (n, class) in [(1, 9), (2, 5), (3, 3), (4, 13), (5, 0)] {
                let e = p.entities.slots[n].as_mut().unwrap();
                (e.model, e.drawn_model) = (BEAR, BEAR);
                let c = e.creature.as_mut().unwrap();
                (c.name, c.p256, c.class) = ("Vaelstor".into(), 2, class);
            }
        }
        p.target = target;
        p.target_info = Some(if hover.is_some() { 4 } else { face });
        p.rings.con = Some(con);
        let world = p.player.world;
        p.extras.tempers.at_level(p.dump.player.level as i64);
        for (n, t) in [("goblin novice", 0), ("Forest Bear", 2), ("Grizzly pygmy", 4)] {
            p.extras.tempers.saw(n, 34, world, Temper::of(t, Some(1)));
        }
        p.pointer = hover;
        take(&mut lib, &src, &out, &format!("temper-{name}"), 1500, p);
    }
}

/// The target's brackets and health bar under what is up over them: the menus a page
/// each, a pop-up window, and as they are in play; in both themes.
#[test]
#[ignore = "manual offline GPU fixture: requires local disc and output directory"]
fn offline_marks_under_menus_png() {
    let (mut lib, src, out) = offline_assets();
    crate::settings::testing::reset(false);
    crate::settings::set_ui_mode(true).unwrap();
    if lib.file_named("CHAR.ESF").is_none() {
        lib.add("CHAR.ESF", esf::Container::open(crate::disc(None).unwrap().read("CHAR.ESF").unwrap()).unwrap());
    }
    let scene = src.scene(&lib);
    let (w, _, _) = src.walker(&mut lib, &scene).expect("offline world walker");
    let (at, eye) = (glam::Vec3::from(w.cam.walk.phys.position.to_array()), glam::Vec3::from(w.eye_position()));
    let pos = (at + glam::Vec3::new(at.x - eye.x, 0.0, at.z - eye.z).normalize() * 4.0).to_array();
    let stone = crate::settings::client();
    for theme in [crate::skin::stone::Theme::Stone, crate::skin::stone::Theme::Slate] {
        crate::settings::set_client(stone.clone().stone_with(|s| s.theme = theme));
        for name in ["play", "play-nobox", "recipes", "experiment", "record", "bestiary", "bags"] {
            crate::settings::set_client(crate::settings::client().stone_with(|s| s.target_box = name != "play-nobox"));
            let mut p = build();
            p.session.conn = fixture_play().session.conn;
            p.entities.slots[1] = Some(net::entity::Entity { id: 0x200, kind: net::entity::TYPE_CREATURE, p18: 1, p19: 255, model: 0x30F8_E15A, drawn_model: 0x30F8_E15A, scale: 1.0, pos, actor_pos: pos, creature: Some(net::entity::Creature { name: "goblin novice".into(), level: 34, ..Default::default() }), ..Default::default() });
            p.target = 0x200;
            (p.session.combat_record, p.session.bestiary) = (true, true);
            match name {
                "recipes" => p.craft_outs.push(crate::craft::CraftOut::OpenRecipe(2)),
                "experiment" => p.craft_outs.push(crate::craft::CraftOut::OpenExperiment),
                "record" => {
                    assert!(p.record_action(crate::record::MSG_RECORD));
                    p.record_data(&crate::record::tests::body("Tarin", &[(0, "Duels", ""), (1, "Won", "5"), (1, "Lost", "2")]));
                }
                "bestiary" => {
                    assert!(p.bestiary_action(crate::bestiary::MSG_BESTIARY));
                    p.bestiary_data(&crate::bestiary::tests::body(0, 2, 3, &[(0, "Freeport", ""), (1, "rat", "met Nov 3")]));
                }
                "bags" => {
                    up(&mut p, &Win::Bags);
                    p.floats.places.insert(Win::Bags, crate::floats::Place { at: [0.5, 0.5], percent: 100, size: None });
                }
                _ => {}
            }
            take(&mut lib, &src, &out, &format!("marks-{theme:?}-{name}").to_lowercase(), 1500, p);
        }
    }
    crate::settings::testing::reset(false);
}

/// The map in its window: as it opens, its list of places with the pointer on the world
/// drawn far, small beside the bags, and in the flat theme.
#[test]
#[ignore = "manual offline GPU fixture: requires local disc and output directory"]
fn offline_map_window_png() {
    let (mut lib, src, out) = offline_assets();
    crate::settings::testing::reset(false);
    crate::settings::set_ui_mode(true).unwrap();
    let stone = crate::settings::client();
    let up = |set: &dyn Fn(&mut Play)| {
        let mut p = build();
        p.map.budget = Some(std::time::Duration::from_millis(60));
        p.map.show();
        set(&mut p);
        p
    };
    let mut shot = |name: &str, p: Play| take(&mut lib, &src, &out, &format!("map-{name}"), 3000, p);
    shot("open", up(&|p| p.extras.float_at = Some([274.9, 230.7])));
    shot("places", up(&|p| {
        p.floats.chart.places = true;
        p.map.camp_level = Some(16);
        p.map.zoom_for_test(9);
        p.extras.float_at = Some([398.0, 210.0]);
    }));
    shot("bags", up(&|p| {
        p.floats.raise(Win::Bags);
        p.floats.place(Win::Map);
        p.floats.places.insert(Win::Map, crate::floats::Place { at: [0.2, 0.3], percent: 100, size: Some([392.0, 200.0]) });
    }));
    crate::settings::set_client(stone.clone().stone_with(|s| s.theme = crate::skin::stone::Theme::Slate));
    shot("slate", up(&|_| {}));
    crate::settings::set_client(stone);
    crate::settings::testing::reset(false);
}

/// The map's window by hand: M's page is taken for it and play goes on; dragged, turned
/// nearer, a waypoint clicked and cleared, a town picked, its own ticks; M again and
/// Escape put it away; without the pop-ups it is the full page.
#[test]
#[ignore = "manual offline GPU interaction test: requires local disc"]
fn the_map_in_a_window_by_hand() {
    use crate::floats::{Act, chart::Do};
    let mut d = Desk::new();
    d.p.map.budget = Some(std::time::Duration::from_millis(40));
    let at = |d: &Desk, a: Do| -> [f32; 2] {
        let h = d.p.floats.hits.iter().find(|h| h.win == Some(Win::Map) && h.act == Act::Chart(a)).unwrap_or_else(|| panic!("{a:?} is not there"));
        [(h.rect[0] + h.rect[2]) / 2.0, (h.rect[1] + h.rect[3]) / 2.0]
    };
    d.p.map.show();
    d.maps(6);
    assert!(d.p.floats.is_open(Win::Map) && !d.p.map.open && d.p.map.stone.on, "a window, and no page");
    assert!(d.p.look_free() && d.p.minimap_up(), "play goes on, the minimap with it");
    assert!(!d.p.map.stone.said.title.is_empty() && d.p.map.stone.picture((10, 10)).is_some(), "drawn: {:?}", d.p.map.stone.said);
    // dragged
    let was = d.p.map.view_for_test();
    let mid = at(&d, Do::Sheet);
    d.drag(mid, [mid[0] + 40.0, mid[1] + 10.0]);
    d.maps(2);
    let now = d.p.map.view_for_test();
    assert!(now.center[0] < was.center[0] && !d.p.map.following(), "{was:?} -> {now:?}");
    let world = d.p.map.sheet_world().unwrap().0;
    assert_eq!(d.p.map.waypoint(world), None, "a drag is no click");
    // the wheel over it, its buttons
    assert!(d.p.floats_wheel(mid, 2.0, false));
    d.maps(2);
    let near = d.p.map.view_for_test();
    assert!(near.scale < now.scale);
    let out = at(&d, Do::Zoom(-1));
    d.click(out, false);
    d.maps(2);
    assert!(d.p.map.view_for_test().scale > near.scale);
    let here = at(&d, Do::Here);
    d.click(here, false);
    d.maps(2);
    assert!(d.p.map.following());
    // a waypoint where it is clicked, and cleared
    let spot = [mid[0] + 63.0, mid[1] + 41.0];
    d.click(spot, false);
    d.maps(2);
    assert!(d.p.map.waypoint(world).is_some());
    let clear = at(&d, Do::Clear);
    d.click(clear, false);
    d.maps(2);
    assert_eq!(d.p.map.waypoint(world), None);
    assert!(!d.p.floats.hits.iter().any(|h| h.act == Act::Chart(Do::Clear)), "nothing to clear, no button");
    // its ticks
    let (m, t) = (crate::settings::map_markers(), crate::settings::map_towns());
    for a in [Do::Markers, Do::Towns] {
        let p = at(&d, a);
        d.click(p, false);
        d.maps(1);
    }
    assert_eq!((crate::settings::map_markers(), crate::settings::map_towns()), (!m, !t));
    let camps = at(&d, Do::Camps);
    d.click(camps, false);
    d.maps(1);
    assert_eq!(d.p.map.camp_level, Some(d.p.dump.player.level as u8));
    let more = at(&d, Do::Level(1));
    d.click(more, false);
    assert_eq!(d.p.map.camp_level, Some(d.p.dump.player.level as u8 + 1));
    // a town out of the list
    let places = at(&d, Do::Places);
    d.click(places, false);
    d.maps(2);
    let row = d.p.chart_places().iter().position(|r| r.1).expect("a town");
    let town = at(&d, Do::Place(row));
    d.click(town, false);
    d.maps(2);
    assert!(!d.p.map.following(), "at the town");
    // sized: its picture grows with it, never less than it needs
    d.p.floats.places.insert(Win::Map, crate::floats::Place { at: [0.5, 0.3], percent: 100, size: Some([700.0, 380.0]) });
    d.maps(4);
    let (_, px) = d.p.map.stone.at.unwrap();
    let (_, uv) = d.p.map.stone.picture(px).unwrap();
    assert!(uv[0] <= 1.0 && uv[1] <= 1.0 && px.0 > 1200, "{px:?} {uv:?}");
    // Escape, M, and M again
    assert!(d.p.floats_escape() && !d.p.floats.is_open(Win::Map) && !d.p.map.stone.on);
    d.maps(2);
    d.p.map.show();
    d.maps(2);
    assert!(d.p.floats.is_open(Win::Map));
    d.p.map.show();
    d.maps(2);
    assert!(!d.p.floats.is_open(Win::Map) && !d.p.map.open && !d.p.map.stone.on, "M puts it away");
    // the page, without the pop-ups
    crate::settings::set_client(crate::settings::client().stone_with(|s| s.popups = false));
    d.p.map.show();
    d.maps(2);
    assert!(d.p.map.open && !d.p.floats.is_open(Win::Map));
    crate::settings::testing::reset(false);
    crate::hudlayout::testing_reset();
}

/// The World and Dungeon buttons in the map's corner: there inside alone, each
/// turning the map to its own, the choice kept; out of the dungeon, the world again.
#[test]
#[ignore = "manual offline GPU interaction test: requires local disc"]
fn the_map_of_a_dungeon_by_hand() {
    use crate::floats::{Act, chart::Do};
    let mut d = Desk::new();
    d.p.map.budget = Some(std::time::Duration::from_millis(40));
    let at = |d: &Desk, a: Do| d.p.floats.hits.iter().find(|h| h.win == Some(Win::Map) && h.act == Act::Chart(a)).map(|h| [(h.rect[0] + h.rect[2]) / 2.0, (h.rect[1] + h.rect[3]) / 2.0]);
    d.p.map.show();
    d.maps(4);
    assert_eq!((at(&d, Do::Dungeon(true)), d.p.map.dungeon_offer()), (None, None), "open sky: nothing to choose");
    let world = d.p.map.view_for_test();
    d.p.map.indoor.inside_for_test(true);
    d.maps(2);
    assert_eq!((d.p.map.dungeon_offer(), crate::settings::map_dungeon()), (Some(true), true), "on the dungeon by itself");
    assert!(d.p.map.view_for_test().scale < world.scale, "closer in");
    let button = at(&d, Do::Dungeon(false)).expect("a World button");
    d.click(button, false);
    d.maps(2);
    assert_eq!((d.p.map.dungeon_offer(), crate::settings::map_dungeon()), (Some(false), false));
    assert_eq!(d.p.map.view_for_test().scale, world.scale, "the world as it was");
    let button = at(&d, Do::Dungeon(true)).unwrap();
    d.click(button, false);
    d.maps(2);
    d.p.map.indoor.inside_for_test(false);
    d.maps(2);
    assert_eq!((d.p.map.dungeon_offer(), at(&d, Do::Dungeon(true))), (None, None), "outside again");
    assert_eq!(d.p.map.view_for_test().scale, world.scale);
    crate::settings::testing::reset(false);
    crate::hudlayout::testing_reset();
}

/// In a town's street, under the open sky, the map opens on the city. World turns it to the
/// world, opened again too, and City back; what is kept for dungeons is as it was. Out of
/// the town and in again, it opens on the city once more.
#[test]
#[ignore = "manual offline GPU interaction test: requires local disc"]
fn the_map_of_a_city_by_hand() {
    use crate::floats::{Act, chart::Do};
    let mut d = Desk::new();
    d.p.map.budget = Some(std::time::Duration::from_millis(40));
    let at = |d: &Desk, a: Do| d.p.floats.hits.iter().find(|h| h.win == Some(Win::Map) && h.act == Act::Chart(a)).map(|h| [(h.rect[0] + h.rect[2]) / 2.0, (h.rect[1] + h.rect[3]) / 2.0]);
    let again = |d: &mut Desk| {
        d.p.close_float(Win::Map);
        d.maps(2);
        d.p.map.show();
        d.maps(4);
    };
    let freeport = [25296.0, 15755.0];
    d.p.map.indoor.place(0, freeport);
    d.p.map.indoor.street_for_test(54.0);
    d.p.map.show();
    d.maps(4);
    assert_eq!((d.p.map.dungeon_offer(), d.p.map.in_city()), (Some(true), true), "the city by itself");
    let city = d.p.map.view_for_test();
    let button = at(&d, Do::Dungeon(false)).expect("a World button");
    d.click(button, false);
    d.maps(2);
    assert_eq!((d.p.map.dungeon_offer(), crate::settings::map_dungeon()), (Some(false), true), "not kept for dungeons");
    assert!(city.scale < d.p.map.view_for_test().scale, "the city is closer in");
    again(&mut d);
    assert_eq!(d.p.map.dungeon_offer(), Some(false), "World holds while in the city");
    let button = at(&d, Do::Dungeon(true)).expect("a City button");
    d.click(button, false);
    d.maps(2);
    assert_eq!(d.p.map.dungeon_offer(), Some(true));
    let button = at(&d, Do::Dungeon(false)).unwrap();
    d.click(button, false);
    d.maps(2);
    assert_eq!(d.p.map.dungeon_offer(), Some(false));
    d.p.map.indoor.place(0, [0.0, 0.0]);
    d.p.map.indoor.place(0, freeport);
    again(&mut d);
    assert_eq!(d.p.map.dungeon_offer(), Some(true), "in again: the city");
    crate::settings::testing::reset(false);
    crate::hudlayout::testing_reset();
}

/// A marker of the player's own out of the map's window: the right button puts one and the
/// map is back; on it, renames and deletes it; Add Marker and `/marker` use the target.
#[test]
#[ignore = "manual offline GPU interaction test: requires local disc"]
fn own_markers_by_hand() {
    use crate::floats::{Act, chart::Do};
    let mut d = Desk::new();
    d.p.map.budget = Some(std::time::Duration::from_millis(40));
    let at = |d: &Desk, a: Do| -> [f32; 2] {
        let h = d.p.floats.hits.iter().find(|h| h.win == Some(Win::Map) && h.act == Act::Chart(a)).unwrap_or_else(|| panic!("{a:?} is not there"));
        [(h.rect[0] + h.rect[2]) / 2.0, (h.rect[1] + h.rect[3]) / 2.0]
    };
    let names = |d: &Desk| d.p.map.community.mine().map(|m| (m.name.clone(), m.note.clone())).collect::<Vec<_>>();
    let enter = |d: &mut Desk, purpose: u32, text: &str| {
        assert_eq!((d.p.mode, d.p.edit.purpose), (2, purpose));
        d.p.edit.text = crate::ui::wide(text);
        assert!(d.p.map_edit_done(purpose, true));
    };
    use crate::map::mine::{NAME_PURPOSE as NAME, NOTE_PURPOSE as NOTE};
    d.p.map.show();
    d.maps(4);
    let mid = at(&d, Do::Sheet);
    d.drag(mid, [mid[0] + 40.0, mid[1] + 10.0]);
    d.maps(2);
    let was = d.p.map.view_for_test();
    let spot = [mid[0] + 50.0, mid[1] + 30.0];
    d.click(spot, true);
    assert!(!d.p.floats.is_open(Win::Map));
    enter(&mut d, NAME, "Boss Boltug");
    enter(&mut d, NOTE, "bottom floor");
    d.maps(4);
    assert!(d.p.floats.is_open(Win::Map), "the map is back");
    assert_eq!(d.p.map.view_for_test(), was, "where it was");
    assert_eq!(at(&d, Do::Sheet), mid);
    assert_eq!(names(&d), [("Boss Boltug".to_string(), "bottom floor".to_string())]);
    let world = d.p.map.sheet_world().unwrap().0;
    assert_eq!(d.p.map.waypoint(world), None, "no waypoint of it");
    // renamed, then deleted: its pin's head is a little over its place
    for (name, left) in [("Boltug", 1), ("", 0)] {
        let head = (0..20).map(|k| [spot[0], spot[1] - k as f32]).find(|&f| d.p.map.stone.pixel(f).and_then(|s| d.p.map.mark_under(s)).is_some_and(|m| m.1.is_some())).unwrap_or_else(|| panic!("its pin: at {spot:?} {:?}, marks {:?}, view {:?}, world {:?}", d.p.map.stone.pixel(spot).and_then(|s| d.p.map.mark_under(s)), d.p.map.community.mine().collect::<Vec<_>>(), d.p.map.view_for_test(), d.p.map.sheet_world()));
        d.click(head, true);
        enter(&mut d, NAME, name);
        if left > 0 {
            enter(&mut d, NOTE, "");
        }
        d.maps(4);
        assert_eq!(names(&d).len(), left);
    }
    // the target's
    let button = at(&d, Do::Mark);
    d.click(button, false);
    let who = d.p.target_name().expect("a target");
    assert_eq!(String::from_utf16_lossy(&d.p.edit.text), who);
    assert!(d.p.map_edit_done(NAME, false), "Escape");
    d.maps(4);
    assert!(names(&d).is_empty() && d.p.floats.is_open(Win::Map));
    d.p.marker_command("");
    d.p.marker_command("Camp here");
    assert_eq!(names(&d).iter().map(|n| n.0.as_str()).collect::<Vec<_>>(), [who.as_str(), "Camp here"]);
    // with no target, where the player has walked to
    d.p.target = u32::MAX;
    d.walk(150.0);
    d.maps(2);
    let p = d.w.cam.walk.phys.position;
    d.p.marker_command("Here");
    let m = d.p.map.community.mine().find(|m| m.name == "Here").expect("kept");
    assert!((m.at[0] - p.x.0).hypot(m.at[1] - p.z.0) < 1.0, "{:?} where the player is, {:?}", m.at, [p.x.0, p.z.0]);
    crate::settings::testing::reset(false);
    crate::hudlayout::testing_reset();
}

/// Find's waypoint, with markers of the player's own there or just typed, the map up or
/// not, in the open or in a dungeon: each time it is put, and the map shows it.
#[test]
#[ignore = "manual offline GPU interaction test: requires local disc"]
fn finds_waypoint_by_hand() {
    use crate::extras::field::Typed;
    use crate::floats::{Act, chart, find};
    use crate::map::mine::{NAME_PURPOSE as NAME, NOTE_PURPOSE as NOTE};
    let mut wrong = Vec::new();
    for n in 0..64 {
        let on = |b: i32| n & (1 << b) != 0;
        let (marker, typed, map, dungeon, chosen, enter) = (on(0), on(1), on(2), on(3), on(4), on(5));
        let mut d = Desk::new();
        d.p.map.budget = Some(std::time::Duration::from_millis(40));
        crate::settings::set_map_dungeon(chosen).unwrap();
        // (the player stands in Freeport, whose own map would come up first)
        let mut c = crate::settings::client();
        c.town_map = false;
        crate::settings::set_client(c);
        d.maps(3);
        if dungeon {
            d.p.map.indoor.dungeon_for_test();
        }
        if marker {
            d.p.marker_command("Camp here");
        }
        let sheet = |d: &Desk| mid(d.p.floats.hits.iter().find(|h| h.win == Some(Win::Map) && h.act == Act::Chart(chart::Do::Sheet)).expect("the map").rect);
        if typed {
            d.p.map.show();
            d.maps(4);
            let at = sheet(&d);
            d.click([at[0] + 50.0, at[1] + 30.0], true);
            for (purpose, words) in [(NAME, "Typed"), (NOTE, "")] {
                d.p.edit.text = crate::ui::wide(words);
                assert!(d.p.map_edit_done(purpose, true));
            }
            d.maps(4);
        }
        if d.p.floats.is_open(Win::Map) != map {
            d.p.map.show();
            d.maps(4);
        }
        let what = format!("marker {marker}, one typed {typed}, map up {map}, in a dungeon {dungeon}, Dungeon chosen {chosen}, by Enter {enter}");
        if d.p.floats.is_open(Win::Map) != map {
            wrong.push(format!("the map's window: {what}"));
        }
        if map {
            assert_eq!(d.p.map.dungeon_offer() == Some(true), dungeon && chosen, "the control: {what}");
        }
        let took = d.p.finder_key('f');
        d.maps(2);
        if !took || !d.p.floats.is_open(Win::Find) {
            wrong.push(format!("Find did not open: {what}"));
            continue;
        }
        d.typed("merchant yulia");
        d.maps(2);
        if enter {
            d.key(Typed::Enter);
        } else {
            match d.p.floats.hits.iter().rev().find(|h| h.act == Act::Find(find::Do::Waypoint)).map(|h| mid(h.rect)) {
                Some(b) => d.click(b, false),
                None => wrong.push(format!("no Set Waypoint button: {what}")),
            }
        }
        d.maps(2);
        let Some(at) = d.p.map.waypoint(0) else {
            wrong.push(format!("no waypoint: {what}"));
            continue;
        };
        d.key(Typed::Escape);
        if d.p.floats.is_open(Win::Find) {
            d.p.close_float(Win::Find);
        }
        if !map {
            d.p.map.show();
        }
        d.maps(4);
        // (put away, the map opens on the player, as ever: on the world, where the waypoint is)
        let (v, size) = (d.p.map.view_for_test(), d.p.map.stone.at.map_or((1, 1), |a| a.1));
        let p = v.to_window(size, at);
        let seen = p[0] >= 0.0 && p[1] >= 0.0 && p[0] <= size.0 as f32 && p[1] <= size.1 as f32;
        if d.p.map.dungeon_offer() == Some(true) || (map && !seen) {
            wrong.push(format!("put, and the map does not show it: {what}; the dungeon's {:?}", d.p.map.dungeon_offer()));
        }
        for _ in 0..2 {
            d.p.map.show();
            d.maps(4);
        }
        if (d.p.map.dungeon_offer() == Some(true)) != (dungeon && chosen) {
            wrong.push(format!("opened again, the choice is not kept: {what}; the dungeon's {:?}", d.p.map.dungeon_offer()));
        }
    }
    crate::settings::testing::reset(false);
    crate::hudlayout::testing_reset();
    assert!(wrong.is_empty(), "{} of 64:\n{}", wrong.len(), wrong.join("\n"));
}

/// What the target's face says is its kind's: the others of its name and level have it,
/// a creature in a fight says nothing of its kind, a player and a corpse have none, and
/// the player's next level forgets it.
#[test]
#[ignore = "manual offline GPU interaction test: requires local disc"]
fn what_attacks_by_hand() {
    let mut d = Desk::new();
    let one = |d: &Desk, id: u32| d.p.entities.slots.iter().flatten().find(|e| e.id == id).cloned().unwrap();
    let foe = d.p.target;
    let slot = d.p.entities.slots.iter().position(|e| e.as_ref().is_some_and(|e| e.id == foe)).unwrap();
    let mut other = one(&d, foe);
    (other.id, other.p19) = (0x700, 255);
    d.p.entities.slots[10] = Some(other);
    d.frames(2);
    assert_eq!((d.p.temper(&one(&d, foe)), d.p.temper(&one(&d, 0x700))), (None, None), "not told yet");
    // hurt: its own face, and nothing of the others
    (d.p.target_info, d.p.rings.con) = (Some(0), Some(2));
    d.frames(1);
    assert_eq!((d.p.temper(&one(&d, foe)), d.p.temper(&one(&d, 0x700))), (Some(Temper::Aggressive), None));
    d.p.entities.slots[slot].as_mut().unwrap().p19 = 255;
    d.frames(1);
    assert_eq!(d.p.temper(&one(&d, 0x700)), Some(Temper::Aggressive), "one of its kind");
    let plate = [0.2, 0.3, 0.4, 1.0];
    assert_eq!(d.p.temper_plate(&one(&d, 0x700), plate), Temper::Aggressive.plate());
    assert_eq!(d.p.temper_plate(&one(&d, 0x300), plate), plate, "a player's name as it was");
    let mut dead = one(&d, 0x700);
    dead.p19 = 0;
    assert_eq!(d.p.temper(&dead), None);
    crate::settings::set_ui_mode(false).unwrap();
    assert_eq!(d.p.temper_plate(&one(&d, 0x700), plate), plate, "the Controller interface's as it was");
    crate::settings::set_ui_mode(true).unwrap();
    d.p.target_info = None;
    d.p.dump.player.level += 1;
    d.frames(1);
    assert_eq!(d.p.temper(&one(&d, 0x700)), None, "another level");
    crate::settings::testing::reset(false);
    crate::hudlayout::testing_reset();
}

#[test]
#[ignore = "manual offline GPU interaction test: requires local disc"]
fn the_targets_harms_by_hand() {
    use crate::hudlayout::{self as hud, Piece};
    let mut d = Desk::new();
    let foe = d.p.target;
    let on = |d: &mut Desk, n: usize, left_ms: u32| {
        let one = |k: usize| net::session::NpcDebuff { icon: FIXTURE_SPELLS[k % 8].2 as u32, whose: (k % 3) as u8, left_ms, name: format!("Harm {k}") };
        d.p.session.npc_debuffs = vec![(foe, (0..n).map(one).collect()), (0x999, vec![one(7)])];
        d.p.session.npc_debuffs_at = d.p.session.now();
        d.frames(3);
        hud::drawn(Piece::Target).expect("the target's frame")
    };
    let bare = on(&mut d, 0, 0);
    let one = on(&mut d, 3, 60_000);
    assert!((0..3).all(|i| (one[i] - bare[i]).abs() < 1.0) && one[3] > bare[3] + 12.0, "a row under it: {bare:?} -> {one:?}");
    let names: Vec<String> = d.p.target_effects(Some(foe)).into_iter().map(|e| e.name).collect();
    assert_eq!(names, ["Harm 0", "Harm 1 (your pet)", "Harm 2 (your mercenary)"], "the target's alone, and whose");
    let two = on(&mut d, 12, 60_000);
    assert!(two[3] > one[3] + 12.0 && (two[2] - bare[2]).abs() < 1.5, "two rows, no wider: {two:?}");
    assert!(d.p.pick_ally(0x301));
    d.frames(2);
    assert!(d.p.ally_card().is_some_and(|c| c[1] >= two[3]), "the ally's card under them");
    d.p.pick_ally(0x301);
    // each goes as its time does
    on(&mut d, 3, 300);
    d.wait(420);
    d.frames(2);
    assert_eq!(hud::drawn(Piece::Target).unwrap(), bare, "over with, and gone");
    // the frame put at the screen's foot
    d.point([bare[0] + 6.0, bare[3] - 6.0]);
    d.wait(420);
    let (_, mover, _, _) = hud::testing_handles().expect("the target's handles");
    d.drag(mover, [mover[0], 600.0]);
    d.point([320.0, 200.0]);
    let low = on(&mut d, 0, 0);
    assert!(low[3] > 430.0, "at the foot: {low:?}");
    let over = on(&mut d, 12, 60_000);
    assert!((over[3] - low[3]).abs() < 1.0 && over[1] < low[1] - 24.0, "over it, the frame still: {low:?} -> {over:?}");
    assert_eq!(on(&mut d, 0, 0), low);
    hud::reset();
    crate::settings::testing::reset(false);
    hud::testing_reset();
}

/// The hotbars' lock holds the bars where they are, as large as they are: no handles come,
/// those up go, and a press where they were takes nothing. Other pieces keep theirs.
#[test]
#[ignore = "manual offline GPU interaction test: requires local disc"]
fn locked_bars_have_no_handles_by_hand() {
    use crate::hudlayout::{self as hud, Piece};
    let mut d = Desk::new();
    hud::testing_reset();
    d.frames(3);
    for piece in [Piece::SpellBars, Piece::UtilityBars, Piece::EquipmentBar] {
        crate::settings::set_bars_locked(false).unwrap();
        let r = hud::drawn(piece).unwrap();
        let on = [r[0] + 6.0, r[3] - 6.0];
        d.point([320.0, 200.0]);
        d.point(on);
        d.wait(420);
        let (k, mover, corner, _) = hud::testing_handles().unwrap_or_else(|| panic!("{piece:?} unlocked has handles"));
        assert_eq!(k, piece);
        // locked with them up
        crate::settings::set_bars_locked(true).unwrap();
        d.frames(1);
        assert!(hud::testing_handles().is_none(), "{piece:?}: they go");
        for from in [mover, corner] {
            d.point(from);
            assert!(!hud::press_handle(from, hud::Beyond::of(SIZE)), "{piece:?}: nothing to take hold of");
            assert!((0..4).all(|i| (hud::drawn(piece).unwrap()[i] - r[i]).abs() < 0.1), "{piece:?} stays");
        }
        d.point([320.0, 200.0]);
        d.point(on);
        d.wait(420);
        assert!(hud::testing_handles().is_none(), "{piece:?}: none come");
    }
    d.point(mid(hud::drawn(Piece::Minimap).unwrap()));
    d.wait(420);
    assert!(hud::testing_handles().is_some_and(|h| h.0 == Piece::Minimap), "another piece's still do");
    crate::settings::testing::reset(false);
    hud::testing_reset();
}

/// Every piece of the HUD under the mouse has its handles, and each moves and
/// sizes it: what is drawn goes with the hand, and is there again once kept.
#[test]
#[ignore = "manual offline GPU interaction test: requires local disc"]
fn every_piece_moves_and_sizes_by_its_handles() {
    use crate::hudlayout::{self as hud, Piece};
    let mut d = Desk::new();
    for piece in [Piece::Pet, Piece::Group, Piece::Player, Piece::Minimap, Piece::Target, Piece::SpellBars, Piece::EquipmentBar, Piece::UtilityBars, Piece::Settings, Piece::Chat] {
        hud::testing_reset();
        d.frames(3);
        // onto the piece, somewhere it is the smallest under the mouse
        let r = hud::drawn(piece).unwrap_or_else(|| panic!("{piece:?} is drawn"));
        d.point([r[0] + 6.0, r[3] - 6.0]);
        d.frames(1);
        assert!(hud::testing_handles().is_none(), "{piece:?}: not at once");
        d.wait(420);
        let (k, mover, _, _) = hud::testing_handles().unwrap_or_else(|| panic!("{piece:?} has handles"));
        assert_eq!(k, piece);
        // moved, toward the screen's middle
        // (the bars, in the middle already, to the right: the chat is at their left)
        let to = [mover[0] + if mover[0] < 330.0 { 60.0 } else { -60.0 }, mover[1] + if mover[1] < 224.0 { 40.0 } else { -40.0 }];
        d.drag(mover, to);
        let moved = hud::drawn(piece).unwrap();
        for a in 0..2 {
            assert!((moved[a] - r[a] - (to[a] - mover[a])).abs() < 1.6, "{piece:?} went with the hand: {r:?} -> {moved:?}");
        }
        // sized by its corner, the corner across from it still
        d.point([moved[0] + 6.0, moved[3] - 6.0]);
        d.wait(420);
        let (k, _, corner, way) = hud::testing_handles().unwrap_or_else(|| panic!("{piece:?} has handles again"));
        assert_eq!(k, piece);
        let by = [30.0 * way[0], 30.0 * way[1]];
        d.drag(corner, [corner[0] + by[0], corner[1] + by[1]]);
        let sized = hud::drawn(piece).unwrap();
        let (w0, w1) = (moved[2] - moved[0], sized[2] - sized[0]);
        let (h0, h1) = (moved[3] - moved[1], sized[3] - sized[1]);
        assert!(w1 > w0 + 4.0 && h1 > h0 + 1.0, "{piece:?} grew: {moved:?} -> {sized:?}");
        for a in 0..2 {
            let fixed = if way[a] > 0.0 { a } else { a + 2 };
            assert!((sized[fixed] - moved[fixed]).abs() < 3.0, "{piece:?} holds its other corner: {moved:?} -> {sized:?} pulled {way:?}");
        }
        // kept: the same after it is read again
        d.frames(2);
        let before = hud::layout().to_text();
        hud::testing_reset();
        d.frames(4);
        assert_eq!(hud::layout().to_text(), before);
        let again = hud::drawn(piece).unwrap();
        assert!((0..4).all(|i| (again[i] - sized[i]).abs() < 1.6), "{piece:?} is where it was left: {sized:?}, {again:?}");
        eprintln!("{piece:?}: moved and sized");
        hud::reset();
        crate::settings::keep_chat_pane_size(0, 65, 7);
        d.point([320.0, 200.0]);
    }
    // off: none comes
    crate::settings::set_client(crate::settings::client().stone_with(|s| s.hud_handles = false));
    d.point(mid(hud::drawn(Piece::Minimap).unwrap()));
    d.wait(420);
    assert!(hud::testing_handles().is_none());
    crate::settings::testing::reset(false);
    hud::testing_reset();
}

/// Find a Place puts the map's waypoint and moves nobody; Nearby targets; Ctrl+F
/// is a window's own search first; neither comes up over a merchant.
#[test]
#[ignore = "manual offline GPU interaction test: requires local disc"]
fn find_a_place_and_nearby_by_hand() {
    use crate::extras::field::Typed;
    use crate::extras::finder::{self, Which};
    let mut d = Desk::new();
    // (with the pop-ups Ctrl+F is Find's window: `find_and_drops_by_hand`)
    crate::settings::set_client(crate::settings::client().stone_with(|s| s.popups = false));
    let stood = d.w.cam.walk.phys.smooth_location().to_array();
    crate::settings::save_waypoints(&[]);
    assert!(d.p.finder_key('f'));
    assert_eq!(finder::up(), Some(Which::Places));
    d.frames(2);
    d.typed("freeport");
    assert!(d.key(Typed::Enter));
    assert_eq!(finder::up(), None);
    let (world, at) = crate::settings::waypoints()[0];
    assert!(world == 0 && (at[0] - 25269.8).abs() < 1.0 && (at[1] - 15715.1).abs() < 1.0, "Freeport's waypoint: {at:?}");
    assert_eq!(d.p.extras.toasts.shown(), [("Freeport".to_string(), 1)]);
    d.frames(20);
    assert_eq!(d.w.cam.walk.phys.smooth_location().to_array(), stood, "the player is where they were");
    // the same key closes it, Quick Search takes its place, a click off it closes
    assert!(d.p.finder_key('t') && finder::up() == Some(Which::Nearby));
    assert!(d.p.finder_key('t') && finder::up().is_none());
    assert!(d.p.finder_key('f') && d.p.finder_key('t') && finder::up() == Some(Which::Nearby));
    assert!(d.p.toggle_palette() && finder::up().is_none());
    assert!(d.p.toggle_palette());
    assert!(d.p.finder_key('t'));
    d.frames(2);
    d.click([20.0, 300.0], false);
    assert_eq!((finder::up(), d.p.mode), (None, 0));
    // a name, Enter: targeted; by the mouse as well
    d.p.target = u32::MAX;
    assert!(d.p.finder_key('t'));
    d.typed("vael");
    d.key(Typed::Enter);
    assert_eq!((d.p.target, finder::up()), (0x300, None));
    d.p.target = u32::MAX;
    assert!(d.p.finder_key('t'));
    d.typed("sorin");
    d.wait(10);
    d.click([320.0, 131.0], false);
    assert_eq!((d.p.target, finder::up()), (0x301, None), "the first line clicked");
    // over the map: Find a Place alone
    d.p.map.open = true;
    assert!(!d.p.finder_key('t'));
    assert!(d.p.finder_key('f'));
    d.p.step_finder();
    assert_eq!(finder::up(), Some(Which::Places));
    d.typed("halas");
    d.key(Typed::Enter);
    assert!((crate::settings::waypoints()[0].1[0] - 12966.8).abs() < 1.0);
    d.p.map.open = false;
    // in the inventory Ctrl+F is its search, and Ctrl+T nothing
    // the full pages (`popups_by_hand` has the pop-ups)
    crate::settings::set_client(crate::settings::client().stone_with(|s| s.popups = false));
    assert!(d.p.open_window(0));
    d.frames(4);
    assert!(d.p.finder_key('f') && finder::up().is_none() && d.p.items.field.active);
    assert!(!d.p.finder_key('t'));
    d.p.set_mode_zero();
    d.p.items.visible = false;
    d.frames(3);
    // a window the server opens puts it away
    assert!(d.p.finder_key('t'));
    d.p.mode = 10;
    d.p.step_finder();
    assert_eq!(finder::up(), None);
    crate::settings::testing::reset(false);
}

/// The chat's tabs, a player's menu, Quick Search, the inventory's search and
/// marks, and the merchant's and the bank's page, each by the mouse and the keys.
#[test]
#[ignore = "manual offline GPU interaction test: requires local disc"]
fn chat_tabs_menus_search_and_the_pages_work() {
    use crate::extras::field::Typed;
    use crate::hudlayout::{self as hud, Beyond, Piece};
    let mut d = Desk::new();
    marks::testing(&[]);
    // the full pages (`popups_by_hand` has the pop-ups)
    crate::settings::set_client(crate::settings::client().stone_with(|s| s.popups = false));
    // a tab clicked is the tab shown, and Enter talks to it
    let tab = |d: &Desk, name: &str| {
        let c = d.p.wnd_chat.as_ref().unwrap();
        let p = c.testing_tab(name).unwrap_or_else(|| panic!("{name}'s tab"));
        hud::frame_point(Piece::Chat, p, Beyond::of(SIZE))
    };
    let at = tab(&d, "Shout");
    d.click(at, false);
    assert_eq!(d.p.wnd_chat.as_ref().unwrap().tab(), crate::chat::channel_tab(crate::chat::Kind::Shouts));
    d.p.keyboard = true;
    d.p.keyboard_chat_key("");
    assert_eq!((d.p.channel, d.p.mode), (3, 2), "typing in Shout shouts");
    d.p.edit_key(27, true);
    d.frames(3);
    let at = tab(&d, "Party");
    d.click(at, false);
    d.p.keyboard_chat_key("");
    assert_eq!(d.p.channel, 2);
    d.p.edit_key(27, true);
    d.frames(3);
    assert_eq!(d.p.mode, 0);
    // a tab in a window of its own, and back
    let own = |d: &Desk| d.p.wnd_chat.as_ref().unwrap().testing_control().expect("the button");
    let at = hud::frame_point(Piece::Chat, own(&d), Beyond::of(SIZE));
    d.click(at, false);
    let t = crate::chat::channel_tab(crate::chat::Kind::Group);
    assert!(d.p.wnd_chat.as_ref().unwrap().pane(t).is_some() && crate::settings::client().chat_detached[t - 1]);
    let r = hud::drawn(Piece::PartyChat).expect("Party's own window");
    for (k, o) in hud::drawn_all() {
        let clear = o[2] <= r[0] + 1.0 || r[2] <= o[0] + 1.0 || o[3] <= r[1] + 1.0 || r[3] <= o[1] + 1.0;
        assert!(k == Piece::PartyChat || clear, "it finds a place of its own, not on {k:?}: {r:?}, {o:?}");
    }
    let inner = d.p.wnd_chat.as_ref().unwrap().pane(t).unwrap().testing_control().unwrap();
    d.click(hud::frame_point(Piece::PartyChat, inner, Beyond::of(SIZE)), false);
    assert!(d.p.wnd_chat.as_ref().unwrap().pane(t).is_none());

    // a right click on a group card: its menu; Target targets, Escape closes
    let g = hud::drawn(Piece::Group).unwrap();
    d.click([g[0] + 20.0, g[1] + 8.0], true);
    assert_eq!(d.p.extras.menu.as_ref().expect("a player's menu").name, "Vaelstor");
    assert!(d.key(Typed::Escape) && d.p.extras.menu.is_none() && d.p.mode == 0);
    // a letter to one, its name there already
    d.p.open_player_menu("Vaelstor", None, [320.0, 150.0]);
    d.frames(2);
    d.key(Typed::Down);
    d.key(Typed::Down);
    d.key(Typed::Enter);
    d.frames(3);
    assert!(d.p.mode == 23 && d.p.mail_owns() && d.p.mail.testing_to() == "Vaelstor");
    d.p.set_mode_zero();
    d.frames(2);
    d.click([g[0] + 20.0, g[1] + 8.0], true);
    d.key(Typed::Down);
    d.key(Typed::Down);
    d.key(Typed::Down);
    d.key(Typed::Enter);
    assert!(d.p.extras.menu.is_none());
    assert_eq!(d.p.target, 0x300, "Target");

    // Quick Search: "inv", Enter, and the inventory is up
    assert!(d.p.toggle_palette());
    d.frames(2);
    d.typed("inv");
    assert_eq!(d.p.extras.palette.labels()[0], "Inventory");
    d.key(Typed::Enter);
    d.frames(4);
    assert!(d.p.mode == 13 && d.p.items.visible, "mode {}", d.p.mode);
    // its search: every tab's items, the letters the field's while it is taken up
    assert!(d.p.find_key());
    d.typed("bone");
    assert!(d.p.items.field.on() && d.p.extras_typing());
    d.frames(3);
    assert!(d.key(Typed::Enter), "Enter: out of the field, the words kept");
    assert!(!d.p.extras_typing());
    assert!(d.p.list_letter('j'));
    d.frames(2);
    assert_eq!(marks::of("Bone Chips"), Some(marks::Mark::Junk));
    assert!(d.p.list_letter('l'));
    d.frames(2);
    assert_eq!(marks::of("Bone Chips"), Some(marks::Mark::Locked));
    for _ in 0..6 {
        if d.p.mode == 0 {
            break;
        }
        if !d.p.extras_key(&Typed::Escape, false) {
            d.p.start_key(crate::startmenu::keys::ESCAPE, true);
        }
        d.frames(3);
    }
    assert_eq!(d.p.mode, 0, "Escape to the world");
    // an option's row, by its name
    assert!(d.p.toggle_palette());
    d.typed("accent");
    d.key(Typed::Enter);
    d.frames(4);
    assert_eq!(d.p.mode, 34, "Accent Color's page");
    d.p.set_mode_zero();
    d.frames(3);

    // the merchant's page: a row across sells, junk goes with one key
    marks::testing(&[("bone chips", marks::Mark::Junk), ("runed bastard sword", marks::Mark::Locked)]);
    d.p.npcw.shop = crate::merchant::Shop { id: Some(0x500), sell_rate: 100, buy_rate: 40, wares: net::dump::ItemList { p04: 0, items: pack().into_iter().rev().take(9).collect() }, greeting: Vec::new(), pending: false };
    d.p.npcw.merchant_open = true;
    d.p.mode = 10;
    d.frames(4);
    assert!(d.p.shelf_up() && d.p.shelf().is_some());
    d.p.notice(Kind::Mail, "Mail", "held behind the page");
    let row = |side: usize, i: usize| [if side == 0 { 120.0 } else { 520.0 }, 90.0 + 33.0 * i as f32];
    let on = |d: &mut Desk, at: [f32; 2]| d.p.shelf().unwrap().item_at(at);
    assert_eq!((on(&mut d, row(1, 0)), on(&mut d, row(0, 2))), (Some((1, 0)), Some((0, 2))));
    d.click(row(1, 3), false);
    assert_eq!(d.p.shelf().unwrap().chosen(), Some((1, 3)), "one click only chooses");
    assert!(!d.p.npcw.shop.pending);
    // the pointer resting on a row stays on it, frame after frame, the wheel
    // asked for each time and not turned; and what it is on can be pressed
    // between two frames
    d.point(row(1, 5));
    for _ in 0..5 {
        assert!(d.p.window_wheel(0.0));
        assert_eq!(on(&mut d, row(1, 5)), Some((1, 5)), "before the next frame is drawn");
        d.frames(1);
        assert_eq!(d.p.shelf().unwrap().testing_hover(), Some((1, 5)));
    }
    // a stack: the picker opens on all of it, set by the wheel and the keys, and
    // answered by its buttons
    d.click(row(1, 1), true);
    d.frames(4);
    assert_eq!(d.p.picker().expect("how many").value(), 14);
    assert!(d.p.window_wheel(-2.0));
    assert_eq!(d.p.picker().unwrap().value(), 12);
    assert!(d.p.list_letter('5'));
    assert_eq!(d.p.picker().unwrap().value(), 5);
    d.click([260.0, 251.0], false);
    d.frames(4);
    if !d.p.npcw.shop.pending {
        // the game asks before a sale of loot: Yes, by the mouse
        d.p.npcw_key(17, true);
        d.p.npcw_key(13, true);
        d.frames(4);
    }
    assert!(d.p.npcw.shop.pending && d.p.picker().is_none(), "the picker's button sells");
    d.p.npcw.shop.pending = false;
    // a right click on nothing leaves the page up
    d.click([520.0, 58.0], true);
    d.frames(3);
    assert!(d.p.shelf().is_some());
    d.drag(row(1, 3), row(0, 2));
    d.frames(3);
    // the game asks before one sale, too, on its No
    assert!(d.p.shelf_up());
    if d.p.shelf().is_none() {
        d.p.npcw_key(17, true);
        d.p.npcw_key(13, true);
        d.frames(3);
    }
    assert!(d.p.npcw.shop.pending, "dragged across: the sale is asked of the server");
    d.p.npcw.shop.pending = false;
    // the locked one stays
    d.drag(row(1, 0), row(0, 2));
    d.frames(3);
    assert!(!d.p.npcw.shop.pending, "a locked item is not sold");
    // the search, in the page
    assert!(d.p.find_key());
    d.typed("ring");
    assert!(!d.p.list_letter('j'), "a letter typed is the field's");
    assert_eq!(on(&mut d, row(1, 1)), None);
    d.key(Typed::Escape);
    d.key(Typed::Escape);
    assert!(d.p.list_letter('x'));
    d.frames(3);
    assert!(d.p.shelf().is_none() && d.p.shelf_up(), "Sell Junk asks first");
    d.p.npcw_key(13, true);
    d.frames(6);
    assert!(d.p.npcw.shop.pending, "and sells, one at a time");
    d.p.set_mode_zero();
    d.frames(4);

    // the bank opens on its page; Escape leaves the bank
    d.p.npcw.shop.pending = false;
    d.p.dump.bank.items.items = pack().into_iter().skip(4).collect();
    d.p.bank_opcode(0x124D, &[]);
    d.frames(4);
    assert!(d.p.mode == 11 && d.p.shelf().is_some(), "no menu first");
    d.drag(row(0, 1), row(1, 1));
    d.frames(3);
    d.p.bank_key(27, true);
    d.frames(4);
    assert_ne!(d.p.mode, 11);
    crate::settings::testing::reset(false);
    hud::testing_reset();
}

/// The pop-up windows by hand: play goes on under them, each moves, sizes, comes
/// to the front and goes; what is right-clicked, dragged and asked is what the
/// server is sent.
#[test]
#[ignore = "manual offline GPU fixture: requires local disc and output directory"]
fn popups_by_hand() {
    use crate::extras::field::Typed;
    use crate::floats::{Act, Win};
    let mut d = Desk::new();
    dress(&mut d.p, &[1, 2, 3]);
    // the login's own connection, for what is sent to be seen
    d.p.session.conn = fixture_play().session.conn;
    assert!(d.p.session.game_conn().is_some());
    d.frames(2);
    let sent = |d: &mut Desk| std::mem::take(d.p.session.record.get_or_insert_with(Vec::new)).into_iter().map(|m| format!("{m:?}")).collect::<Vec<_>>();
    let find = |d: &Desk, w: Win, f: &dyn Fn(Act) -> bool| -> [f32; 2] {
        let h = d.p.floats.hits.iter().rev().find(|h| h.win == Some(w) && f(h.act)).unwrap_or_else(|| panic!("nothing like it in {w:?}: {:?}", d.p.floats.hits));
        mid(h.rect)
    };
    let shown = |d: &Desk, w: Win| d.p.floats.shown.iter().find(|s| s.win == w).copied().expect("shown");
    let open = |d: &mut Desk, letter: char| {
        let n = SHORTCUTS.iter().position(|s| s.0 == letter).unwrap();
        assert!(d.p.open_window(n), "{letter}");
        d.frames(3);
    };
    sent(&mut d);
    // every one of them, and play still has the keys and the camera
    for c in ['B', 'C', 'I', 'J', 'O', 'G', 'L'] {
        open(&mut d, c);
        assert_eq!(d.p.mode, 0, "{c}");
        assert!(d.p.look_free() && !d.p.keyboard_typing(), "{c}");
    }
    assert_eq!(d.p.floats.open.len(), 7);
    let all = [Win::Bags, Win::Character, Win::Abilities, Win::Quests, Win::Friends, Win::Guild, Win::Who];
    for w in all {
        shown(&d, w);
    }
    // Escape puts the front one away first, and is then the menu's again
    for w in all.iter().rev() {
        assert_eq!(d.p.floats.open.last(), Some(w));
        assert!(d.key(Typed::Escape));
        assert!(!d.p.floats.is_open(*w));
    }
    assert!(!d.key(Typed::Escape), "none left: the menu's");
    // over what is worn: what it gives, not only what it is called
    open(&mut d, 'C');
    let tunic = d.p.dump.inventory.items.iter().position(|i| i.item.name == "Studded Tunic").unwrap();
    let at = find(&d, Win::Character, &|a| matches!(a, Act::Slot(_, Some(i)) if i == tunic));
    d.point(at);
    d.frames(2);
    let tip = d.p.floats.tip.clone().expect("said");
    let has = |t: &crate::floats::Tip, s: &str| t.lines.iter().any(|l| l.0.contains(s));
    assert!(tip.title == "Studded Tunic" && has(&tip, "Str: 4\tSta: 2") && has(&tip, "TORSO") && has(&tip, "Class: ALL") && !has(&tip, "You have"), "{tip:?} at {at:?}");
    open(&mut d, 'C');
    // and in the bags, beside what it would take the place of
    open(&mut d, 'B');
    d.p.dump.inventory.items[0].item.stats = vec![net::dump::ItemStat { id: 0, value: 9 }, net::dump::ItemStat { id: 14, value: 0 }];
    let at = find(&d, Win::Bags, &|a| a == Act::Item(0));
    d.point(at);
    d.frames(2);
    let tip = d.p.floats.tip.clone().expect("said");
    assert!(has(&tip, "Str: 9") && has(&tip, "Instead of") && !has(&tip, "AC: 0"), "{tip:?}");
    // sent with no numbers, what the guide has of it, and said to be the guide's
    d.p.dump.inventory.items[0].item.stats.clear();
    let name = std::mem::replace(&mut d.p.dump.inventory.items[0].item.name, "Deathfist Tunic".into());
    d.frames(2);
    let tip = d.p.floats.tip.clone().expect("said");
    assert!(has(&tip, "AC: 101") && has(&tip, "By the item guide"), "{tip:?}");
    d.p.dump.inventory.items[0].item.name = name;
    open(&mut d, 'B');
    assert!(d.p.floats.open.is_empty());
    // the same key again closes one
    open(&mut d, 'C');
    open(&mut d, 'C');
    assert!(d.p.floats.open.is_empty());
    // moved by its title, sized by its corner, kept
    open(&mut d, 'B');
    let a = shown(&d, Win::Bags);
    let title = [a.rect[0] + 60.0, a.rect[1] + 8.0];
    d.drag(title, [title[0] - 90.0, title[1] - 40.0]);
    let b = shown(&d, Win::Bags);
    assert!((b.rect[0] - a.rect[0] + 90.0).abs() < 1.0 && (b.rect[1] - a.rect[1] + 40.0).abs() < 1.0, "{a:?} {b:?}");
    let grip = [b.rect[2] - 4.0, b.rect[3] - 4.0];
    d.drag(grip, [grip[0] - 80.0, grip[1] - 60.0]);
    let c = shown(&d, Win::Bags);
    assert!((c.rect[2] - b.rect[2] + 80.0).abs() < 1.5 && (c.rect[3] - b.rect[3] + 60.0).abs() < 1.5, "{b:?} {c:?}");
    assert!((c.rect[0] - b.rect[0]).abs() < 1.0);
    // Ctrl and the wheel, which without it goes down the bags
    let at = render::ui::window_from_frame(SIZE, mid(c.rect));
    let at = (at[0] as f64, at[1] as f64);
    d.p.ctrl = true;
    assert!(d.p.book_wheel(at, SIZE, 1.0));
    d.p.ctrl = false;
    d.frames(1);
    assert!(shown(&d, Win::Bags).k > c.k);
    assert!(d.p.book_wheel(at, SIZE, -1.0));
    d.frames(1);
    assert_eq!(d.p.floats.bags.top, 1);
    crate::hudlayout::reset();
    d.frames(1);
    assert_eq!(shown(&d, Win::Bags).rect, a.rect, "Reset HUD Layout");
    // the search has the keyboard while it is typed in, and only then
    let field = find(&d, Win::Bags, &|a| a == Act::Field);
    d.click(field, false);
    assert!(d.p.extras_typing());
    d.typed("ring");
    let left: Vec<_> = d.p.floats.hits.iter().filter(|h| matches!(h.act, Act::Item(_))).collect();
    assert_eq!(left.len(), 1, "one ring in the bags");
    assert!(d.key(Typed::Escape));
    assert!(!d.p.extras_typing() && d.p.floats.is_open(Win::Bags), "Escape lets the line go first");
    // a right click puts on, takes off; the click is not the world's
    sent(&mut d);
    let dagger = d.p.dump.inventory.items.iter().position(|i| i.item.name == "Rusty Dagger").unwrap();
    let cell = find(&d, Win::Bags, &|a| a == Act::Item(dagger));
    d.click(cell, true);
    assert_eq!(sent(&mut d).len(), 1, "used");
    open(&mut d, 'C');
    let at = find(&d, Win::Character, &|a| matches!(a, Act::Slot(0, Some(_))));
    d.click(at, true);
    assert_eq!(sent(&mut d).len(), 1, "taken off");
    // dragged from the bags to its place, and to one that does not take it
    d.click([shown(&d, Win::Bags).rect[0] + 40.0, shown(&d, Win::Bags).rect[1] + 8.0], false);
    let cell = find(&d, Win::Bags, &|a| a == Act::Item(dagger));
    let hand = find(&d, Win::Character, &|a| matches!(a, Act::Slot(14, _)));
    d.drag(cell, hand);
    assert_eq!(sent(&mut d).len(), 1, "put in the hand");
    d.drag(cell, find(&d, Win::Character, &|a| matches!(a, Act::Slot(3, None))));
    assert!(sent(&mut d).is_empty(), "no dagger round the neck");
    // over the world: asked first
    d.drag(cell, [400.0, 120.0]);
    assert!(d.p.floats.ask.is_some() && sent(&mut d).is_empty());
    assert!(d.key(Typed::Escape));
    // its menu, and what it destroys only when told to
    d.click(cell, false);
    let menu = d.p.floats.menu.clone().expect("a click has its menu");
    let n = menu.rows.iter().position(|r| r.0 == "Destroy").unwrap();
    let row = d.p.floats.hits.iter().find(|h| h.act == Act::Row(n)).unwrap().rect;
    d.click(mid(row), false);
    assert!(d.p.floats.ask.is_some() && sent(&mut d).is_empty());
    assert!(d.key(Typed::Escape));
    assert!(d.p.floats.ask.is_none() && d.p.floats.open.len() == 2 && sent(&mut d).is_empty());
    std::thread::sleep(std::time::Duration::from_millis(500));
    d.click(cell, false);
    let row = d.p.floats.hits.iter().find(|h| h.act == Act::Row(n)).unwrap().rect;
    d.click(mid(row), false);
    let yes = d.p.floats.hits.iter().find(|h| h.act == Act::Answer(0)).unwrap().rect;
    d.click(mid(yes), false);
    assert_eq!(sent(&mut d).len(), 1, "destroyed");
    d.p.waiting = false;
    // an ability off a bar and on, and onto a slot by hand
    for _ in 0..2 {
        d.key(Typed::Escape);
    }
    open(&mut d, 'I');
    let one = find(&d, Win::Abilities, &|a| a == Act::Ability(1));
    d.click(one, true);
    let m = sent(&mut d);
    assert_eq!(m.len(), 1, "{m:?}");
    let field = find(&d, Win::Abilities, &|a| a == Act::Field);
    d.click(field, false);
    d.typed("bolt");
    let free = find(&d, Win::Abilities, &|a| matches!(a, Act::Ability(id) if id > 26));
    let slot = (0..400).flat_map(|y| (0..700).map(move |x| [x as f32, 40.0 + y as f32])).find(|&f| d.p.pc_gem_at(render::ui::window_from_frame(SIZE, f), SIZE) == Some(27)).expect("a free slot on the bars");
    d.drag(free, slot);
    let m = sent(&mut d);
    assert_eq!(m.len(), 1, "put on the bar: {m:?}");
    // clicked: the bars' slots to choose from; again, they go; a slot is asked for
    d.click(free, false);
    assert!(d.p.floats.picker.is_some());
    d.click(free, false);
    assert!(d.p.floats.picker.is_none() && sent(&mut d).is_empty());
    d.click(free, false);
    let cell = d.p.floats.hits.iter().find(|h| h.act == Act::Gem(33)).expect("bar 4, slot 4").rect;
    d.click(mid(cell), false);
    let m = sent(&mut d);
    assert!(d.p.floats.picker.is_none() && m.len() == 1 && m[0].ends_with("33])"), "onto slot 33: {m:?}");
    // or the bar itself
    d.click(free, false);
    d.click(slot, false);
    let m = sent(&mut d);
    assert!(d.p.floats.picker.is_none() && m.len() == 1 && m[0].ends_with("27])"), "onto slot 27: {m:?}");
    d.click(free, false);
    assert!(d.key(Typed::Escape) && d.p.floats.picker.is_none() && d.p.floats.is_open(Win::Abilities));
    d.key(Typed::Escape);
    d.key(Typed::Escape);
    // the quests on the HUD's scroll: all of them off it and on
    d.p.session.quest_progress = build().session.quest_progress.clone();
    open(&mut d, 'J');
    assert_eq!(d.p.tracker_quests().len(), 2);
    for (on, n) in [(false, 0), (true, 2)] {
        let at = find(&d, Win::Quests, &|a| a == Act::TrackAll(on));
        d.click(at, false);
        assert_eq!(d.p.tracker_quests().len(), n);
    }
    d.key(Typed::Escape);
    // the game's own window has its keys until the world is clicked: Tab is the
    // other list's, then the next target's again
    d.p.cm_open = true;
    d.p.mode = 40;
    d.frames(3);
    assert!(d.p.mode == 0 && d.p.floats.is_open(Win::Mastery));
    assert!(d.p.floats_key("tab"));
    d.frames(1);
    assert_eq!(d.p.floats.mastery.tab, 1, "Tab: the next category");
    assert!(d.p.floats_key("`"));
    // one chosen is asked about; bought once it is said yes to
    masteries(&mut d.p);
    d.p.floats.mastery.open();
    d.p.cm.node = None;
    sent(&mut d);
    d.frames(2);
    let m = sent(&mut d);
    assert_eq!(m.len(), 1, "what it is, asked once: {m:?}");
    d.p.cm.pending = 0;
    let at = find(&d, Win::Mastery, &|a| a == Act::Skill(5));
    d.click(at, false);
    assert_eq!((d.p.floats.mastery.chosen, sent(&mut d).len()), (Some(5), 1));
    d.p.cm.pending = 0;
    masteries(&mut d.p);
    d.frames(1);
    sent(&mut d);
    let at = find(&d, Win::Mastery, &|a| a == Act::Buy);
    d.click(at, false);
    assert!(d.p.floats.ask.is_some() && sent(&mut d).is_empty(), "asked first");
    let yes = d.p.floats.hits.iter().find(|h| h.act == Act::Answer(0)).unwrap().rect;
    d.click(mid(yes), false);
    assert_eq!(sent(&mut d).len(), 1, "bought");
    d.p.cm.pending = 0;
    let at = find(&d, Win::Mastery, &|a| a == Act::Share(5));
    d.click(at, false);
    assert_eq!(d.p.floats.mastery.share, Some(45));
    sent(&mut d);
    let at = find(&d, Win::Mastery, &|a| a == Act::SetShare);
    d.click(at, false);
    d.p.cm.pending = 0;
    d.frames(2);
    assert_eq!((sent(&mut d).len(), d.p.cm.pending), (1, 1), "the share, once the last thing asked is answered");
    d.p.cm.pending = 0;
    assert!(!d.p.floats_key("w"), "walking is walking");
    d.click([700.0, 20.0], false);
    d.point([700.0, 20.0]);
    assert!(!d.p.floats_key("tab"), "the world clicked: Tab targets");
    d.point(mid(shown(&d, Win::Mastery).rect));
    assert!(d.p.floats_key("tab"), "the mouse on it");
    d.frames(4);
    assert!(d.key(Typed::Escape));
    d.frames(4);
    assert!(!d.p.floats.is_open(Win::Mastery), "Escape closes it");
    // the group search: picked with a click, a level typed, asked, and one invited
    d.p.live.open = Some(false);
    d.p.mode = 42;
    d.frames(3);
    assert!(d.p.mode == 0 && d.p.floats.is_open(Win::Group));
    let at = find(&d, Win::Group, &|a| a == Act::Pick(0, 9));
    d.click(at, false);
    let at = find(&d, Win::Group, &|a| a == Act::Level(1));
    d.click(at, false);
    assert!(d.p.extras_typing());
    d.typed("44");
    d.key(Typed::Enter);
    assert!(!d.p.extras_typing());
    sent(&mut d);
    let at = find(&d, Win::Group, &|a| a == Act::Go);
    d.click(at, false);
    assert_eq!(sent(&mut d).len(), 1, "one search");
    let q = d.p.floats.groups.query();
    assert_eq!((q.classes, q.races, q.max), (1 << 9, -1, 44));
    d.p.live.part.busy = false;
    d.p.live.part.found = vec![crate::groupsearch::Found { name: "Isolde".into(), level: 20, id: 0x901, ..Default::default() }];
    d.frames(1);
    let at = find(&d, Win::Group, &|a| a == Act::Person(0));
    d.click(at, false);
    assert!(d.p.floats_key("up") && !d.p.floats_key("w"));
    assert_eq!(d.p.floats.people[&Win::Group].one().map(|l| l.id), Some(0x901));
    d.key(Typed::Escape);
    // the factions: every page asked for in turn, one put on the screen
    d.p.faction_open = true;
    d.p.mode = 41;
    d.p.factions.reset();
    sent(&mut d);
    d.frames(2);
    assert!(d.p.floats.is_open(Win::Factions));
    for page in 0..2 {
        (d.p.factions.page, d.p.factions.pages, d.p.factions.ready) = (page, 2, true);
        d.p.factions.list = vec![(crate::ui::wide(["Militia", "Guards"][page as usize]), 100)];
        d.frames(2);
        assert_eq!(sent(&mut d).len(), 1 - page as usize, "page {page}");
    }
    assert_eq!(d.p.floats.standings.all.len(), 2);
    let at = find(&d, Win::Factions, &|a| a == Act::Faction(1));
    d.click(at, false);
    let at = find(&d, Win::Factions, &|a| a == Act::Follow);
    d.click(at, false);
    assert_eq!(d.p.faction_follow.name(), "Militia");
    d.key(Typed::Escape);
    // people: a double click writes to one, and the window is there after it
    open(&mut d, 'O');
    let who = find(&d, Win::Friends, &|a| a == Act::Person(0));
    d.click(who, false);
    d.click(who, false);
    d.frames(3);
    assert!(d.p.keyboard_typing(), "a message begun");
    assert!(d.p.floats.is_open(Win::Friends));
    // with the option off, the pages as they were
    crate::settings::testing::reset(false);
    crate::hudlayout::testing_reset();
}

/// The character's window draws the player on whatever a real window is made in,
/// not only on what the shots are: one that is not theirs closed the game as the
/// window opened (2026-12-24). Any refusal of the graphics card's fails it.
#[test]
#[ignore = "manual offline GPU fixture: requires local disc and output directory"]
fn the_character_is_drawn_in_every_windows_form() {
    let (mut lib, source, _) = offline_assets();
    crate::settings::testing::reset(false);
    crate::settings::set_ui_mode(true).unwrap();
    let scene = source.scene(&lib);
    let (w, _, _) = source.walker(&mut lib, &scene).expect("offline world walker");
    for format in [wgpu::TextureFormat::Bgra8Unorm, wgpu::TextureFormat::Rgba8Unorm] {
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle_from_env());
        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions::default())).unwrap();
        let (device, queue) = pollster::block_on(adapter.request_device(&render::packed::device_descriptor(&adapter))).unwrap();
        device.on_uncaptured_error(std::sync::Arc::new(move |e: wgpu::Error| panic!("{format:?}: {e}")));
        let mut r = render::Renderer::new(&device, &queue, format);
        let mut p = build();
        p.take_modules(None);
        p.attach_ui(&mut r, &device, &queue, format, &lib);
        assert!(p.open_window(SHORTCUTS.iter().position(|s| s.0 == 'C').unwrap()));
        for k in 0..4i64 {
            p.hud(r.ui.as_mut().unwrap(), &w, 1000 + 40 * k, glam::Mat4::IDENTITY, SIZE, true);
            p.frame_doll(&lib, &mut Gpu { renderer: &mut r, device: &device, queue: &queue }, 1000 + 40 * k, true);
        }
        assert!(p.floats.portrait.texture().is_some(), "{format:?}: drawn");
        // and laid in the window, on a target of the window's own
        p.hud(r.ui.as_mut().unwrap(), &w, 1200, glam::Mat4::IDENTITY, SIZE, true);
        let make = |format, usage| device.create_texture(&wgpu::TextureDescriptor { label: Some("test"), size: wgpu::Extent3d { width: SIZE.0, height: SIZE.1, depth_or_array_layers: 1 }, mip_level_count: 1, sample_count: 1, dimension: wgpu::TextureDimension::D2, format, usage, view_formats: &[] }).create_view(&Default::default());
        let color = make(format, wgpu::TextureUsages::RENDER_ATTACHMENT);
        let depth = make(render::DEPTH_FORMAT, wgpu::TextureUsages::RENDER_ATTACHMENT);
        let mut enc = device.create_command_encoder(&Default::default());
        r.draw(&queue, &mut enc, &color, &depth, &render::View::daylight(glam::Mat4::IDENTITY), &[]);
        let n = r.ui.as_ref().unwrap().quads.len();
        r.draw_ui(&device, &mut enc, &color, &depth, SIZE, 0..n);
        queue.submit([enc.finish()]);
        device.poll(wgpu::PollType::wait_indefinitely()).unwrap();
    }
    crate::settings::testing::reset(false);
}

/// The loot window worked by hand: a corpse opened at the mouse, one thing taken with a
/// click, the rest with a key; left, walked away from, taken whole, shared out.
#[test]
#[ignore]
fn a_corpse_looted_by_hand() {
    use crate::extras::field::Typed;
    use crate::floats::{Act, Answer, loot};
    let mut d = Desk::new();
    dress(&mut d.p, &[1, 2, 3]);
    d.p.session.conn = fixture_play().session.conn;
    for i in &mut d.p.dump.inventory.items {
        i.quantity = i.quantity.min(14);
    }
    d.frames(3);
    let sent = |d: &mut Desk| -> Vec<Vec<u8>> {
        std::mem::take(d.p.session.record.get_or_insert_with(Vec::new)).into_iter().map(|m| m.1).filter(|m| m.len() > 1 && matches!(u16::from_le_bytes([m[0], m[1]]), 0x0015 | 0x0016 | 0x0019 | 0x001A)).collect()
    };
    let msg = |op: u16, w: &[u32]| {
        let mut m = net::stream::Writer::op(op);
        for v in w {
            m.u32(*v);
        }
        m.data
    };
    // a corpse at the player's feet, targeted
    let id = d.p.target;
    d.walk(400.0);
    let feet = d.p.floats.here;
    let e = d.p.entities.slots.iter_mut().flatten().find(|e| e.id == id).unwrap();
    e.p18 |= 2;
    e.p19 = 0;
    e.pos = feet;
    let open = |d: &mut Desk, at: [f32; 2]| {
        d.point(at);
        d.p.attack_press();
        d.p.attack_release();
        // the server's 0x0018, as its handler leaves it
        d.p.npcw.corpse = Some(remains());
        d.p.npcw.loot_open = true;
        d.p.mode = 1;
        d.frames(3);
    };
    let take = |d: &Desk, k: u32| mid(d.p.floats.hits.iter().find(|h| h.act == Act::Loot(loot::Do::Take(k))).unwrap_or_else(|| panic!("no {k}")).rect);
    sent(&mut d);
    let at = [330.0, 180.0];
    open(&mut d, at);
    assert_eq!(sent(&mut d), vec![msg(0x0015, &[id])]);
    assert!(d.p.floats.is_open(Win::Loot) && d.p.mode == 0 && d.p.look_free(), "play goes on");
    let first = d.p.floats.hit(at).map(|h| h.act);
    assert_eq!(first, Some(Act::Loot(loot::Do::Take(804))), "the first is under the mouse");
    // one click, one thing; not asked for twice, and gone when the server says
    d.click(at, false);
    d.click(at, false);
    assert_eq!(sent(&mut d), vec![msg(0x0019, &[804, 3])]);
    let had = d.p.dump.inventory.items.iter().filter(|i| i.item.name == "Bone Chips").map(|i| i.quantity).sum::<i64>();
    d.p.msg_0019(0);
    d.frames(2);
    assert_eq!(d.p.dump.inventory.items.iter().filter(|i| i.item.name == "Bone Chips").map(|i| i.quantity).sum::<i64>(), had + 3);
    assert_eq!(d.p.floats.hit(at).map(|h| h.act), Some(Act::Loot(loot::Do::Take(801))), "the next is where it was");
    // a right click does the same; dragged into the bags too
    d.click(at, true);
    assert_eq!(sent(&mut d), vec![msg(0x0019, &[801, 2])]);
    d.p.floats.raise(Win::Bags);
    d.frames(3);
    let from = take(&d, 805);
    let bag = d.p.floats.shown.iter().find(|s| s.win == Win::Bags).unwrap().rect;
    d.drag(from, [(bag[0] + bag[2]) / 2.0, bag[3] - 40.0]);
    assert_eq!(sent(&mut d), vec![msg(0x0019, &[805, 1])]);
    d.p.close_float(Win::Bags);
    d.frames(2);
    // the arrows pick one for the key
    d.point(at);
    assert!(d.p.floats_key("up"));
    assert_eq!(d.p.floats.loot.picked, Some(808));
    assert!(d.p.floats_key("e"));
    assert_eq!(sent(&mut d), vec![msg(0x0019, &[808, 1])]);
    // the key alone takes all; the last gone, the corpse is left
    assert!(d.p.floats_key("e") && d.p.floats_key("e"));
    assert_eq!(sent(&mut d), vec![msg(0x001A, &[])]);
    d.p.npcw.corpse.as_mut().unwrap().items.clear();
    d.frames(2);
    assert!(!d.p.floats.is_open(Win::Loot) && d.p.floats.loot.who.is_none());
    assert_eq!(sent(&mut d), vec![msg(0x0016, &[])]);
    assert!(!d.p.floats_key("e"), "the key is the game's again");
    d.p.npcw.corpse = None;
    // the loot key twice is all of it
    open(&mut d, [600.0, 440.0]);
    let r = d.p.floats.shown.iter().find(|s| s.win == Win::Loot).unwrap().rect;
    assert!(r[3] <= 448.5, "kept on the screen: {r:?}");
    d.p.attack_press();
    d.p.attack_release();
    assert_eq!(sent(&mut d), vec![msg(0x0015, &[id]), msg(0x001A, &[])]);
    // Escape leaves it
    assert!(d.key(Typed::Escape));
    assert!(!d.p.floats.is_open(Win::Loot));
    assert_eq!(sent(&mut d), vec![msg(0x0016, &[])]);
    d.p.npcw.corpse = None;
    // walked away from
    open(&mut d, at);
    d.walk(40.0);
    assert!(!d.p.floats.is_open(Win::Loot));
    d.walk(-40.0);
    assert_eq!(sent(&mut d), vec![msg(0x0015, &[id]), msg(0x0016, &[])]);
    d.p.npcw.corpse = None;
    // Shift: taken whole, no window
    d.p.shift = true;
    open(&mut d, at);
    d.p.shift = false;
    assert!(!d.p.floats.is_open(Win::Loot));
    d.wait(350);
    assert_eq!(sent(&mut d), vec![msg(0x0015, &[id]), msg(0x001A, &[])]);
    // what stays on it brings the window
    d.wait(1300);
    assert!(d.p.floats.is_open(Win::Loot));
    d.key(Typed::Escape);
    d.p.npcw.corpse = None;
    sent(&mut d);
    // full bags: told why, nothing asked
    open(&mut d, at);
    let cap = crate::inventory::pack_cap();
    let spare = d.p.dump.inventory.items.clone();
    while d.p.dump.inventory.items.len() < cap {
        let n = d.p.dump.inventory.items.len() as u32;
        d.p.dump.inventory.items.push(net::dump::NetItem { inv_index: 3000 + n, ..thing(&format!("Odd Stone {n}"), 1, -1, 1, 0, 0) });
    }
    d.p.dump.inventory.items.retain(|i| i.item.name != "Rusty Dagger" || i.equip_slot != -1);
    while d.p.dump.inventory.items.len() < cap {
        d.p.dump.inventory.items.push(net::dump::NetItem { inv_index: 4000, ..thing("Odd Rock", 1, -1, 1, 0, 0) });
    }
    d.frames(2);
    sent(&mut d);
    d.click(take(&d, 803), false);
    assert!(sent(&mut d).is_empty(), "no room");
    d.p.dump.inventory.items = spare;
    // nor is a full stack added to
    d.p.dump.inventory.items.iter_mut().find(|i| i.item.name == "Bone Chips").unwrap().quantity = 20;
    d.frames(2);
    d.click(take(&d, 804), false);
    assert!(sent(&mut d).is_empty(), "the stack is full");
    // a raid's master looter: a click picks, a name asks, the answer gives
    d.p.npcw.loot.ml.set(Some(net::raid::MasterLoot { seconds: 60, members: vec![(0x700, "Tarin".into()), (0x701, "Vaelstor".into())] }));
    d.frames(2);
    d.click(take(&d, 803), false);
    assert_eq!(d.p.floats.loot.picked, Some(803));
    assert!(sent(&mut d).is_empty());
    let who = mid(d.p.floats.hits.iter().find(|h| h.act == Act::Loot(loot::Do::Give(0x701))).unwrap().rect);
    d.click(who, false);
    let ask = d.p.floats.ask.as_ref().expect("asked first");
    assert_eq!((ask.words.as_str(), ask.answers[0].1), ("Give Rusty Dagger to Vaelstor?", Answer::Assign(803, 0x701)));
    assert!(sent(&mut d).is_empty());
    d.key(Typed::Escape);
    assert!(d.p.floats.ask.is_none() && d.p.floats.is_open(Win::Loot));
    // the server's own word closes it, and nothing more is said to it
    d.p.npcw_opcode(0x0016, &[]);
    d.frames(2);
    assert!(!d.p.floats.is_open(Win::Loot) && sent(&mut d).is_empty());
    // Pop-up Windows off: the full page, as it was
    let on = crate::settings::client();
    crate::settings::set_client(on.clone().stone_with(|s| s.popups = false));
    open(&mut d, at);
    assert!(d.p.mode == 1 && !d.p.floats.is_open(Win::Loot));
    crate::settings::set_client(on);
}

/// Find and a creature's drops worked by hand: typed for, gone through with the keys and
/// the mouse, a waypoint put; a right click's list, a region's row opened, a thing looked up.
#[test]
#[ignore]
fn find_and_drops_by_hand() {
    use crate::extras::field::Typed;
    use crate::floats::{Act, drops, find};
    let mut d = Desk::new();
    dress(&mut d.p, &[1, 2, 3]);
    d.p.session.conn = fixture_play().session.conn;
    d.frames(3);
    #[track_caller]
    fn at(d: &Desk, want: &dyn Fn(Act) -> bool) -> [f32; 2] {
        mid(d.p.floats.hits.iter().rev().find(|h| want(h.act)).expect("nothing like it").rect)
    }
    let name = |d: &Desk| d.p.floats.find.chosen.and_then(|t| find::index().entry(t)).map(|e| e.name.clone()).unwrap_or_default();
    // Ctrl+F: up over the game, its line to type in; again: away
    assert!(d.p.finder_key('f') && crate::extras::finder::up().is_none());
    d.frames(2);
    assert!(d.p.floats.is_open(Win::Find) && d.p.mode == 0 && d.p.extras_typing() && !d.p.floats.find.hits.is_empty());
    assert!(d.p.finder_key('f') && !d.p.floats.is_open(Win::Find));
    // an item, of the whole of the database
    d.p.finder_key('f');
    d.typed("deathfist tun");
    d.frames(2);
    assert_eq!(name(&d), "Deathfist Tunic");
    assert!(d.p.floats.find.page.as_ref().unwrap().3.lines.iter().any(|l| l.words.contains("101")), "its armour");
    // Tab goes on to the next kind, with what is typed kept
    d.key(Typed::Tab);
    d.frames(2);
    assert_eq!((d.p.floats.find.tab, d.p.floats.find.hits.len()), (1, 0));
    let tab = at(&d, &|a| a == Act::Tab(0));
    d.click(tab, false);
    assert!(d.p.floats.find.tab == 0 && !d.p.extras_typing(), "the game has the keys again");
    // someone, by the keys: Enter puts the waypoint
    d.p.finder_key('f');
    for _ in 0..24 {
        d.key(Typed::Backspace);
    }
    d.typed("merchant yulia");
    d.frames(2);
    assert_eq!(name(&d), "Merchant Yulia");
    let before = d.p.map.waypoint(0);
    d.key(Typed::Enter);
    d.frames(2);
    assert!(d.p.map.waypoint(0).is_some() && d.p.map.waypoint(0) != before && d.p.floats.is_open(Win::Find) && !d.p.extras_typing());
    // from her to what she sells, and back
    let row = d.p.floats.find.page.as_ref().unwrap().3.lines.iter().position(|l| l.words.eq_ignore_ascii_case("plain robe")).unwrap();
    let robe = at(&d, &|a| a == Act::Find(find::Do::Line(row)));
    d.point(robe);
    d.frames(2);
    assert_eq!(d.p.floats.tip.as_ref().map(|t| t.title.to_lowercase()).as_deref(), Some("plain robe"), "its numbers under the mouse");
    d.click(robe, false);
    assert_eq!(name(&d).to_lowercase(), "plain robe");
    let back = at(&d, &|a| a == Act::Find(find::Do::Back));
    d.click(back, false);
    assert_eq!(name(&d), "Merchant Yulia");
    // one of the list with a click, the arrows from it, the wheel
    let second = at(&d, &|a| a == Act::Find(find::Do::Pick(1)));
    d.click(second, false);
    let was = name(&d);
    assert!(d.p.floats_key("down"));
    d.frames(2);
    assert_ne!(name(&d), was);
    assert!(d.p.floats_wheel(second, -3.0, false));
    assert_eq!(d.p.floats.find.top, d.p.floats.find.most.min(3));
    assert!(d.key(Typed::Escape) && !d.p.floats.is_open(Win::Find));
    // ---- a creature's drops: a right click on it asks
    let sent = |d: &mut Desk| std::mem::take(d.p.session.record.get_or_insert_with(Vec::new)).into_iter().filter(|m| m.1.starts_with(&0x7EFBu16.to_le_bytes())).count();
    let id = {
        let e = d.p.entities.slots.iter_mut().flatten().find(|e| e.creature.as_ref().is_some_and(|c| c.p256 == 0)).unwrap();
        e.creature.as_mut().unwrap().npc_flags &= !0x80;
        e.p18 &= !2;
        e.id
    };
    d.p.session.mob_details_offer = true;
    sent(&mut d);
    assert!(d.p.mob_details_click(Some(id)));
    d.frames(2);
    assert!(sent(&mut d) == 1 && d.p.floats.is_open(Win::Drops) && d.p.mode == 0 && d.p.look_free());
    // too soon: it is asked again by itself
    d.p.mobwnd.record(net::mobdetails::Answer { id, status: net::mobdetails::Status::TooSoon, details: None });
    d.wait(1700);
    assert_eq!(sent(&mut d), 1);
    d.p.mobwnd.record(net::mobdetails::Answer { id, status: net::mobdetails::Status::Shown, details: Some(gnoll()) });
    d.frames(2);
    let line = |d: &Desk, want: &str| d.p.floats.drops.lines.iter().position(|l| matches!(l, drops::Line::Thing { name, .. } if name == want));
    let many = d.p.floats.drops.lines.iter().position(|l| matches!(l, drops::Line::Many { .. })).unwrap();
    // over a thing: its chance and its numbers
    let k = line(&d, "Cracked Gnoll Fang").unwrap();
    let fang = at(&d, &|a| a == Act::Drops(drops::Do::Line(k)));
    d.point(fang);
    d.frames(2);
    let tip = d.p.floats.tip.clone().expect("said");
    assert!(tip.title == "Cracked Gnoll Fang" && tip.lines[0].0.starts_with("51% a kill, about 1 in 2") && tip.icon != 0, "{tip:?}");
    // a kind's row laid open, and shut
    let n = d.p.floats.drops.lines.len();
    d.p.floats.drops.top = many as i32;
    d.frames(2);
    let row = at(&d, &|a| a == Act::Drops(drops::Do::Line(many)));
    d.click(row, false);
    assert_eq!(d.p.floats.drops.lines.len(), n + 30, "every gem there is");
    d.p.floats.drops.top = many as i32;
    d.frames(2);
    let row = at(&d, &|a| a == Act::Drops(drops::Do::Line(many)));
    let may = d.p.floats.drops.lines.iter().position(|l| matches!(l, drops::Line::Thing { inside: true, .. })).unwrap();
    let to = at(&d, &|a| a == Act::Drops(drops::Do::Line(may)));
    let drops::Line::Thing { name: want, .. } = d.p.floats.drops.lines[may].clone() else { panic!() };
    // a thing in it looked up
    d.click(to, false);
    assert!(d.p.floats.is_open(Win::Find) && name(&d) == want);
    d.key(Typed::Escape);
    let row2 = at(&d, &|a| a == Act::Drops(drops::Do::Line(many)));
    assert_eq!(row2, row, "where it was left");
    d.click(row2, false);
    assert_eq!(d.p.floats.drops.lines.len(), n);
    // ---- narrowed: a name typed, with a click or Ctrl+F over it
    use crate::floats::sift::{self, Pick};
    let sift = |d: sift::Do| Act::Drops(drops::Do::Sift(d));
    let over = at(&d, &|a| a == Act::Drops(drops::Do::Mine));
    d.point(over);
    assert!(!d.p.extras_typing() && d.p.finder_key('f') && d.p.extras_typing());
    assert!(!d.p.floats.is_open(Win::Find) && d.p.floats.typing_in() == Some(Win::Drops));
    d.typed("fang");
    d.frames(2);
    assert!(line(&d, "Cracked Gnoll Fang").is_some() && line(&d, "Rusty Dagger").is_none());
    assert!(d.p.floats.drops.left < 10 && d.p.floats.drops.all > 300, "of all there is: its kinds' things too");
    d.key(Typed::Enter);
    assert!(!d.p.extras_typing() && d.p.floats.drops.sift.field.text == "fang", "the game has the keys, the list is as it was");
    let clear = at(&d, &|a| a == Act::Clear);
    d.click(clear, false);
    assert_eq!(d.p.floats.drops.lines.len(), n);
    // a list down, one of it chosen with the mouse: a region's row is open at what fits
    let class = at(&d, &|a| a == sift(sift::Do::Open(Pick::Class)));
    d.click(class, false);
    assert_eq!(d.p.floats.drops.sift.open, Some(Pick::Class));
    let wizard = at(&d, &|a| a == sift(sift::Do::Choose(Pick::Class, 13)));
    d.click(wizard, false);
    assert!(d.p.floats.drops.sift.open.is_none() && d.p.floats.drops.sift.picked(Pick::Class) == 13);
    assert!(d.p.floats.drops.lines.iter().any(|l| matches!(l, drops::Line::Thing { inside: true, .. })) && line(&d, "Bone Chips").is_none());
    // its x puts it back; a press off a list only puts that away
    let x = at(&d, &|a| a == sift(sift::Do::Choose(Pick::Class, sift::ANY)));
    d.click(x, false);
    assert_eq!((d.p.floats.drops.sift.picked(Pick::Class), d.p.floats.drops.lines.len()), (sift::ANY, n));
    let chance = at(&d, &|a| a == sift(sift::Do::Open(Pick::Band)));
    d.click(chance, false);
    d.click(over, false);
    assert!(d.p.floats.drops.sift.open.is_none() && !d.p.floats.drops.mine, "what was under the press is not pressed");
    // by the keys: down to it, Enter; Escape puts a list away and not the window
    d.click(chance, false);
    for _ in 0..4 {
        assert!(d.p.floats_key("down"));
    }
    assert!(d.p.floats_key("enter"));
    d.frames(2);
    assert_eq!(d.p.floats.drops.sift.picked(Pick::Band), 3, "rare");
    assert!(d.p.floats.drops.lines.iter().all(|l| !matches!(l, drops::Line::Thing { band, .. } if *band != drops::Band::Rare)));
    d.click(chance, false);
    assert!(d.key(Typed::Escape) && d.p.floats.is_open(Win::Drops) && d.p.floats.drops.sift.open.is_none());
    d.click(chance, true);
    assert_eq!(d.p.floats.drops.sift.picked(Pick::Band), sift::ANY, "the right button: any");
    // the levels: typed, with Tab to the other; stepped; the wheel over them
    let least = at(&d, &|a| a == sift(sift::Do::Level(0)));
    d.click(least, false);
    assert!(d.p.extras_typing());
    d.typed("1x2");
    d.key(Typed::Tab);
    d.typed("20");
    d.key(Typed::Enter);
    d.frames(2);
    assert_eq!((d.p.floats.drops.sift.levels, d.p.extras_typing()), ([Some(12), Some(20)], false));
    assert!(line(&d, "Deer Horn").is_some() && line(&d, "Rusty Dagger").is_none());
    let more = at(&d, &|a| a == sift(sift::Do::Step(1, 1)));
    d.click(more, false);
    assert!(d.p.floats_wheel(least, 1.0, false));
    assert_eq!(d.p.floats.drops.sift.levels, [Some(13), Some(21)]);
    d.click(least, true);
    assert_eq!(d.p.floats.drops.sift.levels, [None, Some(21)]);
    // in another order; all of it back at once
    let order = at(&d, &|a| a == sift(sift::Do::Open(Pick::Sort)));
    d.click(order, false);
    let by_name = at(&d, &|a| a == sift(sift::Do::Choose(Pick::Sort, 3)));
    d.click(by_name, false);
    assert!(!d.p.floats.drops.lines.iter().any(|l| matches!(l, drops::Line::Head(..))));
    let reset = at(&d, &|a| a == sift(sift::Do::Reset));
    d.click(reset, false);
    assert!(!d.p.floats.drops.sift.touched() && d.p.floats.drops.lines.len() == n);
    let mine = at(&d, &|a| a == Act::Drops(drops::Do::Mine));
    d.click(mine, false);
    assert!(d.p.floats.drops.mine && d.p.floats.drops.lines.len() <= n);
    assert!(d.key(Typed::Escape) && !d.p.floats.is_open(Win::Drops) && !d.p.mobwnd.is_open());
    // Pop-up Windows off: the window as it was
    let on = crate::settings::client();
    crate::settings::set_client(on.clone().stone_with(|s| s.popups = false));
    assert!(d.p.mob_details_click(Some(id)));
    d.frames(2);
    assert!(d.p.mobwnd.is_open() && !d.p.floats.is_open(Win::Drops));
    d.p.mobwnd.close();
    assert!(d.p.finder_key('f') && crate::extras::finder::up().is_some());
    crate::settings::set_client(on);
}

/// A thing of the guide's as someone wears it, worn a little.
fn linked(name: &str, slot: i64) -> net::dump::NetItem {
    let mut it = crate::extras::database::record(name).unwrap_or_else(|| panic!("no {name}"));
    (it.equip_slot, it.quantity) = (slot, 1);
    it.cur_hp = it.item.max_hp * 9 / 10;
    it
}

/// A line of the chat with `names` linked in it.
fn say_links(p: &mut Play, names: &[(&str, u32)]) {
    let mut text = "Alliance: look at ".to_string();
    let mut links = Vec::new();
    for (n, &(name, id)) in names.iter().enumerate() {
        if n > 0 {
            text.push_str(" and ");
        }
        links.push(net::itemlink::ChatLink { start: text.len() as u16, len: name.len() as u16, id });
        text.push_str(name);
    }
    let now = p.session.now();
    p.chat_pending.push((text, [1.0; 4], now, links, None, true, None));
}

/// An item linked in the chat, clicked: the card its like has in the bags, beside the
/// chat and off the bars, with what it gives and takes against what is worn though someone
/// else wears it; a second beside it; moved by any of it, closed by its X and by Escape,
/// and no click through it.
#[test]
#[ignore = "manual offline GPU interaction test: requires local disc"]
fn linked_items_by_hand() {
    let mut d = Desk::new();
    dress(&mut d.p, &item_icons(&d.lib));
    d.p.dump.player.level = 60;
    d.p.session.item_links_offer = true;
    say_links(&mut d.p, &[("Fire Newt Helm", 7)]);
    d.frames(4);
    let at = |d: &Desk, k: usize| { let w = d.p.link_on_screen(SIZE, k).expect("a link in the chat"); render::ui::frame_from_window(SIZE, [w.0 as f32, w.1 as f32]) };
    let link = at(&d, 0);
    d.click(link, false);
    let card = |d: &Desk, id: u32| { let s = &d.p.links; s.windows.iter().position(|w| w.id == id).map(|i| s.stone.card[s.slots()[i]]) };
    let wait = card(&d, 7).expect("up while it is asked for");
    d.p.links.record(7, Some(linked("Fire Newt Helm", 0)));
    d.frames(3);
    let up = card(&d, 7).unwrap();
    assert!(up.rect[3] - up.rect[1] > wait.rect[3] - wait.rect[1] + 60.0, "{wait:?} {up:?}");
    let over = |a: [f32; 4], b: [f32; 4]| a[0] < b[2] && a[2] > b[0] && a[1] < b[3] && a[3] > b[1];
    let piece = |p| crate::hudlayout::drawn(p).unwrap();
    use crate::hudlayout::Piece;
    assert!(!over(up.rect, piece(Piece::Chat)) && !over(up.rect, piece(Piece::SpellBars)), "{up:?}");
    // a press on it is its own, and so is a right click
    let target = d.p.target;
    d.click(mid(up.rect), true);
    d.click(mid(up.rect), false);
    assert!(d.p.target == target && d.p.extras.menu.is_none() && d.p.links.windows.len() == 1);
    // moved
    let from = [up.rect[0] + 40.0, up.rect[1] + 60.0];
    d.drag(from, [from[0] + 70.0, from[1] - 30.0]);
    let moved = card(&d, 7).unwrap();
    assert!((moved.rect[0] - up.rect[0] - 70.0).abs() < 1.0 && (moved.rect[1] - up.rect[1] + 30.0).abs() < 1.0, "{up:?} {moved:?}");
    // a second, clear of the first; the same link again opens nothing
    say_links(&mut d.p, &[("Oaken Moss Leggings", 8)]);
    d.frames(4);
    let link = at(&d, 0);
    d.click(link, false);
    d.p.links.record(8, Some(linked("Oaken Moss Leggings", 12)));
    d.frames(3);
    d.click(link, false);
    let two = card(&d, 8).unwrap();
    assert!(d.p.links.windows.len() == 2 && !over(two.rect, moved.rect), "{two:?} {moved:?}");
    // still there while a line is typed
    d.p.open_chat_line();
    d.frames(2);
    assert!(d.p.links.stone.on);
    d.p.set_mode_zero();
    d.frames(2);
    // its X, and Escape's for the other
    d.click(mid(moved.close), false);
    assert_eq!(d.p.links.windows.iter().map(|w| w.id).collect::<Vec<_>>(), [8]);
    assert!(d.p.close_link_window());
    d.frames(1);
    assert!(!d.p.links.is_open() && !d.p.links.stone.on && !d.p.links.covers(mid(two.rect)));
    // the first's place is where it was put
    d.p.open_link(7, "Fire Newt Helm");
    d.frames(2);
    assert_eq!(card(&d, 7).unwrap().rect, moved.rect, "known at once, and where it was");
    crate::settings::testing::reset(false);
}

/// Linked items' cards for the eye: one, two with the bags up, one not known yet beside an
/// expired one, in both themes.
#[test]
#[ignore = "manual offline GPU fixture: requires local disc and output directory"]
fn offline_linked_items_png() {
    let (mut lib, src, out) = offline_assets();
    crate::settings::testing::reset(false);
    crate::settings::set_ui_mode(true).unwrap();
    let icons = item_icons(&lib);
    let kept = crate::settings::client();
    for (name, theme, second, bags) in [("one", kept.theme, None, false), ("two", kept.theme, Some(true), true), ("waiting", kept.theme, Some(false), false), ("slate", crate::skin::stone::Theme::Slate, Some(true), false)] {
        crate::settings::set_client(kept.stone_with(|s| s.theme = theme));
        let mut p = build();
        dress(&mut p, &icons);
        p.dump.player.level = 60;
        say_links(&mut p, &[("Fire Newt Helm", 7), ("Oaken Moss Leggings", 8)]);
        p.extras.pointer = Some([-20.0, 420.0]);
        p.links.open(7, "Fire Newt Helm");
        if name != "waiting" {
            p.links.record(7, Some(linked("Fire Newt Helm", 0)));
        }
        if let Some(known) = second {
            p.links.open(8, "Oaken Moss Leggings");
            p.links.record(8, known.then(|| linked("Oaken Moss Leggings", 12)));
        }
        if bags {
            up(&mut p, &Win::Bags);
        }
        take(&mut lib, &src, &out, &format!("linked-{name}"), 1500, p);
    }
    crate::settings::testing::reset(false);
}

/// The welcome's steps for the eye, in both themes.
#[test]
#[ignore = "manual offline GPU fixture: requires local disc and output directory"]
fn offline_welcome_png() {
    use crate::extras::welcome::Welcome;
    let (mut lib, src, out) = offline_assets();
    crate::settings::testing::reset(false);
    crate::settings::set_ui_mode(true).unwrap();
    let kept = crate::settings::client();
    for (name, step, key, theme) in [("play", 0, None, kept.theme), ("look", 1, None, kept.theme), ("size", 2, None, kept.theme), ("combat", 3, None, kept.theme), ("keys", 4, None, kept.theme), ("keys-b", 4, Some("b"), kept.theme), ("look-slate", 1, None, crate::skin::stone::Theme::Slate), ("keys-slate", 4, Some("tab"), crate::skin::stone::Theme::Slate)] {
        crate::settings::set_client(kept.stone_with(|s| s.theme = theme));
        let mut p = build();
        p.extras.welcome = Some(Box::new(Welcome::testing(step, key)));
        take(&mut lib, &src, &out, &format!("welcome-{name}"), 1500, p);
    }
    crate::settings::testing::reset(false);
}

/// The experience tracker for the eye: its piece on the HUD, its window's lists, small and
/// large, in both themes.
#[test]
#[ignore = "manual offline GPU fixture: requires local disc and output directory"]
fn offline_xp_png() {
    let (mut lib, src, out) = offline_assets();
    crate::settings::testing::reset(false);
    crate::settings::set_ui_mode(true).unwrap();
    let kept = crate::settings::client();
    let slate = crate::skin::stone::Theme::Slate;
    let going = |set: &dyn Fn(&mut Play)| {
        let mut p = build();
        let (level, now) = (p.dump.player.level as i64, p.session.now() as i64);
        p.extras.xp.testing((p.player.server_id as i64, "Tarin"), level, now);
        (p.dump.player.level, p.dump.player.exp) = (p.extras.xp.level(), p.extras.xp.exp());
        set(&mut p);
        p
    };
    let wnd = |p: &mut Play, tab: usize| {
        p.floats.raise(Win::Xp);
        p.floats.xp.go(tab);
    };
    let arrow = {
        let r = crate::floats::xp::arrow_rect();
        crate::hudlayout::frame_point(crate::hudlayout::Piece::Xp, [r[0] + 6.0, r[1] + 6.0], crate::hudlayout::Beyond::of(SIZE))
    };
    for (name, theme) in [("", kept.theme), ("-slate", slate)] {
        crate::settings::set_client(kept.stone_with(|s| s.theme = theme));
        let mut shot = |n: &str, p: Play| take(&mut lib, &src, &out, &format!("xp-{n}{name}"), 1500, p);
        shot("hud", going(&|_| {}));
        shot("hud-arrow", going(&|p| p.extras.pointer = Some(arrow)));
        crate::settings::set_client(crate::settings::client().stone_with(|s| s.xp_small = true));
        shot("folded", going(&|_| {}));
        shot("folded-lit", going(&|p| p.extras.pointer = Some([arrow[0] - 60.0, arrow[1]])));
        shot("folded-new", {
            let mut p = build();
            let level = p.dump.player.level as i64;
            p.extras.xp.character(p.player.server_id as i64, "Tarin", level, 0);
            let now = p.session.now() as i64;
            p.extras.xp.heard(level, crate::extras::xp::need(level) / 9, now, Default::default());
            p
        });
        for (n, part) in [("folded-hours", 40), ("folded-days", 400)] {
            let mut p = build();
            let (level, now) = (p.dump.player.level as i64, p.session.now() as i64);
            p.extras.xp.character(p.player.server_id as i64, "Tarin", level, 0);
            for k in 1..=4 {
                for s in (0..60_000).step_by(500) {
                    p.extras.xp.step(now - (5 - k) * 60_000 + s);
                }
                p.extras.xp.heard(level, crate::extras::xp::need(level) / part / 20 * k, now - (4 - k) * 60_000, Default::default());
            }
            shot(n, p);
        }
        crate::settings::set_client(crate::settings::client().stone_with(|s| s.xp_small = false));
        shot("spots", going(&|p| {
            wnd(p, 0);
            p.extras.float_at = Some([420.0, 150.0]);
        }));
        shot("foes", going(&|p| {
            wnd(p, 1);
            p.extras.float_at = Some([420.0, 150.0]);
        }));
        shot("levels", going(&|p| {
            wnd(p, 2);
            p.extras.float_at = Some([250.0, 235.0]);
        }));
        shot("small", going(&|p| {
            wnd(p, 0);
            p.floats.place(Win::Xp);
            p.floats.places.insert(Win::Xp, crate::floats::Place { at: [0.5, 0.4], percent: 100, size: Some(Win::Xp.least()) });
        }));
        shot("wide", going(&|p| {
            wnd(p, 0);
            p.floats.place(Win::Xp);
            p.floats.places.insert(Win::Xp, crate::floats::Place { at: [0.5, 0.4], percent: 100, size: Some([620.0, 330.0]) });
        }));
        shot("new", {
            let mut p = build();
            wnd(&mut p, 0);
            p
        });
    }
    crate::settings::testing::reset(false);
}

/// The experience tracker by hand: what the server says with a monster dead beside the
/// player is its, the piece comes and opens the window, its lists and buttons do what they
/// say, and the key does it too.
#[test]
#[ignore = "manual offline GPU interaction test: requires local disc"]
fn the_xp_tracker_by_hand() {
    use crate::extras::xp::need;
    use crate::floats::{Act, xp::Do};
    use crate::hudlayout::{Piece, drawn};
    let mut d = Desk::new();
    let at = |d: &Desk, a: Act| -> [f32; 2] { mid(d.p.floats.hits.iter().find(|h| h.win == Some(Win::Xp) && h.act == a).unwrap_or_else(|| panic!("{a:?} is not there")).rect) };
    d.frames(3);
    assert!(drawn(Piece::Xp).is_none(), "nothing yet, no piece");
    let level = d.p.dump.player.level as i64;
    d.p.level_exp(level, 1000);
    d.frames(1);
    let start = d.p.extras.xp.xp;
    // the gnoll falls, and what it was worth comes
    let me = d.p.last_pos;
    {
        let e = d.p.entities.slots[1].as_mut().unwrap();
        (e.p19, e.actor_pos) = (0, me);
    }
    d.p.level_exp(level, 1000 + need(level) / 40);
    d.frames(3);
    let t = &d.p.extras.xp;
    assert_eq!((t.kills, t.xp - start, t.foes[0].name.as_str()), (1, need(level) / 40, "Gnoll Scout"));
    let piece = drawn(Piece::Xp).expect("its piece is up");
    // its arrow folds it, its foot where it was, and opens it from the same spot
    let r = crate::floats::xp::arrow_rect();
    let arrow = crate::hudlayout::frame_point(Piece::Xp, [r[0] + 6.0, r[1] + 6.0], crate::hudlayout::Beyond::of(d.p.hud_size));
    d.click(arrow, false);
    d.frames(2);
    let folded = drawn(Piece::Xp).unwrap();
    assert!(crate::settings::client().xp_small && !d.p.floats.is_open(Win::Xp));
    assert!((folded[3] - piece[3]).abs() < 0.6 && folded[3] - folded[1] < (piece[3] - piece[1]) * 0.6, "{piece:?} {folded:?}");
    // the rest of the line is still the window's
    d.click([folded[0] + 20.0, arrow[1]], false);
    d.frames(2);
    assert!(d.p.floats.is_open(Win::Xp) && d.p.floats_escape());
    d.frames(2);
    d.click(arrow, false);
    d.frames(2);
    assert!(!crate::settings::client().xp_small && drawn(Piece::Xp) == Some(piece));
    // a click on it, and another
    d.click(mid(piece), false);
    d.frames(2);
    assert!(d.p.floats.is_open(Win::Xp));
    d.p.floats.places.insert(Win::Xp, crate::floats::Place { at: [0.3, 0.3], percent: 100, size: None });
    d.frames(2);
    for n in [1, 2, 0] {
        let tab = at(&d, Act::Tab(n));
        d.click(tab, false);
        d.frames(2);
        assert_eq!(d.p.floats.xp.tab, n);
    }
    let spot = at(&d, Act::Xp(Do::Spot(0)));
    let world = d.p.extras.xp.spots[0].world;
    d.click(spot, false);
    d.frames(2);
    assert!(d.p.map.waypoint(world).is_some(), "a waypoint at the place");
    let show = at(&d, Act::Xp(Do::Show));
    d.click(show, false);
    d.frames(2);
    assert!(!crate::settings::client().xp_tracker && drawn(Piece::Xp).is_none());
    d.click(show, false);
    d.frames(2);
    assert!(crate::settings::client().xp_tracker && drawn(Piece::Xp).is_some());
    let over = at(&d, Act::Xp(Do::Reset));
    d.click(over, false);
    d.frames(2);
    assert_eq!((d.p.extras.xp.xp, d.p.extras.xp.spots.len()), (0, 1));
    // its key, there and back
    let n = SHORTCUTS.iter().position(|s| s.0 == crate::play::EXPERIENCE).unwrap();
    assert!(d.p.open_window(n) && !d.p.floats.is_open(Win::Xp));
    assert!(d.p.open_window(n) && d.p.floats.is_open(Win::Xp));
    assert!(d.p.floats_escape() && !d.p.floats.is_open(Win::Xp));
    // without the pop-ups it is told in the chat
    crate::settings::set_client(crate::settings::client().stone_with(|s| s.popups = false));
    assert!(d.p.open_window(n) && !d.p.floats.is_open(Win::Xp) && d.p.mode == 0);
    crate::settings::testing::reset(false);
    crate::hudlayout::testing_reset();
}

/// Fights for the DPS meter, as a server of layout 6 tells of them: the group's, with the
/// player's pet and a merc, or a raid's (`many`).
fn meter_fights(p: &mut Play, many: bool) {
    use net::session::{DpsLine, DpsMeter, DpsRankedTotals};
    crate::settings::set_client(crate::settings::ClientOptions { dps_meter: true, ..crate::settings::client() });
    (p.session.dps_meter_offer, p.session.dps_meter_layout) = (true, 6);
    let now = p.session.now() as i64;
    let who = |t: u32| -> Vec<DpsLine> {
        let line = |name: &str, class, damage: u32, heal: u32, taken: u32| DpsLine { name: name.into(), class, damage: damage * t, heal: heal * t, taken: taken * t, ..Default::default() };
        let mut v = vec![
            DpsLine { own: true, pet: 41 * t, merc_share: [44 * t, 12 * t, 0], ..line("Tarin", 11, 118, 9, 6) },
            line("Vaelstor", 13, 187, 0, 3),
            line("Brannoch", 0, 96, 0, 88),
            line("Sorinthe", 9, 22, 131, 4),
            line("Isolde", 6, 143, 0, 11),
            DpsLine { power: 38 * t, ..line("Mirelda", 12, 61, 0, 2) },
        ];
        if many {
            let names = ["Halvor", "Edrulian", "Thornwick", "Kellina", "Ordwyn", "Fennick", "Galadhir", "Maerwynn", "Ulfric", "Jorunn", "Aldous", "Petra", "Cormac", "Yseult"];
            v.extend(names.iter().enumerate().map(|(i, n)| line(n, (i % 14) as u8, 170 - 9 * i as u32, i as u32 * 6, 5)));
        }
        v
    };
    let mut tell = |id: u32, began: i64, secs: u32, over: bool, foes: &[(u32, &str, u8)]| {
        for s in 0..=secs {
            let lines = who(s.max(1));
            let sum = |f: &dyn Fn(&DpsLine) -> u32| lines.iter().map(f).sum::<u32>();
            let own = [sum(&|l| l.damage), sum(&|l| l.heal), sum(&|l| l.power)];
            let mercs = [sum(&|l| l.merc_share[0]), sum(&|l| l.merc_share[1]), sum(&|l| l.merc_share[2])];
            let m = DpsMeter {
                layout: 6,
                fight: id,
                over: over && s == secs,
                length_ms: s * 1000,
                total: own[0] + mercs[0],
                heal_total: own[1] + mercs[1],
                power_total: own[2] + mercs[2],
                taken_total: sum(&|l| l.taken),
                without_mercs: Some(DpsRankedTotals { totals: own, places: [1; 3] }),
                count: lines.len() as u16,
                place: 1,
                merc_lines: vec![DpsLine { merc: true, own_merc: true, damage: 44 * s.max(1), heal: 12 * s.max(1), owner: "Tarin".into(), name: "Ordelia".into(), class: 9, ..Default::default() }],
                lines,
                ..Default::default()
            };
            let at = began + i64::from(s) * 1000;
            p.extras.tally.step(at, foes.iter().map(|f| crate::dpsmeter::Foe { id: f.0, name: f.1, level: f.2, alive: true }));
            p.extras.tally.take(&m, at);
        }
    };
    tell(1, now - 300_000, 48, true, &[(1, "Gnoll Scout", 20), (2, "Gnoll Shaman", 22)]);
    tell(2, now - 200_000, 71, true, &[(3, "Fippy Darkpaw the Unbowed", 30)]);
    tell(3, now - 83_000, 83, false, &[(4, "Gnoll Shaman", 22), (5, "Gnoll Scout", 20), (6, "Gnoll Scout", 20)]);
}

/// The DPS meter for the eye: its views and tabs, a raid's, moved and small, and its cards.
#[test]
#[ignore = "manual offline GPU fixture: requires local disc and output directory"]
fn offline_meter_png() {
    use crate::dpsmeter::{Columns, Metric, View};
    use crate::settings::ClientOptions;
    let (mut lib, src, out) = offline_assets();
    crate::settings::testing::reset(false);
    crate::settings::set_ui_mode(true).unwrap();
    let kept = crate::settings::client();
    for (name, theme) in [("", kept.theme), ("-slate", crate::skin::stone::Theme::Slate)] {
        let set = |f: &dyn Fn(&mut ClientOptions)| {
            let mut c = kept.stone_with(|s| s.theme = theme);
            f(&mut c);
            crate::settings::set_client(c);
        };
        let going = |many| {
            let mut p = build();
            meter_fights(&mut p, many);
            p
        };
        let mut shot = |n: &str, p: Play| take(&mut lib, &src, &out, &format!("meter-{n}{name}"), 1500, p);
        set(&|_| {});
        shot("fight", going(false));
        shot("tip", {
            let mut p = going(false);
            p.extras.pointer = Some([615.0, 261.0]);
            p
        });
        shot("none", {
            let mut p = going(false);
            p.extras.tally = Default::default();
            p
        });
        set(&|c| c.dps_view = View::Overall);
        shot("overall", going(false));
        set(&|c| (c.dps_sort, c.dps_merc_rows) = (Metric::Healing, true));
        shot("healing", going(false));
        set(&|c| (c.dps_sort, c.dps_columns) = (Metric::Taken, Columns::All));
        shot("columns", going(false));
        set(&|c| c.dps_lines = 10);
        shot("raid", going(true));
        // where a player had it before
        set(&|_| {});
        shot("moved", {
            let p = going(false);
            crate::hudlayout::testing_text("size minimap 138\nminimap r 57 t -34\nsize quests 84\nquests r 38 m 58\nsize dps 75\ndps r 28 m 124\n");
            p
        });
        crate::hudlayout::testing_reset();
    }
    crate::settings::testing::reset(false);
}

/// The DPS meter by hand: its tabs, its views, the fights before, the mercs and Reset, each
/// clicked, and that a line's click goes a page on.
#[test]
#[ignore = "manual offline GPU interaction test: requires local disc"]
fn the_dps_meter_by_hand() {
    use crate::dpsmeter::{Do, Hit, Metric, View};
    use crate::hud::Pick;
    let mut d = Desk::new();
    meter_fights(&mut d.p, true);
    d.frames(3);
    let find = |d: &Desk, what: Do| -> Option<[f32; 2]> {
        let r = crate::hudlayout::drawn(crate::hudlayout::Piece::Meter)?;
        let hud = &d.p.hud.as_ref()?.2;
        let (mut n, mut sum) = (0.0f32, [0.0f32; 2]);
        for y in (r[1] as i32)..=(r[3] as i32) {
            for x in (r[0] as i32)..=(r[2] as i32) {
                if hud.pick([x as f32, y as f32]) == Some(Pick::Meter(Hit::Own(what))) {
                    (n, sum) = (n + 1.0, [sum[0] + x as f32, sum[1] + y as f32]);
                }
            }
        }
        (n > 8.0).then(|| sum.map(|v| (v / n).round()))
    };
    let at = |d: &Desk, what: Do| find(d, what).unwrap_or_else(|| panic!("{what:?} is not there"));
    let own = |d: &Desk| d.p.meter_own().unwrap().sheet;
    // (the scout the player is on, hurt, is in it too)
    assert_eq!((own(&d).title.as_str(), own(&d).live), ("Gnoll Shaman +3", true));
    let target = d.p.target;
    for m in [Metric::Healing, Metric::Taken, Metric::Power, Metric::Damage] {
        let to = at(&d, Do::Sort(m));
        d.click(to, false);
        assert_eq!((crate::settings::client().dps_sort, own(&d).sort), (m, m));
        assert_eq!(d.p.target, target, "nothing in the world was clicked");
    }
    // the fights before this one, and back
    let older = at(&d, Do::Turn(1));
    assert!(find(&d, Do::Turn(-1)).is_none());
    d.click(older, false);
    assert_eq!((own(&d).title.as_str(), own(&d).live), ("Fippy Darkpaw the Unbowed", false));
    d.click(older, false);
    assert_eq!(own(&d).title, "Gnoll Shaman +1");
    assert!(find(&d, Do::Turn(1)).is_none(), "the oldest");
    for _ in 0..2 {
        let newer = at(&d, Do::Turn(-1));
        d.click(newer, false);
    }
    assert!(own(&d).live);
    // all of them, mercs or none
    let all = at(&d, Do::View(View::Overall));
    d.click(all, false);
    let with = own(&d).whole;
    assert!(own(&d).overall && own(&d).fights == 3);
    let mercs = at(&d, Do::Mercs);
    d.click(mercs, false);
    assert_eq!(with - own(&d).whole, 44 * (48 + 71 + 83));
    d.click(mercs, false);
    assert_eq!(own(&d).whole, with);
    // a raid's lines, a page on and round, and by the wheel
    let first = at(&d, Do::Row(0));
    d.click(first, false);
    assert!(d.p.meter.first > 0 && find(&d, Do::Row(0)).is_none());
    for _ in 0..9 {
        if d.p.meter.first == 0 {
            break;
        }
        let row = at(&d, Do::Row(d.p.meter.first + 1));
        d.click(row, false);
    }
    assert_eq!(d.p.meter.first, 0);
    let c = render::ui::window_from_frame(SIZE, first);
    assert!(d.p.meter_wheel((c[0] as f64, c[1] as f64), SIZE, -2.0) && d.p.meter.first == 2);
    // the card of a line, once the mouse has rested
    d.point(first);
    d.wait(300);
    assert!(d.p.extras.meter_rest.up, "its card is up");
    let fight = at(&d, Do::View(View::Fight));
    d.click(fight, false);
    assert!(!own(&d).overall && d.p.meter.first == 0);
    let reset = at(&d, Do::Reset);
    d.click(reset, false);
    d.frames(2);
    assert!(own(&d).rows.is_empty() && own(&d).title == "DPS Meter");
    // off, there is none of it
    crate::settings::set_client(crate::settings::ClientOptions { dps_meter: false, ..crate::settings::client() });
    d.frames(2);
    assert!(find(&d, Do::Reset).is_none());
    crate::settings::testing::reset(false);
    crate::hudlayout::testing_reset();
}

/// A list of guilds as a server sends it, the player's `standing` with it.
fn guild_list(standing: u8, applicants: bool) -> Vec<u8> {
    use crate::guildfinder::{Applicant, Guild, Head, tests::part};
    let g = |id: u32, name: &str, members: i64, online: i64, leader: &str, message: &str, applied: bool| Guild { id, name: name.into(), members, online, leader: leader.into(), message: message.into(), applied };
    let guilds = [
        g(1, "Knights of Tunaria", 48, 11, "Vaelstor", "Friendly guild for all levels. We raid on Friday and Sunday nights, and there is always someone to group with. Healers very welcome! Send a tell to Vaelstor or Mirelda if you have a question.", false),
        g(2, "Ember and Ash", 22, 4, "Sorinthe", "Old players back for another go", true),
        g(3, "The Quiet Few", 6, 1, "Isolde", "", false),
        g(4, "Wardens of the Long Dark Below Qeynos", 131, 27, "Thornwick", "Endgame raiding, level 55 and up", false),
        g(5, "Halas Trading Company", 17, 0, "Halvor", "Crafters, come talk to us in Halas", false),
        g(6, "Freeport Irregulars", 9, 3, "Edrulian", "PvP and trouble", false),
        g(7, "Moonlit Path", 34, 6, "Aelwyn", "Role play guild, all races", false),
    ];
    let a = |id: u32, name: &str, level: i64, class: &str, race: &str, online: bool, ago: &str| Applicant { id, name: name.into(), level, class: class.into(), race: race.into(), online, ago: ago.into() };
    let who = [a(70, "Brannoch", 34, "Paladin", "Human", true, "2 hours ago"), a(71, "Liriel", 12, "Enchanter", "Dark Elf", false, "yesterday"), a(72, "Snagglefoot", 60, "Shadowknight", "Troll", true, "3 days ago")];
    let head = Head { standing, own: if standing > 0 { "The Quiet Few".into() } else { String::new() }, message: if applicants { "Small guild, good people. Casual nights, no drama.".into() } else { String::new() }, closed: false };
    part(1 | 2, &head, &guilds, if applicants { &who } else { &[] })
}

/// Find a Guild and the bars' card for the eye.
#[test]
#[ignore = "manual offline GPU fixture: requires local disc and output directory"]
fn offline_guilds_png() {
    let (mut lib, src, out) = offline_assets();
    crate::settings::testing::reset(false);
    crate::settings::set_ui_mode(true).unwrap();
    let kept = crate::settings::client();
    let slate = crate::skin::stone::Theme::Slate;
    let base = |standing: u8, applicants: bool| {
        let mut p = build();
        p.session.guild_list = true;
        p.guild_list_data(&guild_list(standing, applicants));
        p.floats.raise(Win::Guilds);
        p.floats.place(Win::Guilds);
        p
    };
    let sized = |p: &mut Play, size: [f32; 2]| {
        p.floats.places.insert(Win::Guilds, crate::floats::Place { at: [0.46, 0.30], percent: 100, size: Some(size) });
    };
    for (name, theme) in [("", kept.theme), ("-slate", slate)] {
        crate::settings::set_client(kept.stone_with(|s| s.theme = theme));
        let mut shot = |n: &str, p: Play| take(&mut lib, &src, &out, &format!("guilds-{n}{name}"), 1500, p);
        let mut p = base(0, false);
        p.floats.guilds.guild = Some(1);
        shot("browse", p);
        let mut p = base(0, false);
        p.floats.guilds.guild = Some(2);
        p.extras.float_at = Some([250.0, 170.0]);
        shot("applied", p);
        let mut p = base(1 | 2, true);
        p.floats.guilds.go(1);
        shot("ours", p);
        let mut p = base(1 | 2, false);
        p.floats.guilds.go(1);
        shot("ours-empty", p);
        let mut p = base(1 | 2, true);
        p.floats.guilds.go(1);
        p.guilds_act(crate::floats::guilds::Do::Edit);
        p.floats.guilds.note.text = "Small guild, good people. Casual nights, no drama. We are looking for a healer and anyone who likes to run the old dungeons slowly and look at everything on the way there. Tells to ".into();
        shot("write", p);
        let mut p = base(1, false);
        sized(&mut p, Win::Guilds.least());
        shot("small", p);
        let mut p = base(1 | 2, true);
        p.floats.guilds.go(1);
        sized(&mut p, Win::Guilds.least());
        shot("small-ours", p);
        let mut p = base(0, false);
        sized(&mut p, [640.0, 330.0]);
        p.floats.guilds.guild = Some(4);
        shot("wide", p);
        let mut p = build();
        p.floats.raise(Win::Guilds);
        shot("none", p);
        let mut p = build();
        p.session.guild_list = true;
        p.floats.raise(Win::Guild);
        shot("guildless", p);
        for (n, some) in [("officer", true), ("officer-none", false)] {
            let mut p = build();
            p.session.guild_list = true;
            p.guild_list_data(&guild_list(1 | 2, some));
            let me = p.dump.player.id as i32;
            p.guild.in_guild = true;
            for (id, name, class, level, rank, online) in [(me, "Tarin", 0, 35, 2, true), (9001, "Isolde", 5, 60, 3, true), (9002, "Edrulian", 3, 22, 0, false), (9003, "Mirelda", 9, 41, 1, true)] {
                p.guild.members.insert(id, crate::guild::Member { id, name: name.into(), class, race: 0, level, rank, online });
            }
            p.floats.raise(Win::Guild);
            p.floats.people.entry(Win::Guild).or_default().chosen = Some("Mirelda".into());
            shot(n, p);
        }
        // the menu's way to it, and an ability's card in the abilities' window
        let mut p = build();
        p.session.guild_list = true;
        p.open_start_menu(true);
        shot("menu", p);
        let mut p = build();
        for a in p.abilities.values_mut() {
            a.desc = "Calls a bolt of fire down on one enemy.".into();
        }
        p.floats.raise(Win::Abilities);
        p.extras.float_at = Some([250.0, 230.0]);
        shot("book", p);
        // the card over the bars
        for (n, at) in [("tip", [1155.0, 1097.0]), ("tip-side", [905.0, 1320.0])] {
            let mut p = build();
            for a in p.abilities.values_mut() {
                a.desc = "Calls a bolt of fire down on one enemy, burning it for heavy damage and a little more over the next eighteen seconds.".into();
                (a.range, a.equip_req) = (30.0, if n == "tip" { 0 } else { 0b1011 });
                if n != "tip" {
                    (a.cast_time, a.cooldown) = (3, 90);
                    a.parts = vec![net::dump::AbilityPart { name: "Bone Chips".into(), ..Default::default() }];
                }
            }
            p.spell_hover(Some(at), SIZE);
            shot(n, p);
        }
    }
    crate::settings::testing::reset(false);
}

/// Find a Guild by hand: the game's own page is taken for it, a guild picked, applied to
/// and taken back; an officer's applicants let in, turned down once that is sure, and
/// written to; the notice typed, let go of and kept; the keys, and the guild's window's way
/// to it; without the pop-ups it is the page.
#[test]
#[ignore = "manual offline GPU interaction test: requires local disc"]
fn find_a_guild_by_hand() {
    use crate::floats::{Act, guilds::Do};
    use crate::guildfinder::{FinderUp, MSG_GUILD_LIST};
    let mut d = Desk::new();
    let at = |d: &Desk, a: Act| -> [f32; 2] { mid(d.p.floats.hits.iter().rev().find(|h| h.win == Some(Win::Guilds) && h.act == a).unwrap_or_else(|| panic!("{a:?} is not there")).rect) };
    let there = |d: &Desk, a: Act| d.p.floats.hits.iter().any(|h| h.win == Some(Win::Guilds) && h.act == a);
    let sent = |d: &Desk| d.p.session.record.as_deref().and_then(|r| r.last()).map(|(_, m)| m.clone());
    let own = |d: &mut Desk, d2: Do| {
        let p = at(d, Act::Guild(d2));
        d.click(p, false);
        d.frames(2);
    };
    d.p.session.conn = fixture_play().session.conn;
    d.p.session.record = Some(Vec::new());
    // not on this server: nothing comes of the entry
    d.p.guild_list_action(MSG_GUILD_LIST);
    d.frames(2);
    assert!(!d.p.floats.is_open(Win::Guilds) && d.p.mode == 0);
    d.p.session.guild_list = true;
    d.p.guild_list_action(MSG_GUILD_LIST);
    d.frames(3);
    assert!(d.p.floats.is_open(Win::Guilds) && d.p.mode == 0, "a window, and play goes on");
    assert_eq!(sent(&d), FinderUp::Refresh.ask(), "the list asked for");
    d.p.guild_list_data(&guild_list(0, false));
    d.frames(2);
    assert_eq!(d.p.floats.guilds.guild, Some(4), "the liveliest is read first");
    assert!(!there(&d, Act::Tab(1)), "no officer's tab");
    // sorted by the members, the fewest first, then a row picked and applied to
    for _ in 0..2 {
        let head = at(&d, Act::Head(1));
        d.click(head, false);
        d.frames(2);
    }
    assert_eq!(d.p.floats.guilds.shown[0], 3);
    own(&mut d, Do::Pick(0));
    assert_eq!(d.p.floats.guilds.guild, Some(3));
    own(&mut d, Do::Apply);
    assert_eq!(sent(&d), FinderUp::Apply(3).ask());
    assert!(!there(&d, Act::Guild(Do::Apply)), "once, until it is answered");
    d.p.guild_list_data(&guild_list(0, false));
    d.frames(2);
    assert!(there(&d, Act::Guild(Do::Apply)));
    // found by a word of its notice; that one was applied to
    let line = at(&d, Act::Field);
    d.click(line, false);
    d.typed("another go");
    d.frames(2);
    assert_eq!(d.p.floats.guilds.shown, [2]);
    own(&mut d, Do::TakeBack);
    assert_eq!(sent(&d), FinderUp::Unapply(2).ask());
    d.p.floats.guilds.field.clear();
    // an officer's: their own tab, someone let in, someone turned down
    d.p.guild_list_data(&guild_list(1 | 2, true));
    d.frames(2);
    let tab = at(&d, Act::Tab(1));
    d.click(tab, false);
    d.frames(2);
    assert_eq!(d.p.floats.guilds.one, Some(70));
    own(&mut d, Do::Accept);
    assert_eq!(sent(&d), FinderUp::Accept(70).ask());
    d.p.guild_list_data(&guild_list(1 | 2, true));
    d.frames(2);
    own(&mut d, Do::One(1));
    assert!(!there(&d, Act::Guild(Do::Message)), "not on: no message");
    own(&mut d, Do::TurnDown);
    assert!(d.p.floats.ask.is_some() && sent(&d) == FinderUp::Accept(70).ask(), "asked first");
    let yes = mid(d.p.floats.hits.iter().find(|h| h.win.is_none() && h.act == Act::Answer(0)).unwrap().rect);
    d.click(yes, false);
    d.frames(2);
    assert_eq!(sent(&d), FinderUp::Decline(71).ask());
    d.p.guild_list_data(&guild_list(1 | 2, true));
    d.frames(2);
    // the notice: typed and let go of, typed and kept
    own(&mut d, Do::Edit);
    d.typed(" Hi");
    assert!(d.p.floats.guilds.note.text.ends_with("no drama. Hi"), "{}", d.p.floats.guilds.note.text);
    assert!(d.key(crate::extras::field::Typed::Escape));
    d.frames(2);
    assert!(!d.p.floats.guilds.editing && d.p.floats.is_open(Win::Guilds), "Escape leaves the notice, not the window");
    own(&mut d, Do::Edit);
    assert!(!there(&d, Act::Guild(Do::Save)), "nothing changed, nothing to keep");
    d.typed(" Hi");
    d.frames(2);
    own(&mut d, Do::Save);
    assert_eq!(sent(&d), FinderUp::Message("Small guild, good people. Casual nights, no drama. Hi".into()).ask());
    d.p.guild_list_data(&guild_list(1 | 2, true));
    d.frames(2);
    own(&mut d, Do::Open);
    assert_eq!(sent(&d), FinderUp::Open(false).ask());
    d.p.guild_list_data(&guild_list(1 | 2, true));
    d.frames(2);
    // the keys
    assert!(d.p.floats_key("down") && d.p.floats.guilds.one == Some(72));
    assert!(d.p.floats_key("tab") && d.p.floats.guilds.tab == 0);
    assert!(!d.p.floats_key("enter"), "in a guild: nothing to apply to, and nothing taken back by it");
    assert!(d.p.floats_escape() && !d.p.floats.is_open(Win::Guilds));
    // out of the guild's window
    d.p.floats.raise(Win::Guild);
    d.frames(2);
    let find = mid(d.p.floats.hits.iter().find(|h| h.act == Act::Deed(crate::floats::roster::Deed::Find)).expect("a way to it for someone in no guild").rect);
    d.click(find, false);
    d.frames(3);
    assert!(d.p.floats.is_open(Win::Guilds) && d.p.mode == 0);
    d.p.close_float(Win::Guilds);
    // an officer's way, straight to who applied
    let me = d.p.dump.player.id as i32;
    d.p.guild.in_guild = true;
    d.p.guild.members.insert(me, crate::guild::Member { id: me, name: "Tarin".into(), class: 0, race: 0, level: 35, rank: 2, online: true });
    d.frames(2);
    let applicants = mid(d.p.floats.hits.iter().find(|h| h.act == Act::Deed(crate::floats::roster::Deed::Applicants)).expect("an officer's button").rect);
    d.click(applicants, false);
    d.p.guild_list_data(&guild_list(1 | 2, true));
    d.frames(3);
    assert!(d.p.floats.is_open(Win::Guilds) && d.p.floats.guilds.tab == 1);
    d.p.close_float(Win::Guilds);
    // the page, without the pop-ups
    crate::settings::set_client(crate::settings::client().stone_with(|s| s.popups = false));
    d.p.guild_list_action(MSG_GUILD_LIST);
    d.frames(2);
    assert!(d.p.guild_list_owns() && !d.p.floats.is_open(Win::Guilds));
    crate::settings::testing::reset(false);
}

/// The card over the bars by hand: it comes when the mouse rests on an ability, not at
/// once and not for one under a window, and goes when it is clicked.
#[test]
#[ignore = "manual offline GPU interaction test: requires local disc"]
fn the_bars_card_by_hand() {
    let mut d = Desk::new();
    d.frames(2);
    let gem = [1155.0, 1097.0];
    let hover = |d: &mut Desk, at: [f32; 2]| d.p.spell_hover(Some(at), SIZE);
    hover(&mut d, gem);
    d.frames(1);
    assert!(!d.p.extras.rest.up, "not as the mouse goes by");
    d.wait(300);
    d.frames(1);
    assert!(d.p.extras.rest.up);
    // a window over the bar has the mouse
    d.p.floats.raise(Win::Character);
    d.p.floats.place(Win::Character);
    d.p.floats.places.insert(Win::Character, crate::floats::Place { at: [0.45, 0.95], percent: 100, size: None });
    d.frames(2);
    assert!(d.p.floats.covers(render::ui::frame_from_window(SIZE, gem)));
    d.wait(300);
    d.frames(1);
    assert!(!d.p.extras.rest.up, "nothing of what is under a window");
    d.p.close_float(Win::Character);
    d.wait(300);
    d.frames(1);
    d.wait(300);
    d.frames(1);
    assert!(d.p.extras.rest.up);
    let now = d.p.session.now();
    assert!(d.p.spell_gem_press(gem, SIZE, now));
    d.frames(1);
    assert!(!d.p.extras.rest.up);
    d.p.spell_gem_release(gem, SIZE, now + 50, None);
    d.wait(400);
    d.frames(1);
    assert!(!d.p.extras.rest.up, "just used: out of the way");
    crate::settings::testing::reset(false);
}

/// The welcome in the world by hand: typed in the chat as a player types it, and picked in
/// Quick Search; gone through with the mouse, and the game's again after it.
#[test]
#[ignore = "manual offline GPU interaction test: requires local disc"]
fn the_welcome_in_the_world_by_hand() {
    let mut d = Desk::new();
    d.p.session.self_id = Some(0x100);
    d.p.open_chat_line();
    d.frames(2);
    assert_eq!(d.p.mode, 2, "the chat's line is up");
    d.p.edit.text = "/welcome".encode_utf16().collect();
    d.p.edit_done(0x0B0F_0000);
    d.frames(3);
    assert!(d.p.extras.welcome.is_some() && d.p.mode == 0, "typed: it comes up");
    for left in (0..4).rev() {
        let next = d.p.extras.welcome.as_ref().expect("still up").testing_at("next");
        d.click(next, false);
        d.frames(2);
        assert_eq!(d.p.extras.welcome.is_some(), left > 0);
    }
    d.frames(3);
    assert!(d.p.extras.welcome.is_none(), "done, and it stays away");
    // over the pop-up windows, from Quick Search's own line
    d.p.floats.raise(Win::Bags);
    d.p.chat_line("/welcome");
    d.frames(3);
    assert!(d.p.extras.welcome.is_some());
    assert!(d.key(crate::extras::field::Typed::Escape));
    d.frames(2);
    crate::settings::testing::reset(false);
}

/// Tell Alert as a player has it: a tell with another tab shown rings once and puts the
/// arrow over Tells, with the box up, faded or put away; the tab or the arrow clicked
/// shows the tell and ends it, and none comes for a tell read as it comes in, the
/// player's own, or with the setting off.
#[test]
#[ignore = "manual offline GPU interaction test: requires local disc"]
fn the_tell_alert_by_hand() {
    use crate::chat::TellAlert;
    use crate::hudlayout::{self as hud, Beyond, Piece};
    const TELL: [f32; 4] = [1.0, 127.0 / 255.0, 1.0, 1.0];
    let mut d = Desk::new();
    let tells = crate::chat::channel_tab(crate::chat::Kind::Tells);
    let chat = |d: &Desk| d.p.wnd_chat.as_ref().unwrap().tab();
    let at = |p: [f32; 2]| hud::frame_point(Piece::Chat, p, Beyond::of(SIZE));
    let tab = |d: &Desk, n: &str| d.p.wnd_chat.as_ref().unwrap().testing_tab(n).map(at);
    let arrow = |d: &Desk| d.p.wnd_chat.as_ref().unwrap().testing_arrow("Tells").map(at);
    let rung = |d: &mut Desk| d.p.cues.drain(..).filter(|c| matches!(c, crate::sound::Cue::Named(crate::extras::ping::NAME, _))).count();
    // the fixture has one waiting
    assert!(arrow(&d).is_some());
    assert_eq!(rung(&mut d), 1, "one ping for it");
    d.frames(30);
    assert_eq!(rung(&mut d), 0, "and no more of it");
    let p = tab(&d, "Tells").unwrap();
    d.click(p, false);
    assert_eq!((chat(&d), arrow(&d)), (tells, None), "read");
    // on the tab: neither
    d.wait(1100);
    d.p.server_line("Ann tells you, 'are you there?'".into(), TELL);
    d.frames(3);
    assert_eq!((rung(&mut d), arrow(&d)), (0, None), "on the tell tab");
    // on another: both; the player's own and a say, neither
    let p = tab(&d, "Main").unwrap();
    d.click(p, false);
    d.p.server_line("You told Ann, 'yes'".into(), TELL);
    d.p.server_line("Ann says, 'hello'".into(), [1.0; 4]);
    d.frames(3);
    assert_eq!((rung(&mut d), arrow(&d)), (0, None), "the player's own");
    let box_was = hud::drawn(Piece::Chat);
    for k in 0..3 {
        d.p.server_line(format!("Ann tells you, 'and again {k}'"), TELL);
        d.frames(1);
    }
    let a = arrow(&d).expect("the arrow");
    assert_eq!(rung(&mut d), 1, "three at once ring once");
    let b = hud::drawn(Piece::Chat).unwrap();
    assert_eq!(b[1], box_was.unwrap()[1], "the box is no taller for the arrow");
    assert!(a[1] < b[1] && a[1] > b[1] - 20.0, "over the tabs: {a:?}, {b:?}");
    // the pointer on the chat: its handle stands beside the arrow, not on it
    d.point([b[0] + 60.0, b[3] - 20.0]);
    d.wait(900);
    let (piece, mover, ..) = hud::testing_handles().expect("the chat's handle");
    assert!(piece == Piece::Chat && (mover[0] - a[0]).abs() > 20.0, "{mover:?} beside {a:?}");
    // the arrow itself is a button
    d.click(a, false);
    assert_eq!((chat(&d), arrow(&d)), (tells, None));
    // Chat Always Shown off, the box put away by itself: the tab stays with its arrow, and
    // a click brings the tell up
    crate::settings::set_client(crate::settings::ClientOptions { chat_always: false, ..crate::settings::client() });
    let p = tab(&d, "Combat").unwrap();
    d.click(p, false);
    d.wait(1100);
    rung(&mut d);
    d.p.server_line("Bob tells you, 'group?'".into(), TELL);
    d.frames(2);
    assert_eq!(rung(&mut d), 1);
    d.wait(21_000);
    d.frames(60);
    assert!(hud::drawn(Piece::Chat).is_none(), "nothing said for 20 s: the box is away");
    assert!(arrow(&d).is_some() && tab(&d, "Main").is_none(), "Tells alone stays");
    let p = tab(&d, "Tells").unwrap();
    d.click(p, false);
    d.frames(10);
    assert_eq!(chat(&d), tells);
    assert!(hud::drawn(Piece::Chat).is_some() && arrow(&d).is_none(), "the tell is there to read");
    // faded: the arrow is not
    crate::settings::set_client(crate::settings::ClientOptions { chat_fade_seconds: 1, ..crate::settings::client() });
    d.frames(4);
    let p = tab(&d, "Main").unwrap();
    d.click(p, false);
    assert_eq!(chat(&d), 0);
    d.point([320.0, 60.0]);
    d.p.server_line("Bob tells you, 'hello?'".into(), TELL);
    d.wait(2300);
    let a = arrow(&d).expect("over the faded box");
    d.click(a, false);
    assert_eq!((chat(&d), arrow(&d)), (tells, None));
    // its own window is the tab shown
    assert!(crate::settings::set_chat_detached(tells, true).is_ok());
    d.frames(3);
    rung(&mut d);
    d.p.server_line("Bob tells you, 'still?'".into(), TELL);
    d.frames(3);
    assert_eq!((rung(&mut d), arrow(&d)), (0, None), "read in its own window");
    assert!(crate::settings::set_chat_detached(tells, false).is_ok());
    d.frames(3);
    // the setting
    for (how, rings, shown) in [(TellAlert::Arrow, 0, true), (TellAlert::Off, 0, false), (TellAlert::Ping, 1, true)] {
        crate::settings::set_client(crate::settings::client().stone_with(|s| s.tell_alert = how));
        d.p.wnd_chat.as_mut().unwrap().show_tab(0);
        d.wait(1100);
        rung(&mut d);
        d.p.server_line("Bob tells you, 'ok'".into(), TELL);
        d.frames(3);
        assert_eq!((rung(&mut d), arrow(&d).is_some()), (rings, shown), "{how:?}");
        d.p.wnd_chat.as_mut().unwrap().show_tab(tells);
    }
    // the box at the top of the screen: under its tab, still on the screen
    hud::testing_put(Piece::Chat, [0.0, -900.0]);
    d.p.wnd_chat.as_mut().unwrap().show_tab(0);
    d.p.server_line("Bob tells you, 'up here'".into(), TELL);
    d.frames(6);
    let a = arrow(&d).expect("the arrow at the top");
    assert!(a[1] > -Beyond::of(SIZE).top, "on the screen: {a:?}");
    crate::settings::testing::reset(false);
}

#[test]
#[ignore = "manual offline GPU fixture: requires local disc and output directory"]
fn offline_tell_png() {
    let (mut lib, src, out) = offline_assets();
    crate::settings::testing::reset(false);
    crate::settings::set_ui_mode(true).unwrap();
    let kept = crate::settings::client();
    for (name, theme) in [("", kept.theme), ("-slate", crate::skin::stone::Theme::Slate)] {
        crate::settings::set_client(kept.stone_with(|s| s.theme = theme));
        let mut shot = |n: &str, ms: u32, p: Play| take(&mut lib, &src, &out, &format!("tell-{n}{name}"), ms, p);
        shot("low", 1500, build());
        let mut p = build();
        p.extras.pointer = Some([-40.0, 400.0]);
        shot("handles", 1700, p);
        crate::settings::set_client(crate::settings::ClientOptions { chat_fade_seconds: 1, ..crate::settings::client() });
        shot("faded", 3000, build());
    }
    crate::settings::set_client(kept);
    let p = build();
    crate::hudlayout::testing_put(crate::hudlayout::Piece::Chat, [0.0, -900.0]);
    take(&mut lib, &src, &out, "tell-top", 1500, p);
    let mut p = build();
    crate::hudlayout::testing_reset();
    up(&mut p, &Win::Options);
    p.options_wnd.begin_pop(&p.options);
    p.floats.settings.begun = true;
    p.floats.settings.choose(4);
    p.floats.settings.look = Some(crate::options::TELL_ALERT);
    take(&mut lib, &src, &out, "tell-options", 1500, p);
}

/// LFG as a player has it: its tab after Tells, a line in it and in Main, what is typed
/// there said in it, `/l` from any tab, the tab out in its own window and back, and the
/// channel closed by its button, by `/l off` and by its row, and opened again.
#[test]
#[ignore = "manual offline GPU interaction test: requires local disc"]
fn the_lfg_tab_by_hand() {
    use crate::chat::{Kind, LFG_COLOR, LFG_MODE};
    use crate::hudlayout::{self as hud, Beyond, Piece};
    let mut d = Desk::new();
    d.p.keyboard = true;
    d.p.session.self_id = Some(0x100);
    d.p.session.conn = fixture_play().session.conn;
    d.p.session.record = Some(vec![]);
    let lfg = crate::chat::channel_tab(Kind::Lfg);
    let chat = |d: &Desk| d.p.wnd_chat.as_ref().unwrap().tab();
    let names = |d: &Desk| d.p.wnd_chat.as_ref().unwrap().tab_names().into_iter().map(|t| t.1).collect::<Vec<_>>();
    let at = |piece: Piece, p: [f32; 2]| hud::frame_point(piece, p, Beyond::of(SIZE));
    let tab = |d: &Desk, n: &str| d.p.wnd_chat.as_ref().unwrap().testing_tab(n).map(|p| at(Piece::Chat, p));
    let rows = |d: &Desk, t: usize| d.p.wnd_chat.as_ref().unwrap().testing_rows(t);
    let sent = |d: &mut Desk| std::mem::take(d.p.session.record.get_or_insert_with(Vec::new)).into_iter().map(|m| m.1).collect::<Vec<Vec<u8>>>();
    let has = |m: &[Vec<u8>], s: &str| {
        let w: Vec<u8> = s.encode_utf16().flat_map(u16::to_le_bytes).collect();
        m.iter().any(|m| m.windows(w.len()).any(|x| x == w))
    };
    let mode = |m: &[Vec<u8>], n: u8| m.iter().any(|m| m.len() >= 3 && m[..2] == 0x000Eu16.to_le_bytes() && m[2] == n);
    let say = |d: &mut Desk, text: &str| {
        d.p.keyboard_chat_key("");
        d.frames(2);
        assert_eq!(d.p.mode, 2, "the chat's line is up");
        d.p.edit.text = text.encode_utf16().collect();
        d.p.edit_done(0x0B0F_0000);
        d.frames(3);
    };
    assert_eq!(names(&d), ["Main", "Say", "Party", "Guild", "Tells", "LFG", "Shout", "Combat", "System"]);
    // every tab is on the box, none on another
    let mut last = f32::MIN;
    for n in names(&d) {
        let p = tab(&d, &n).unwrap_or_else(|| panic!("{n}'s tab"));
        assert!(p[0] > last + 8.0, "{n} at {p:?}");
        last = p[0];
    }
    d.p.server_line("Ann tells LFG: tank for Guk?".into(), LFG_COLOR);
    d.frames(3);
    assert!(rows(&d, 0).iter().any(|r| r.contains("Ann tells LFG")), "Main has it");
    let p = tab(&d, "LFG").unwrap();
    d.click(p, false);
    assert_eq!(chat(&d), lfg);
    let r = rows(&d, lfg);
    assert!(r[0].starts_with("Type here to look for a group") && r.last().unwrap().contains("tank for Guk?"), "{r:?}");
    assert!(!rows(&d, 0).iter().any(|r| r.contains("Type here")), "the hint is its tab's alone");
    // typed there: said in LFG
    sent(&mut d);
    say(&mut d, "cleric 35");
    let m = sent(&mut d);
    assert!(d.p.channel == LFG_MODE && mode(&m, LFG_MODE) && has(&m, "cleric 35"), "{m:?}");
    // from Main, /l says one line in it and leaves the channel as it was
    let p = tab(&d, "Say").unwrap();
    d.click(p, false);
    say(&mut d, "hello");
    assert_eq!(d.p.channel, 0);
    let p = tab(&d, "Main").unwrap();
    d.click(p, false);
    sent(&mut d);
    say(&mut d, "/l need a healer");
    let m = sent(&mut d);
    assert!(has(&m, "/l need a healer") && d.p.channel == 0, "{m:?}");
    // its own window, and back
    let p = tab(&d, "LFG").unwrap();
    d.click(p, false);
    let c = d.p.wnd_chat.as_ref().unwrap().testing_control().unwrap();
    d.click(at(Piece::Chat, c), false);
    d.frames(4);
    assert!(d.p.wnd_chat.as_ref().unwrap().pane(lfg).is_some() && hud::drawn(Piece::LfgChat).is_some());
    assert!(!names(&d).is_empty() && tab(&d, "LFG").is_none());
    let x = d.p.wnd_chat.as_ref().unwrap().pane(lfg).unwrap().testing_close().expect("its window closes the channel too");
    d.click(at(Piece::LfgChat, x), false);
    d.frames(3);
    assert!(!crate::settings::lfg_open() && hud::drawn(Piece::LfgChat).is_none() && !names(&d).contains(&"LFG".to_string()));
    let n = d.p.chat_pending.len();
    d.p.server_line("Ann tells LFG: anyone?".into(), LFG_COLOR);
    assert_eq!(d.p.chat_pending.len(), n, "closed: not shown");
    // opened as it says, back where it was: in its own window; put back among the tabs
    say(&mut d, "/l on");
    assert!(crate::settings::lfg_open() && hud::drawn(Piece::LfgChat).is_some());
    let c = d.p.wnd_chat.as_ref().unwrap().pane(lfg).unwrap().testing_control().unwrap();
    d.click(at(Piece::LfgChat, c), false);
    d.frames(3);
    let p = tab(&d, "LFG").unwrap();
    d.click(p, false);
    let r = rows(&d, lfg);
    assert_eq!(r.iter().filter(|r| r.starts_with("Type here")).count(), 1, "one hint: {r:?}");
    // the button among the tabs: Main is shown, and typing is said aloud again
    say(&mut d, "back");
    assert_eq!(d.p.channel, LFG_MODE);
    let x = d.p.wnd_chat.as_ref().unwrap().testing_close().unwrap();
    d.click(at(Piece::Chat, x), false);
    d.frames(3);
    assert_eq!((chat(&d), d.p.channel, crate::settings::lfg_open()), (0, 0, false));
    assert!(rows(&d, 0).last().unwrap().contains("/l on"), "it says how to open it: {:?}", rows(&d, 0).last());
    say(&mut d, "/l on");
    say(&mut d, "/l off");
    assert!(!crate::settings::lfg_open() && names(&d).len() == 8);
    say(&mut d, "/l on");
    assert!(names(&d).contains(&"LFG".to_string()));
    // no other tab has the button
    for n in ["Main", "Tells", "Shout"] {
        let p = tab(&d, n).unwrap();
        d.click(p, false);
        assert!(d.p.wnd_chat.as_ref().unwrap().testing_close().is_none(), "{n}");
    }
    // Community > Chat Modes > LFG, and Quick Search
    d.p.start_actions(vec![(crate::chat::MSG_LFG, 0)]);
    assert_eq!(d.p.channel, LFG_MODE);
    // the old tabs: LFG is the fourth of them
    crate::settings::set_client(crate::settings::client().stone_with(|s| s.chat_channels = false));
    d.frames(3);
    assert!(names(&d).contains(&"LFG".to_string()) && !names(&d).contains(&"Party".to_string()), "{:?}", names(&d));
    let p = tab(&d, "LFG").unwrap();
    d.click(p, false);
    assert_eq!(rows(&d, 4)[0], "use /L or /l to type here");
    crate::settings::testing::reset(false);
}

#[test]
#[ignore = "manual offline GPU fixture: requires local disc and output directory"]
fn offline_lfg_stone_png() {
    let (mut lib, src, out) = offline_assets();
    crate::settings::testing::reset(false);
    crate::settings::set_ui_mode(true).unwrap();
    let kept = crate::settings::client();
    let lfg = crate::chat::channel_tab(crate::chat::Kind::Lfg);
    let going = |shown: usize| {
        let mut p = build();
        let o = crate::settings::client();
        let mut c = crate::chat::WndChat::new();
        c.set_channels(o.chat_channels, true);
        c.set_tabs(o.chat_tabs, o.chat_tab_names);
        c.show_tab(shown);
        p.wnd_chat = Some(c);
        for s in ["Edrulian tells LFG: tank and healer for Guk, 30+", "Halvor tells LFG: 35 cleric looking for a group", "Mirelda tells LFG: anyone up for Permafrost tonight? we have four and need a tank"] {
            p.add_chat(s.into(), crate::chat::LFG_COLOR);
        }
        p
    };
    // where its buttons are
    let near = {
        let mut d = Desk::new();
        d.p.wnd_chat.as_mut().unwrap().show_tab(lfg);
        d.frames(3);
        let c = d.p.wnd_chat.as_ref().unwrap();
        [("close", c.testing_close().unwrap()), ("out", c.testing_control().unwrap())]
    };
    for (name, theme) in [("", kept.theme), ("-slate", crate::skin::stone::Theme::Slate)] {
        crate::settings::set_client(kept.stone_with(|s| s.theme = theme));
        let mut shot = |n: &str, p: Play| take(&mut lib, &src, &out, &format!("lfg-{n}{name}"), 1500, p);
        shot("main", going(0));
        shot("tab", going(lfg));
        // the pointer on its buttons
        for (n, at) in near {
            let mut p = going(lfg);
            p.wnd_chat.as_mut().unwrap().testing_point(at);
            shot(n, p);
        }
        crate::settings::set_client(crate::settings::ClientOptions { chat_width: 45, ..crate::settings::client() });
        shot("narrow", going(lfg));
        shot("narrow-main", going(0));
        crate::settings::set_client(crate::settings::ClientOptions { chat_width: 40, chat_text_size: 26, ..crate::settings::client() });
        shot("least", going(lfg));
        crate::settings::set_client(kept.stone_with(|s| s.theme = theme));
        crate::settings::set_client(crate::settings::ClientOptions { chat_width: 100, ..crate::settings::client() });
        shot("wide", going(lfg));
        crate::settings::set_client(kept.stone_with(|s| s.theme = theme));
        crate::settings::set_chat_detached(lfg, true).unwrap();
        shot("window", going(0));
        crate::settings::set_chat_detached(lfg, false).unwrap();
    }
    crate::settings::set_client(kept);
    let mut p = build();
    up(&mut p, &Win::Options);
    p.floats.settings.choose(4);
    p.floats.settings.look = Some(510);
    take(&mut lib, &src, &out, "lfg-options", 1500, p);
}

// ---- the Group Finder, One-Handed Mode and the keys of the official update ---------

/// A finder as a server fills it: `n` of the groups, those looking, the player's standing.
fn fill_finder(p: &mut Play, s: &crate::groupfinder::Standing, groups: bool) {
    use crate::groupfinder::tests::{group, list, looker, players, standing};
    p.session.group_finder = true;
    p.group_finder_data(&standing(s));
    if !groups {
        p.group_finder_data(&list(3, &[]));
        p.group_finder_data(&players(3, &[]));
        return;
    }
    let mut g = vec![
        group(5, "Vaelstor", (30, 40), "Crushbone, need a healer"),
        group(6, "Aelwyn", (1, 60), "Anyone for Permafrost? We go until late, all welcome, bring cold gear"),
        group(7, "Edrulian", (32, 36), ""),
        group(8, "Isolde", (35, 35), "Freeport sewers"),
        group(9, "Halvor", (10, 18), "Blackburrow gnolls"),
        group(10, "Mirelda", (28, 38), "Need tank"),
    ];
    (g[0].at_once, g[2].asked, g[4].fits, g[5].fits) = (true, true, false, false);
    p.group_finder_data(&list(3, &g));
    let mut l = vec![looker(70, "Fenwyck", 9, 34), looker(71, "Kestrila", 7, 35), looker(72, "Thornwick", 13, 31), looker(73, "Sorinthe", 0, 40), looker(74, "Corvane", 5, 22)];
    (l[0].auto, l[2].invited, l[3].refused) = (true, true, true);
    p.group_finder_data(&players(3, &l));
}

fn mate(name: &str, class: u8, level: u8) -> crate::groupfinder::Mate {
    crate::groupfinder::Mate { name: name.into(), class, level, seat: 0 }
}

fn asker(id: u32, name: &str, class: u8, level: u8) -> crate::groupfinder::Asker {
    crate::groupfinder::Asker { id, name: name.into(), class, level }
}

/// The Group Finder by hand: its icon at the minimap brings it up over play and takes it
/// away, the server told each time; looking for a group and letting it be; a group joined, an
/// ask taken back; the groups that want others; someone invited; the player's own set up,
/// a seat picked from its list, its levels and its note, listed, and changed while it is;
/// those who ask let in and turned down; its keys; the page without the pop-ups.
#[test]
#[ignore = "manual offline GPU interaction test: requires local disc"]
fn the_group_finder_by_hand() {
    use crate::extras::field::Typed;
    use crate::floats::{Act, grouper::Do};
    use crate::groupfinder::{ANY, FinderUp, Listing, ROLES, Standing, ask_open};
    let mut d = Desk::new();
    let at = |d: &Desk, a: Act| -> [f32; 2] { mid(d.p.floats.hits.iter().rev().find(|h| h.win == Some(Win::Finder) && h.act == a).unwrap_or_else(|| panic!("{a:?} is not there")).rect) };
    let there = |d: &Desk, a: Act| d.p.floats.hits.iter().any(|h| h.win == Some(Win::Finder) && h.act == a);
    let sent = |d: &Desk| d.p.session.record.as_deref().and_then(|r| r.last()).map(|(_, m)| m.clone());
    let own = |d: &mut Desk, d2: Do| {
        let p = at(d, Act::Finder(d2));
        d.click(p, false);
        d.frames(2);
    };
    let tab = |d: &mut Desk, n: usize| {
        let p = at(d, Act::Tab(n));
        d.click(p, false);
        d.frames(2);
    };
    d.p.session.conn = fixture_play().session.conn;
    d.p.session.record = Some(Vec::new());
    // a server without one: no icon, nothing of the entry
    let icon = |d: &Desk| d.p.hud.as_ref().and_then(|h| h.2.finder_at());
    assert!(icon(&d).is_none());
    d.p.group_finder_action(crate::groupfinder::MSG_GROUP_FINDER);
    d.frames(2);
    assert!(!d.p.floats.is_open(Win::Finder) && d.p.mode == 0);
    let alone = Standing { may: true, ..Default::default() };
    fill_finder(&mut d.p, &alone, true);
    d.frames(2);
    // the icon: said what it is under the mouse, pressed, pressed again
    let place = mid(icon(&d).expect("the icon at the minimap"));
    d.point(place);
    d.frames(1);
    assert!(d.p.floats.finder_tip.is_some());
    d.click(place, false);
    d.frames(2);
    assert!(d.p.floats.is_open(Win::Finder) && d.p.mode == 0 && !d.p.map.open, "a window, and play goes on");
    assert_eq!(sent(&d), Some(ask_open(true)));
    d.click(place, false);
    d.frames(2);
    assert!(!d.p.floats.is_open(Win::Finder));
    assert_eq!(sent(&d), Some(ask_open(false)));
    // the menu's entry; what the server says is not asked for twice
    d.p.group_finder_action(crate::groupfinder::MSG_GROUP_FINDER);
    d.frames(3);
    assert!(d.p.floats.is_open(Win::Finder) && d.p.mode == 0);
    assert_eq!(sent(&d), Some(ask_open(true)));
    fill_finder(&mut d.p, &alone, true);
    d.frames(2);
    // `/lfg`: up where one looks for a group, from any tab, and not away again
    d.p.floats.grouper.go(crate::floats::grouper::MINE);
    d.p.chat_line("/lfg");
    d.frames(2);
    assert!(d.p.floats.is_open(Win::Finder) && d.p.mode == 0 && d.p.floats.grouper.tab == crate::floats::grouper::FIND);
    d.p.close_float(Win::Finder);
    d.frames(2);
    d.p.chat_line("/lfg");
    d.frames(2);
    assert!(d.p.floats.is_open(Win::Finder) && d.p.mode == 0);
    assert_eq!(sent(&d), Some(ask_open(true)), "the server hears of the window alone");
    // looking for a group, auto join on until it is turned off
    own(&mut d, Do::Look);
    assert_eq!(sent(&d), FinderUp::Look(true).ask());
    fill_finder(&mut d.p, &Standing { looking: Some(true), ..alone.clone() }, true);
    d.frames(2);
    own(&mut d, Do::Auto);
    assert_eq!(sent(&d), FinderUp::Look(false).ask());
    fill_finder(&mut d.p, &Standing { looking: Some(false), ..alone.clone() }, true);
    d.frames(2);
    own(&mut d, Do::Look);
    assert_eq!(sent(&d), FinderUp::LookOff.ask());
    fill_finder(&mut d.p, &alone, true);
    d.frames(2);
    // those that would take the player; one joined, one asked and taken back
    assert!(there(&d, Act::Finder(Do::Join(5))) && there(&d, Act::Finder(Do::TakeBack(7))) && !there(&d, Act::Finder(Do::Pick(9))));
    own(&mut d, Do::Join(6));
    assert_eq!(sent(&d), FinderUp::Join(6).ask());
    own(&mut d, Do::TakeBack(7));
    assert_eq!(sent(&d), FinderUp::TakeBack(7).ask());
    // the others too, which cannot be joined
    own(&mut d, Do::Only);
    assert!(there(&d, Act::Finder(Do::Pick(9))) && !there(&d, Act::Finder(Do::Join(9))));
    let line = at(&d, Act::Field);
    d.click(line, false);
    d.typed("gnolls");
    d.frames(2);
    assert!(there(&d, Act::Finder(Do::Pick(9))) && !there(&d, Act::Finder(Do::Pick(5))));
    assert!(d.key(Typed::Escape));
    // the keys: down to one (the lowest levels' first), Enter joins it, and nothing that would undo
    d.p.floats.keyed = Some(Win::Finder);
    assert!(d.p.floats_key("down") && d.p.floats_key("enter"));
    assert_eq!(sent(&d), FinderUp::Join(6).ask());
    // the players: someone invited, one who was is not again
    tab(&mut d, 1);
    assert!(!there(&d, Act::Finder(Do::Invite(72))) && !there(&d, Act::Finder(Do::Invite(73))));
    own(&mut d, Do::Invite(70));
    assert_eq!(sent(&d), FinderUp::Invite(70).ask());
    let row = at(&d, Act::Finder(Do::Pick(71)));
    d.click(row, true);
    assert_eq!(d.p.extras.menu.as_ref().map(|m| m.name.as_str()), Some("Kestrila"), "a right click has the player's menu");
    assert!(d.key(Typed::Escape));
    // the player's own: the middle seat a healer's, the last one a wizard's or a druid's
    tab(&mut d, 2);
    own(&mut d, Do::Seat(1));
    assert!(d.p.floats.grouper.picking());
    own(&mut d, Do::Role(2));
    assert!(!d.p.floats.grouper.picking());
    own(&mut d, Do::Seat(2));
    own(&mut d, Do::Class(13));
    own(&mut d, Do::Class(7));
    // a press off the list puts it away and does nothing else
    let list = at(&d, Act::Finder(Do::List));
    let before = sent(&d);
    d.click(list, false);
    assert!(!d.p.floats.grouper.picking() && sent(&d) == before);
    own(&mut d, Do::Note);
    d.typed("Crushbone, all night");
    assert!(d.key(Typed::Enter));
    own(&mut d, Do::Levels);
    own(&mut d, Do::Level(0));
    d.typed("30");
    assert!(d.key(Typed::Enter));
    own(&mut d, Do::Step(1, -1));
    own(&mut d, Do::List);
    let mut want = Listing { at_once: true, min: 30, max: 59, seats: [ANY, ROLES[2].0, 1 << 13 | 1 << 7], note: "Crushbone, all night".into() };
    assert_eq!(sent(&d), FinderUp::List(want.clone()).ask());
    // listed: a change goes out by itself, once
    let listed = |l: &Listing, asking: Vec<_>| Standing { listed: Some(l.clone()), may: true, mates: vec![mate("Vaelstor", 0, 34)], asking, ..Default::default() };
    fill_finder(&mut d.p, &listed(&want, Vec::new()), true);
    d.wait(700);
    assert_eq!(sent(&d), FinderUp::List(want.clone()).ask(), "the same is not sent again");
    own(&mut d, Do::AtOnce);
    d.wait(700);
    want.at_once = false;
    assert_eq!(sent(&d), FinderUp::List(want.clone()).ask());
    // those who ask: said over play while the window is away
    fill_finder(&mut d.p, &listed(&want, vec![asker(70, "Fenwyck", 9, 34)]), true);
    d.frames(1);
    d.wait(450);
    own(&mut d, Do::LetIn(70));
    assert_eq!(sent(&d), FinderUp::LetIn(70).ask());
    assert!(d.p.floats_escape() && !d.p.floats.is_open(Win::Finder));
    d.p.extras.toasts.clear();
    fill_finder(&mut d.p, &listed(&want, vec![asker(70, "Fenwyck", 9, 34), asker(71, "Kestrila", 7, 35)]), true);
    d.frames(2);
    assert_eq!(d.p.extras.toasts.shown().iter().map(|t| t.0.as_str()).collect::<Vec<_>>(), ["Kestrila"]);
    d.click(place, false);
    d.wait(450);
    assert_eq!(d.p.floats.grouper.tab, crate::floats::grouper::MINE, "up on those who ask");
    own(&mut d, Do::TurnDown(71));
    assert_eq!(sent(&d), FinderUp::TurnDown(71).ask());
    own(&mut d, Do::Unlist);
    assert_eq!(sent(&d), FinderUp::Unlist.ask());
    // its size, as any window's; an invitation comes over play as ever
    assert!(d.p.floats_key("tab") && d.p.floats.grouper.tab == 0);
    d.frames(2);
    // the way to the game's own search, where it is one's to open
    let was = crate::live::features();
    crate::live::set_features(crate::live::Features(Some(0x1B)));
    d.p.group.leader = true;
    own(&mut d, Do::Search);
    d.frames(3);
    crate::live::set_features(was);
    assert!(d.p.floats.is_open(Win::Group) && d.p.floats.is_open(Win::Finder));
    let back = mid(d.p.floats.hits.iter().find(|h| h.act == Act::Deed(crate::floats::roster::Deed::Finder)).expect("and from it").rect);
    d.p.close_float(Win::Finder);
    d.frames(2);
    d.click(back, false);
    d.frames(2);
    assert!(d.p.floats.is_open(Win::Finder));
    d.p.floats.close_all();
    d.frames(2);
    // the page, without the pop-ups
    crate::settings::set_client(crate::settings::client().stone_with(|s| s.popups = false));
    d.frames(2);
    d.p.group_finder_action(crate::groupfinder::MSG_GROUP_FINDER);
    d.frames(2);
    assert!(d.p.group_finder_owns() && !d.p.floats.is_open(Win::Finder));
    crate::settings::testing::reset(false);
}

/// The Group Finder for the eye.
#[test]
#[ignore = "manual offline GPU fixture: requires local disc and output directory"]
fn offline_finder_png() {
    use crate::floats::grouper::{Do, MINE, PLAYERS};
    use crate::groupfinder::{Listing, ROLES, Standing};
    let (mut lib, src, out) = offline_assets();
    crate::settings::testing::reset(false);
    crate::settings::set_ui_mode(true).unwrap();
    let kept = crate::settings::client();
    let slate = crate::skin::stone::Theme::Slate;
    let alone = Standing { may: true, ..Default::default() };
    let own = Listing { at_once: false, min: 30, max: 40, seats: [ROLES[0].0, ROLES[2].0, 1 << 13 | 1 << 7], note: "Crushbone, need a healer".into() };
    let base = |s: &Standing, groups: bool, tab: usize| {
        let mut p = build();
        fill_finder(&mut p, s, groups);
        p.finder_popup();
        fill_finder(&mut p, s, groups);
        p.floats.grouper.go(tab);
        p.floats.place(Win::Finder);
        p
    };
    let sized = |p: &mut Play, size: [f32; 2]| {
        p.floats.places.insert(Win::Finder, crate::floats::Place { at: [0.46, 0.30], percent: 100, size: Some(size) });
    };
    for (name, theme) in [("", kept.theme), ("-slate", slate)] {
        crate::settings::set_client(kept.stone_with(|s| s.theme = theme));
        let mut shot = |n: &str, p: Play| take(&mut lib, &src, &out, &format!("finder-{n}{name}"), 1500, p);
        shot("find", base(&alone, true, 0));
        let mut p = base(&Standing { looking: Some(true), ..alone.clone() }, true, 0);
        p.floats.grouper.only();
        p.floats.grouper.choose(6);
        p.extras.float_at = Some([300.0, 230.0]);
        shot("all", p);
        shot("empty", base(&alone, false, 0));
        shot("players", base(&alone, true, PLAYERS));
        shot("mine", base(&alone, true, MINE));
        let asking = vec![asker(70, "Fenwyck", 9, 34), asker(71, "Kestrila", 7, 35)];
        let listed = Standing { listed: Some(own.clone()), may: true, mates: vec![mate("Vaelstor", 0, 34)], asking, ..Default::default() };
        shot("listed", base(&listed, true, MINE));
        let mut p = base(&Standing { asking: Vec::new(), ..listed.clone() }, true, MINE);
        p.grouper_act(Do::Seat(2));
        shot("pick", p);
        shot("follower", base(&Standing { mates: vec![mate("Vaelstor", 0, 34), mate("Isolde", 9, 33)], ..Default::default() }, true, MINE));
        let mut p = base(&listed, true, MINE);
        sized(&mut p, Win::Finder.least());
        shot("small", p);
        let mut p = base(&listed, true, 0);
        sized(&mut p, [640.0, 330.0]);
        shot("wide", p);
        // the icon alone: as it is, and with someone asking
        let mut p = build();
        fill_finder(&mut p, &alone, true);
        shot("icon", p);
        let mut p = build();
        fill_finder(&mut p, &listed, true);
        shot("icon-asking", p);
        shot("none", { let mut p = build(); p.floats.raise(Win::Finder); p });
    }
    crate::settings::testing::reset(false);
}

/// What the official update of 2026-12-29 brought, in the PC interface, for the eye: the
/// texture packs' warning, Advanced Weather, the Group Finder's button turned off, and a
/// leader's Loot Rules in the menu, there once though the game's has them in two places.
#[test]
#[ignore = "manual offline GPU fixture: requires local disc and output directory"]
fn offline_official_1229_png() {
    let (mut lib, src, out) = offline_assets();
    crate::settings::testing::reset(false);
    crate::settings::set_ui_mode(true).unwrap();
    let kept = crate::settings::client();
    for (name, theme) in [("", kept.theme), ("-slate", crate::skin::stone::Theme::Slate)] {
        crate::settings::set_client(kept.stone_with(|s| s.theme = theme));
        let mut shot = |n: &str, p: Play| take(&mut lib, &src, &out, &format!("1229-{n}{name}"), 1500, p);
        for (n, item) in [("textures", 50), ("weather", 540), ("button", 344)] {
            let mut p = build();
            up(&mut p, &Win::Options);
            let page = if item == 344 { "Map & Quests" } else { "Graphics" };
            p.floats.settings.choose(crate::options::groups().iter().position(|g| g.0 == page).unwrap());
            p.floats.settings.look = Some(item);
            shot(n, p);
        }
        let mut p = build();
        p.session.raid_offer = true;
        (p.group.in_group, p.group.leader) = (true, true);
        p.raid_menu();
        p.open_start_menu(true);
        p.floats.settings.field.text = "loot rules".into();
        shot("loot-rules", p);
    }
    crate::settings::testing::reset(false);
    // by hand: once in the menu, and what it sends
    let mut d = Desk::new();
    d.p.session.raid_offer = true;
    (d.p.group.in_group, d.p.group.leader) = (true, true);
    d.p.raid_menu();
    d.p.open_start_menu(true);
    d.frames(3);
    let rules: Vec<_> = d.p.floats.settings.rows.iter().flat_map(|r| match r {
        crate::floats::escape::Row::Category(_, s) => s.iter().filter(|s| s.title.ends_with("Loot Rules")).cloned().collect(),
        _ => Vec::new(),
    }).collect();
    assert_eq!(rules.len(), 1, "{rules:?}");
    assert!(!rules[0].title.contains("Raid") && rules[0].entries.len() == 2, "{rules:?}");
    crate::settings::testing::reset(false);
}

/// One-Handed Mode in the PC interface for the eye, and Slot Highlight.
#[test]
#[ignore = "manual offline GPU fixture: requires local disc and output directory"]
fn offline_hand_png() {
    use crate::onehand::{Layout, Press, Settings};
    let (mut lib, src, out) = offline_assets();
    crate::settings::testing::reset(false);
    crate::settings::set_ui_mode(true).unwrap();
    let kept = crate::settings::client();
    let slate = crate::skin::stone::Theme::Slate;
    for (name, theme) in [("", kept.theme), ("-slate", slate)] {
        let with = |s: Settings| crate::settings::set_client(crate::settings::ClientOptions { onehand: s, ..kept.stone_with(|c| c.theme = theme) });
        let mut shot = |n: &str, p: Play| take(&mut lib, &src, &out, &format!("hand-{n}{name}"), 1500, p);
        with(Settings { layout: Layout::Mouse, ..Default::default() });
        let mut p = build();
        for _ in 0..3 { p.one_hand_frame(glam::Vec3::ZERO); }
        p.auto_attack = true;
        shot("strip", p);
        let mut p = build();
        for _ in 0..3 { p.one_hand_frame(glam::Vec3::ZERO); }
        p.action_menu();
        shot("menu", p);
        let mut p = build();
        for _ in 0..3 { p.one_hand_frame(glam::Vec3::ZERO); }
        p.action_menu();
        for _ in 0..3 { p.one_hand_press(Press::Page(1)); }
        shot("spells", p);
        with(Settings { layout: Layout::LeftKeys, size: 200, ..Default::default() });
        shot("large", build());
        crate::settings::set_client(crate::settings::ClientOptions { slot_highlight: crate::numcolor::from_key("cyan").unwrap(), ..kept.stone_with(|c| c.theme = theme) });
        shot("highlight", build());
        // the settings that came with it all
        for (n, page, top) in [("set-access", "Accessibility", 0), ("set-access-more", "Accessibility", 14), ("set-system", "System", 0), ("set-system-more", "System", 14)] {
            let mut p = build();
            up(&mut p, &Win::Options);
            p.floats.settings.choose(crate::options::groups().iter().position(|g| g.0 == page).unwrap());
            p.floats.settings.top = top;
            shot(n, p);
        }
    }
    crate::settings::testing::reset(false);
}

/// One-Handed Mode's buttons by hand in the PC interface: the strip is at the left with
/// the mouse's own hand, its buttons do what they say, the Action Menu's too; it is a
/// piece of the HUD, moved as any other; and the start menu windows' own keys open the
/// pop-ups here.
#[test]
#[ignore = "manual offline GPU interaction test: requires local disc"]
fn one_hand_and_the_menu_keys_by_hand() {
    use crate::hudlayout::{self as hud, Piece};
    use crate::onehand::{ACTIONS, Layout, Press, Settings};
    let mut d = Desk::new();
    crate::settings::set_client(crate::settings::ClientOptions { onehand: Settings { layout: Layout::Mouse, ..Default::default() }, ..crate::settings::client() });
    d.frames(3);
    let strip = hud::drawn(Piece::OneHand).expect("the strip");
    assert!(strip[2] < 240.0, "at the left: {strip:?}");
    for other in [Piece::Chat, Piece::Player, Piece::Group, Piece::Pet, Piece::SpellBars] {
        if let Some(o) = hud::drawn(other) {
            assert!(o[0] >= strip[2] || strip[0] >= o[2] || o[1] >= strip[3] || strip[1] >= o[3], "clear of {other:?}: {o:?} {strip:?}");
        }
    }
    let of = |d: &Desk, p: Press| mid(d.p.hud.as_ref().unwrap().2.testing_place(crate::hud::Pick::OneHand(p)).unwrap_or_else(|| panic!("{p:?} is not there")));
    let next = of(&d, Press::Key("tab"));
    d.click(next, false);
    assert_eq!(d.p.one_hand_key(), Some("tab"));
    // (its key goes to the window's own dispatch, which there is none of here)
    d.p.action_menu();
    d.frames(2);
    assert!(d.p.action_menu_up());
    let close = of(&d, Press::Close);
    d.click(close, false);
    assert!(!d.p.action_menu_up());
    let actions = of(&d, Press::Key(ACTIONS));
    d.click(actions, false);
    assert_eq!(d.p.one_hand_key(), Some(ACTIONS));
    crate::settings::set_client(crate::settings::ClientOptions { onehand: Settings::default(), ..crate::settings::client() });
    d.frames(2);
    assert!(hud::drawn(Piece::OneHand).is_none(), "off: nothing of it");
    // the menu windows' keys
    for (msg, w) in [(0x0200_0000, Win::Bags), (0x0801_0000, Win::Abilities), (0x0B0A_0000, Win::Quests), (0xAA00_0001, Win::Factions), (0x0302_0000, Win::Character)] {
        d.p.menu_key(msg);
        d.frames(3);
        assert!(d.p.floats.is_open(w) && d.p.mode == 0, "{msg:#x}: {w:?}");
        d.p.menu_key(msg);
        d.frames(3);
        assert!(!d.p.floats.is_open(w), "{msg:#x} again");
    }
    // the Start menu's button: the Escape menu, and away
    d.p.open_start_menu(true);
    d.frames(3);
    assert!(d.p.floats.is_open(Win::Options) && d.p.floats.settings.in_menu && d.p.mode == 0);
    d.p.floats.close_all();
    crate::settings::testing::reset(false);
}

/// The settings the official update brought, in the pop-up: One-Handed's page, the
/// language, VR and its warning, which is asked before it is on.
#[test]
#[ignore = "manual offline GPU interaction test: requires local disc"]
fn the_new_settings_by_hand() {
    use crate::floats::{Act, settings::Do};
    let mut d = Desk::new();
    d.p.open_options();
    d.frames(3);
    assert!(d.p.floats.is_open(Win::Options));
    let look = |d: &mut Desk, words: &str| {
        d.p.floats.settings.field.text = words.into();
        d.frames(2);
    };
    let at = |d: &Desk, a: Act| d.p.floats.hits.iter().rev().find(|h| h.act == a).map(|h| mid(h.rect));
    for (words, item) in [("one-handed mode", crate::onehand::LAYOUT), ("stick dead zone", 295), ("slot highlight", 296), ("language", 520)] {
        look(&mut d, words);
        assert!(at(&d, Act::Set(Do::Step(item, 1))).is_some(), "{words} is there");
    }
    look(&mut d, "one-handed mode");
    let p = at(&d, Act::Set(Do::Step(crate::onehand::LAYOUT, 1))).unwrap();
    d.click(p, false);
    assert_eq!(crate::settings::client().onehand.layout, crate::onehand::Layout::Mouse);
    // (the Stone UI goes out without VR: its rows are nowhere)
    if cfg!(not(feature = "vr")) {
        for words in ["vr headset", "view lock", "voice commands"] {
            look(&mut d, words);
            assert!([530, 550, 551].iter().all(|&i| at(&d, Act::Set(Do::Step(i, 1))).is_none()), "{words} is not");
        }
    } else if cfg!(windows) {
        look(&mut d, "vr headset");
        let p = at(&d, Act::Set(Do::Step(530, 1))).expect("VR Headset");
        d.click(p, false);
        assert!(d.p.floats.ask.is_some() && !crate::settings::client().vr_headset, "asked first");
        let no = at(&d, Act::Answer(1)).unwrap();
        d.click(no, false);
        assert!(!crate::settings::client().vr_headset);
        let p = at(&d, Act::Set(Do::Step(530, 1))).unwrap();
        d.click(p, false);
        let yes = at(&d, Act::Answer(0)).unwrap();
        d.click(yes, false);
        assert!(crate::settings::client().vr_headset);
        let p = at(&d, Act::Set(Do::Step(530, 1))).unwrap();
        d.click(p, false);
        assert!(!crate::settings::client().vr_headset && d.p.floats.ask.is_none(), "off without a word");
    }
    crate::settings::testing::reset(false);
}

/// A loot roll `id` of `it`, `seconds` long.
fn offer(p: &mut Play, id: u32, seconds: u16, may_need: bool, it: net::dump::NetItem) {
    p.raid_roll(net::raid::Roll { id, seconds, may_need, item: Some(Box::new(it)) });
}

/// Things worth a roll: something to wear, what the player has no use for, a stack.
fn spoils(icons: &[i64]) -> Vec<net::dump::NetItem> {
    let icon = |k: usize| icons.get(k * 7 % icons.len().max(1)).copied().unwrap_or(FIXTURE_SPELLS[k % 8].2);
    let mut all: Vec<_> = [("Helm of the Tidal Sentinel", 1, 1, 10), ("Greatsword of the Fallen King", 14, 1, 60), ("Gnoll Pelt", -1, 14, 0), ("Band of Whispers", 8, 1, 5), ("Cloak of the Ember Hunt", 9, 1, 12)]
        .into_iter().enumerate().map(|(k, (n, wear, q, level))| thing(n, 900 + k as i64, wear, q, level, icon(k))).collect();
    all[0].item.no_trade = 1;
    all[0].item.stats = [(0, 6), (3, 4), (8, 45)].map(|(id, value)| net::dump::ItemStat { id, value }).to_vec();
    all
}

#[test]
#[ignore = "manual offline GPU fixture: requires local disc and output directory"]
fn offline_loot_rolls_png() {
    use crate::skin::stone::Theme;
    let (mut lib, src, out) = offline_assets();
    crate::settings::testing::reset(false);
    crate::settings::set_ui_mode(true).unwrap();
    let icons = item_icons(&lib);
    let stone = crate::settings::client();
    for (theme, tail) in [(Theme::Stone, ""), (Theme::Slate, "-slate")] {
        crate::settings::set_client(stone.clone().stone_with(|s| s.theme = theme));
        for (name, n, ready, at) in [("one", 1, false, None), ("many", 5, false, None), ("ready", 4, true, None), ("hover", 3, false, Some([440.0, 164.0])), ("press", 3, false, Some([456.0, 190.0])), ("keys", 3, false, None)] {
            let mut p = build();
            dress(&mut p, &icons);
            for (k, it) in spoils(&icons).into_iter().take(n).enumerate() {
                offer(&mut p, k as u32 + 1, [120, 44, 14, 90, 13][k], k != 1, it);
            }
            if ready {
                let now = p.session.now() as i64;
                p.raid.ready.check(net::readycheck::Check { id: 1, seconds: 30, asker: "Vaelstor".into() }, now);
            }
            if name == "keys" {
                assert!(p.raid.rolls.take_focus());
            }
            p.extras.pointer = at;
            take(&mut lib, &src, &out, &format!("rolls-{name}{tail}"), 1500, p);
        }
    }
    crate::settings::set_client(stone);
}

/// The loot rolls' cards as the mouse has them: an answer closes its card and no other,
/// Need that is not offered does nothing, the foot turns to those not shown, and nothing
/// on a card is the world's.
#[test]
#[ignore = "manual offline GPU fixture: requires local disc"]
fn loot_rolls_by_hand() {
    use crate::hudlayout::{self as hud, Beyond, Piece};
    use crate::skin::rolls::{corner, place};
    let mut d = Desk::new();
    let icons = item_icons(&d.lib);
    for (k, it) in spoils(&icons).into_iter().enumerate() {
        offer(&mut d.p, k as u32 + 1, 120, k != 1, it);
    }
    d.frames(3);
    let on = |b: [i32; 4]| hud::frame_point(Piece::RaidPrompts, [(b[0] + b[2]) as f32 / 2.0, (b[1] + b[3]) as f32 / 2.0], Beyond::of(SIZE));
    let ids = |d: &Desk| d.p.raid.rolls.open.iter().map(|o| o.id).collect::<Vec<_>>();
    let all = hud::drawn(Piece::RaidPrompts).expect("the cards");
    // Need where it is not offered: nothing
    d.click(on(place(corner(1), 0, 3)), false);
    assert_eq!(ids(&d), [1, 2, 3, 4, 5]);
    // Greed on the first, Pass on what is then the first
    d.click(on(place(corner(0), 1, 3)), false);
    assert_eq!(ids(&d), [2, 3, 4, 5]);
    d.click(on(place(corner(0), 2, 3)), false);
    assert_eq!(ids(&d), [3, 4, 5]);
    // the foot, with more than are shown
    offer(&mut d.p, 6, 120, true, spoils(&icons).remove(0));
    offer(&mut d.p, 7, 120, true, spoils(&icons).remove(3));
    d.frames(2);
    let foot = [corner(3)[0] + 110, corner(3)[1] + 1, corner(3)[0] + 200, corner(3)[1] + 13];
    d.click(on(foot), false);
    d.click(on(place(corner(0), 0, 3)), false);
    assert_eq!(ids(&d), [3, 4, 6, 7], "turned to the last three: 5 was the first of them");
    // the wheel turns back to the first
    let at = render::ui::window_from_frame(SIZE, on(place(corner(1), 1, 3)));
    assert!(d.p.roll_wheel((at[0] as f64, at[1] as f64), SIZE, 1.0));
    d.frames(1);
    d.click(on(place(corner(0), 0, 3)), false);
    assert_eq!(ids(&d), [4, 6, 7]);
    // a card is no way to the world, and it tells of its item
    let body = [corner(0)[0] + 100, corner(0)[1] + 4, corner(0)[0] + 140, corner(0)[1] + 24];
    d.point(on(body));
    let at = render::ui::window_from_frame(SIZE, on(body));
    assert!(d.p.rolls_cover(at, SIZE));
    assert!(d.p.raid.rolls.told(Some([body[0] as f32 + 4.0, body[1] as f32 + 4.0])).is_some_and(|t| t.0.item.name == "Band of Whispers"));
    // the ready check over them: its answer, and they move back up
    let now = d.p.session.now() as i64;
    d.p.raid.ready.check(net::readycheck::Check { id: 1, seconds: 30, asker: "Vaelstor".into() }, now);
    d.frames(2);
    d.click(on(place(corner(0), 0, 2)), false);
    assert!(!d.p.raid.ready.is_open());
    assert_eq!(ids(&d), [4, 6, 7]);
    // clear of the rest of the screen
    let hit = |a: [f32; 4], b: [f32; 4]| a[0] < b[2] - 1.0 && b[0] < a[2] - 1.0 && a[1] < b[3] - 1.0 && b[1] < a[3] - 1.0;
    for (p, r) in hud::drawn_all() {
        assert!(p == Piece::RaidPrompts || !hit(all, r), "over {p:?}: {all:?} {r:?}");
    }
    // the Controller interface: the game's own strips again
    crate::settings::set_ui_mode(false).unwrap();
    d.frames(2);
    d.click(on([436 + 90, 164 + 29, 436 + 106, 164 + 37]), false);
    assert_eq!(ids(&d), [6, 7]);
    crate::settings::testing::reset(false);
    hud::testing_reset();
}

/// The quick chat's window, wheel and pet's buttons by hand: its key tapped and held; an
/// emote, a line and the pet's orders; a line found, dragged to the bars, edited, made and
/// deleted; what is on the wheel chosen; nothing done by a key that is only let go of.
#[test]
#[ignore = "manual offline GPU interaction test: requires local disc"]
fn quick_actions_by_hand() {
    use crate::extras::field::Typed;
    use crate::extras::petbar;
    use crate::floats::{Act, quick::Do};
    let mut d = Desk::new();
    d.p.session.conn = fixture_play().session.conn;
    d.p.session.self_id = Some(0x100);
    d.p.session.record = Some(Vec::new());
    d.p.quick.sets = crate::floats::quick::servers();
    petbar::testing_reset();
    d.frames(2);
    let sent = |d: &mut Desk| -> Vec<Vec<u8>> { std::mem::take(d.p.session.record.as_mut().unwrap()).into_iter().map(|r| r.1).collect() };
    let op = |v: &[Vec<u8>], o: u8| v.iter().filter(|m| m.len() > 1 && m[0] == o && m[1] == 0).cloned().collect::<Vec<_>>();
    let at = |d: &Desk, a: Act| -> [f32; 2] { mid(d.p.floats.hits.iter().rev().find(|h| h.act == a).unwrap_or_else(|| panic!("{a:?} is not there")).rect) };
    let of = |d: &Desk, name: &str| -> [f32; 2] {
        let n = d.p.floats.quick.acts.iter().position(|o| o.name == name).unwrap_or_else(|| panic!("{name}: {:?}", d.p.floats.quick.acts.iter().map(|o| &o.name).collect::<Vec<_>>()));
        mid(d.p.floats.hits.iter().rev().find(|h| h.act == Act::Quick(Do::Use(n))).unwrap().rect)
    };
    let own = |d: &mut Desk, a: Act| {
        let p = at(d, a);
        d.click(p, false);
        d.frames(2);
    };
    let tap = |d: &mut Desk| {
        assert!(d.p.quick_down(false));
        d.frames(1);
        assert!(d.p.quick_up());
        d.frames(3);
    };
    // the pet's buttons are there from the first
    assert_eq!((petbar::testing_hits().len(), petbar::stance()), (6, Some(3)));
    // tapped: up, and away again; the game goes on
    tap(&mut d);
    assert!(d.p.floats.is_open(Win::Quick) && d.p.mode == 0);
    tap(&mut d);
    assert!(!d.p.floats.is_open(Win::Quick) && !d.p.quick_up());
    tap(&mut d);
    sent(&mut d);
    let p = of(&d, "Wave");
    d.click(p, false);
    assert_eq!(op(&sent(&mut d), 30).len(), 1, "waved");
    // the pet told from the window, and from its own buttons: both show it
    let p = of(&d, "Passive");
    d.click(p, false);
    assert_eq!(op(&sent(&mut d), 0x41), [vec![0x41, 0, 1]]);
    assert_eq!(petbar::stance(), Some(2));
    let p = mid(petbar::testing_hits()[5]);
    d.click(p, false);
    assert_eq!((op(&sent(&mut d), 0x41), petbar::stance()), (vec![vec![0x41, 0, 4]], Some(5)));
    d.p.add_chat("Your pet cannot be aggressive.".into(), [1.0; 4]);
    assert_eq!(petbar::stance(), Some(2));
    let p = mid(petbar::testing_hits()[0]);
    d.click(p, false);
    let m = op(&sent(&mut d), 0x41);
    assert!(m.len() == 1 && m[0][2] == 8, "an attack, not a target: {m:?}");
    d.click(p, true);
    assert!(sent(&mut d).iter().all(|m| m[0] != 0x41) && d.p.extras.menu.is_none(), "the right button gives no order");
    // ... it asks whether they are to go
    d.p.keyboard = true;
    d.click(mid(petbar::testing_hits()[0]), true);
    let p = at(&d, Act::Answer(1));
    d.click(p, false);
    assert!(d.p.floats.ask.is_none() && crate::settings::client().pet_buttons);
    // a line said, and one found
    let before = d.p.session.record.as_ref().unwrap().len();
    let p = of(&d, "Assist Me");
    d.click(p, false);
    assert!(d.p.session.record.as_ref().unwrap().len() > before, "said");
    own(&mut d, Act::Field);
    d.typed("good");
    d.frames(2);
    assert!(d.p.floats.quick.acts.iter().any(|o| o.name == "Goodbye") && !d.p.floats.quick.acts.iter().any(|o| o.name == "Hail"));
    // (its letters are the search's, not the key's)
    assert!(d.key(Typed::Escape) && d.p.floats.is_open(Win::Quick) && !d.p.floats.typing());
    // dragged to an empty slot of the bars, where it is a macro gem
    if let Some(a) = d.p.abilities.values_mut().find(|a| a.valid != 0 && a.slot == 25) {
        (a.slot, a.valid) = (-1, 0);
    }
    d.frames(2);
    let slot = (0..448).step_by(6).flat_map(|y| (0..640).step_by(6).map(move |x| [x as f32, y as f32])).find(|&f| {
        let s = d.p.pc_gem_at(render::ui::window_from_frame(SIZE, f), SIZE);
        s.is_some_and(|s| d.p.gem_in_slot(s).is_none()) && !d.p.floats.covers(f)
    }).expect("an empty slot");
    let n = d.p.pc_gem_at(render::ui::window_from_frame(SIZE, slot), SIZE).unwrap();
    // (locked, an empty slot still takes one)
    crate::settings::set_bars_locked(true).unwrap();
    let p = of(&d, "Assist Me");
    d.drag(p, slot);
    crate::settings::set_bars_locked(false).unwrap();
    assert_eq!(d.p.macro_gems.get(n).map(|g| g.title()).as_deref(), Some("Assist Me"));
    assert!(d.p.macro_gems.held.is_none() && d.p.floats.carry.is_none());
    // onto a spell, the bars locked or not: in its place, the spell on the pointer
    let on = (0..448).step_by(6).flat_map(|y| (0..640).step_by(6).map(move |x| [x as f32, y as f32])).find(|&f| {
        let s = d.p.pc_gem_at(render::ui::window_from_frame(SIZE, f), SIZE);
        s.is_some_and(|s| d.p.gem_in_slot(s).is_some()) && !d.p.floats.covers(f)
    }).expect("a spell's slot");
    let there = d.p.pc_gem_at(render::ui::window_from_frame(SIZE, on), SIZE).unwrap();
    let spell = d.p.gem_in_slot(there).unwrap().id;
    crate::settings::set_bars_locked(true).unwrap();
    let p = of(&d, "Assist Me");
    d.drag(p, on);
    let (index, slot_of) = d.p.gem_asked_for_test().expect("the spell asked off");
    d.p.ability_slot(index, slot_of);
    d.frames(1);
    assert_eq!(d.p.macro_gems.get(there).map(|g| g.title()).as_deref(), Some("Assist Me"), "not lost");
    assert_eq!((d.p.carried_gem(), d.p.macro_gems.held.is_none()), (Some(spell), true));
    crate::settings::set_bars_locked(false).unwrap();
    d.p.pc_gems = Default::default();
    d.p.macro_gems.take(there);
    d.frames(2);
    // changed: the server told, the gem with it
    sent(&mut d);
    let p = of(&d, "Assist Me");
    d.click(p, true);
    d.frames(2);
    assert!(d.p.floats.quick.edit.is_some() && d.p.floats.typing_in() == Some(Win::Quick));
    assert!(d.key(Typed::Enter));
    d.typed(" Now!");
    assert!(d.key(Typed::Enter));
    assert!(d.p.floats.quick.edit.is_none() && !d.p.floats.typing());
    let line = String::from_utf16_lossy(d.p.quick.sets.set(10).unwrap().pairs[3].text.as_deref().unwrap());
    assert_eq!(line, "I am attacking %4, please assist me! Now!");
    assert_eq!(op(&sent(&mut d), 0x6C).len(), 1);
    assert_eq!(d.p.macro_gems.get(n).map(|g| String::from_utf16_lossy(&g.line)), Some(line.clone()));
    assert_eq!(d.p.extras.wheel.spots[2].as_ref().map(|g| String::from_utf16_lossy(&g.line)), Some(line.clone()), "and what is on the wheel");
    // a line of the player's own: made, there, deleted once asked
    own(&mut d, Act::Quick(Do::New));
    d.typed("Oom");
    assert!(d.key(Typed::Tab));
    d.typed("Out of power,");
    own(&mut d, Act::Quick(Do::Put(1)));
    own(&mut d, Act::Quick(Do::Save));
    assert_eq!(d.p.floats.quick.mine.values().map(|g| String::from_utf16_lossy(&g.line)).collect::<Vec<_>>(), ["Out of power, %1"]);
    assert!(sent(&mut d).iter().all(|m| m[0] != 0x6C), "kept here");
    let p = of(&d, "Oom");
    d.click(p, true);
    d.frames(2);
    own(&mut d, Act::Quick(Do::Delete));
    assert!(d.p.floats.ask.is_some() && d.p.floats.quick.mine.len() == 1);
    own(&mut d, Act::Answer(0));
    assert!(d.p.floats.quick.mine.is_empty() && d.p.floats.quick.edit.is_none());
    // the wheel set up: one off, another in its place, and none done meanwhile
    own(&mut d, Act::Quick(Do::Setup));
    sent(&mut d);
    for name in ["Wave", "Bow"] {
        let p = of(&d, name);
        d.click(p, false);
    }
    assert_eq!(d.p.extras.wheel.spots[6].as_ref().map(|g| g.title()).as_deref(), Some("Bow"));
    assert!(op(&sent(&mut d), 30).is_empty());
    assert!(d.key(Typed::Escape) && !d.p.floats.quick.setup && d.p.floats.is_open(Win::Quick));
    assert!(d.key(Typed::Escape) && !d.p.floats.is_open(Win::Quick));
    // held: the wheel round the pointer; let go on the left, a bow
    let open = |d: &mut Desk| {
        assert!(d.p.quick_down(false) && d.p.quick_down(true));
        d.wait(230);
        assert!(d.p.wheel_up() && !d.p.floats.is_open(Win::Quick));
        d.p.extras.wheel.up.unwrap().mid
    };
    d.point([300.0, 220.0]);
    let m = open(&mut d);
    d.point([m[0] - 80.0, m[1]]);
    assert!(d.p.quick_up() && !d.p.wheel_up() && !d.p.floats.is_open(Win::Quick));
    assert_eq!(op(&sent(&mut d), 66).len(), 1, "bowed");
    // let go in the middle, put away by the right button, the keys lost: nothing
    d.point([300.0, 220.0]);
    open(&mut d);
    assert!(d.p.quick_up());
    let m = open(&mut d);
    d.click([m[0], m[1] - 80.0], true);
    assert!(!d.p.wheel_up() && !d.p.quick_up());
    let m = open(&mut d);
    d.point([m[0], m[1] - 80.0]);
    assert!(d.p.quick_cancel() && !d.p.quick_up());
    assert!(sent(&mut d).iter().all(|m| ![30, 66, 67, 68, 0x41].contains(&m[0])));
    // clicked: done at once, and the world has no click
    let m = open(&mut d);
    d.click([m[0], m[1] - 86.0], false);
    assert!(!d.p.wheel_up());
    assert_eq!(op(&sent(&mut d), 0x41).len(), 1, "the pet sent at the target");
    assert!(!d.p.quick_up());
    // no pet: no buttons
    d.p.pet_id = u32::MAX;
    d.frames(2);
    assert!(petbar::testing_hits().is_empty());
    // turned off
    d.p.pet_id = 0x400;
    let kept = crate::settings::client();
    crate::settings::set_client(kept.stone_with(|s| s.pet_buttons = false));
    d.frames(2);
    assert!(petbar::testing_hits().is_empty());
    // with the windows full pages the menus are as they were
    crate::settings::set_client(kept.stone_with(|s| s.popups = false));
    assert!(!d.p.quick_down(false));
    petbar::testing_reset();
    crate::settings::testing::reset(false);
}

/// The quick chat for the eye.
#[test]
#[ignore = "manual offline GPU fixture: requires local disc and output directory"]
fn offline_quick_png() {
    use crate::floats::quick::{Do, Edit};
    let (mut lib, src, out) = offline_assets();
    crate::settings::testing::reset(false);
    crate::settings::set_ui_mode(true).unwrap();
    let kept = crate::settings::client();
    let base = || {
        let mut p = build();
        p.quick.sets = crate::floats::quick::servers();
        p.quick_who();
        p
    };
    let window = |size: Option<[f32; 2]>| {
        let mut p = base();
        p.floats.place(Win::Quick);
        p.floats.raise(Win::Quick);
        if size.is_some() {
            p.floats.places.insert(Win::Quick, crate::floats::Place { at: [0.5, 0.34], percent: 100, size });
        }
        p
    };
    for (name, theme) in [("", kept.theme), ("-slate", crate::skin::stone::Theme::Slate)] {
        crate::settings::set_client(kept.stone_with(|s| s.theme = theme));
        let mut shot = |n: &str, p: Play| take(&mut lib, &src, &out, &format!("quick-{n}{name}"), 1500, p);
        crate::extras::petbar::testing_reset();
        shot("window", window(None));
        let mut p = window(None);
        p.floats.quick.tab = 2;
        p.extras.float_at = Some([420.0, 215.0]);
        shot("tip", p);
        let mut p = window(None);
        p.quick_act(Do::Setup);
        shot("setup", p);
        let mut p = window(None);
        let one = crate::floats::quick::tabs(&p.quick.sets, &|l, _| String::from_utf16_lossy(l), &Default::default())[0].1[1].clone();
        p.floats.quick.edit = Some(Edit::of(Some(one)));
        p.floats.quick.second(true);
        p.floats.type_in(Some(Win::Quick));
        shot("edit", p);
        let mut p = window(None);
        p.quick_act(Do::New);
        shot("new", p);
        shot("small", window(Some(Win::Quick.least())));
        shot("wide", window(Some([600.0, 330.0])));
        let mut p = window(None);
        p.pet_id = u32::MAX;
        p.floats.quick.field.text = "zebra".into();
        shot("nopet", p);
        for (n, to, pet) in [("wheel", [320.0, 150.0], true), ("wheel-rest", [321.0, 224.0], true), ("wheel-nopet", [260.0, 224.0], false)] {
            let mut p = base();
            if !pet {
                p.pet_id = u32::MAX;
            }
            if let Some(g) = p.extras.wheel.spots[7].clone() {
                p.extras.wheel.turn(&g);
            }
            p.extras.wheel.open(Some([320.0, 224.0]), [-100.0, 0.0, 740.0, 448.0]);
            p.extras.wheel.point(to);
            shot(n, p);
        }
        let mut p = base();
        // many buffs, and the group's under the pet
        p.pointer_view = None;
        shot("pet", p);
    }
    crate::extras::petbar::testing_reset();
    crate::settings::testing::reset(false);
}

/// The middle of the cog of the main box (0) or of tab `t`'s own window, on the screen.
fn cog_of(d: &Desk, t: usize) -> [f32; 2] {
    use crate::hudlayout::{self as hud, Beyond, Piece};
    let c = d.p.wnd_chat.as_ref().unwrap();
    let c = if t == 0 { c } else { c.pane(t).expect("its own window") };
    hud::frame_point(Piece::of_chat(t), c.testing_cog().expect("the cog"), Beyond::of(SIZE))
}

/// Chat Options by the mouse: the cog brings them up, each row changes the chat at once and
/// is kept, a tab has a look of its own while it is asked to, and nothing else of the chat
/// is any different for it.
#[test]
#[ignore = "manual offline GPU interaction test: requires local disc"]
fn the_chat_cog_by_hand() {
    use crate::chat::style::{ChatStyle, Names, Stamps};
    use crate::chat::{Kind, channel_tab};
    use crate::extras::field::Typed;
    use crate::floats::Act;
    use crate::floats::chatopts::{Do, Row};
    use crate::hudlayout::{self as hud, Beyond, Piece};
    let mut d = Desk::new();
    (d.p.keyboard, d.p.touched) = (true, false);
    crate::chat::style::CLOCK.set(Some(15 * 60 + 35));
    for n in 0..30 {
        d.p.add_chat(format!("Edrulian tells the guild: line {n} of the guild's, and it is one that goes on over the end of its row"), [0.25, 1.0, 0.8, 1.0]);
    }
    d.frames(3);
    let rows = |d: &Desk| d.p.wnd_chat.as_ref().unwrap().testing_drawn();
    let find = |d: &Desk, f: &dyn Fn(Act) -> bool| mid(d.p.floats.hits.iter().rev().find(|h| h.win == Some(Win::Chat) && f(h.act)).expect("it is there").rect);
    let step = |d: &mut Desk, row: Row| {
        let at = find(d, &|a| a == Act::Chat(Do::Step(row, 1)));
        d.click(at, false);
    };
    let to = |d: &mut Desk, row: Row, t: f32| {
        let Some(Act::Chat(Do::Slide(_, [a, b]))) = d.p.floats.hits.iter().map(|h| h.act).find(|a| matches!(a, Act::Chat(Do::Slide(r, _)) if *r == row)) else { panic!("{row:?}") };
        let y = find(d, &|x| matches!(x, Act::Chat(Do::Slide(r, _)) if r == row))[1];
        d.drag([(a + b) / 2.0, y], [a + (b - a) * t, y]);
    };
    let look = || crate::settings::client().chat_look;
    let kept = || crate::settings::ClientOptions::from_text(&crate::settings::client().to_text());
    let box_at = hud::drawn(Piece::Chat).unwrap();
    let before = rows(&d);

    // its room is not taken from the tabs' one row
    let high = |n: &str| d.p.wnd_chat.as_ref().unwrap().testing_tab(n).unwrap()[1];
    assert_eq!(high("Main"), high("System"));

    // the cog, and off again by it
    let cog = cog_of(&d, 0);
    d.click(cog, false);
    assert!(d.p.floats.is_open(Win::Chat));
    let w = d.p.floats.shown.iter().find(|s| s.win == Win::Chat).unwrap().rect;
    assert!(w[3] < cog[1] + 1.0 || w[0] > cog[0] || w[2] < cog[0], "clear of its own cog: {w:?} {cog:?}");
    d.click(cog, false);
    assert!(!d.p.floats.is_open(Win::Chat));
    d.click(cog, false);

    // room between messages, a message's own rows still together, the box as large as it was
    for _ in 0..3 {
        step(&mut d, Row::Gap);
    }
    assert_eq!(look().gap, 3);
    let now = rows(&d);
    assert!(now.len() < before.len() && now.last().unwrap().0 == before.last().unwrap().0);
    assert_eq!(hud::drawn(Piece::Chat).unwrap(), box_at);
    let tall: Vec<i32> = now.iter().map(|r| r.1[1] - r.1[0]).collect();
    assert!(tall.iter().max() > tall.iter().min() && now.windows(2).all(|w| w[0].1[1] == w[1].1[0]), "no row is over another, none has a hole between: {now:?}");
    // a line on the screen is the one clicked, dragged over and copied
    let at = |d: &Desk, r: &(String, [i32; 2], bool)| hud::frame_point(Piece::Chat, [d.p.wnd_chat.as_ref().unwrap().testing_cog().unwrap()[0] - 60.0, (r.1[0] + r.1[1]) as f32 / 2.0], Beyond::of(SIZE));
    let px = |p: [f32; 2]| { let w = render::ui::window_from_frame(SIZE, p); (w[0] as f64, w[1] as f64) };
    let (a, b) = (at(&d, &now[now.len() - 3]), at(&d, &now[now.len() - 1]));
    assert!(d.p.chat_press(px(a), SIZE, true));
    for k in 1..=5 {
        let t = k as f32 / 5.0;
        d.p.chat_moved(px([a[0], a[1] + (b[1] - a[1]) * t]), SIZE);
        d.frames(1);
    }
    let _ = d.p.chat_release();
    let copied = crate::chat::copy_text().unwrap();
    assert_eq!(copied.lines().collect::<Vec<_>>(), now[now.len() - 3..].iter().map(|r| r.0.as_str()).collect::<Vec<_>>());
    d.p.wnd_chat.as_mut().unwrap().clear_selection(false);
    // the wheel to the first of them and back, by its own steps
    let over = at(&d, &now[1]);
    for _ in 0..160 {
        d.p.wnd_chat.as_mut().unwrap().pc_wheel(Play::chat_point(px(over), SIZE), 1.0);
        d.frames(1);
    }
    let old = rows(&d);
    assert!(old[0].0.starts_with("Halvor shouts: Yes"), "the oldest is reached: {old:?}");
    for _ in 0..200 {
        d.p.wnd_chat.as_mut().unwrap().pc_wheel(Play::chat_point(px(over), SIZE), -1.0);
        d.frames(1);
    }
    assert_eq!(rows(&d), now);

    // the rest of the page, a step back with the right button, and all of it kept
    step(&mut d, Row::Stamps);
    step(&mut d, Row::Stamps);
    step(&mut d, Row::Names);
    step(&mut d, Row::Strip);
    step(&mut d, Row::Stripes);
    let back = find(&d, &|a| a == Act::Chat(Do::Step(Row::Names, 1)));
    d.click(back, true);
    d.click(back, true);
    assert_eq!(look(), ChatStyle { gap: 3, line: 1, stamps: Stamps::Full, names: Names::Line, strip: Some(true), stripes: true, text: 0 });
    assert_eq!(kept().chat_look, look());
    to(&mut d, Row::Text, 0.9);
    assert!(crate::settings::client().chat_text_size > 27 && hud::drawn(Piece::Chat).unwrap()[1] < box_at[1], "all of the chat is larger, its box with it");
    let reset = find(&d, &|a| a == Act::Chat(Do::Reset));
    d.click(reset, false);
    assert_eq!((look(), crate::settings::client().chat_text_size, rows(&d)), (ChatStyle::default(), 21, before.clone()));
    assert!(!d.p.floats.hits.iter().any(|h| h.act == Act::Chat(Do::Reset)), "nothing more to put back");

    // Guild has a look of its own; Main has not, and says so as it is shown
    let guild = channel_tab(Kind::Guild);
    let tab = |d: &Desk, n: &str| hud::frame_point(Piece::Chat, d.p.wnd_chat.as_ref().unwrap().testing_tab(n).unwrap(), Beyond::of(SIZE));
    let g = tab(&d, "Guild");
    d.click(g, false);
    step(&mut d, Row::Own);
    step(&mut d, Row::Gap);
    to(&mut d, Row::Text, 0.0);
    let own = crate::settings::client().chat_looks[guild].unwrap();
    assert!((own.gap, own.text, look()) == (1, crate::settings::CHAT_TEXT_MIN, ChatStyle::default()) && crate::settings::client().chat_text_size == 21);
    assert_eq!(hud::drawn(Piece::Chat).unwrap(), box_at, "a tab's smaller words do not shrink the box");
    let small = rows(&d);
    assert!(small.len() > before.len());
    let m = tab(&d, "Main");
    d.click(m, false);
    assert_eq!(rows(&d), before);
    let g = tab(&d, "Guild");
    d.click(g, false);
    assert_eq!(rows(&d), small);

    // its window alone: the cog is that window's, and the size it changes too
    let out = hud::frame_point(Piece::Chat, d.p.wnd_chat.as_ref().unwrap().testing_control().unwrap(), Beyond::of(SIZE));
    d.click(out, false);
    let cog = cog_of(&d, guild);
    d.click(cog, false);
    assert!(d.p.floats.is_open(Win::Chat) && d.p.floats.chat.of == guild);
    let page = find(&d, &|a| a == Act::Tab(2));
    d.click(page, false);
    let wide = crate::settings::client().chat_width;
    to(&mut d, Row::Rows, 0.2);
    let c = crate::settings::client();
    assert!(c.chat_pane_sizes[guild - 1].unwrap()[1] == 8 && (c.chat_width, c.chat_rows) == (wide, 7));
    to(&mut d, Row::Back, 0.2);
    assert_eq!(crate::settings::client().chat_opacity, 20);
    // put back among the tabs: the options stay up, and are the box's
    // (moved out of the way of the window, which is taller now)
    d.p.floats.places.insert(Win::Chat, crate::floats::Place { at: [0.05, 0.1], percent: 100, size: None });
    d.frames(2);
    let inner = d.p.wnd_chat.as_ref().unwrap().pane(guild).unwrap().testing_control().unwrap();
    d.click(hud::frame_point(Piece::of_chat(guild), inner, Beyond::of(SIZE)), false);
    assert!(d.p.floats.is_open(Win::Chat) && d.p.floats.chat.of == 0);

    // a name lit, and words: typed, kept through Escape, and cleared by the x alone
    let page = find(&d, &|a| a == Act::Tab(1));
    d.click(page, false);
    step(&mut d, Row::Me);
    step(&mut d, Row::Ping);
    let line = find(&d, &|a| a == Act::Field);
    d.click(line, false);
    d.typed("dragon, need cleric");
    assert!(d.key(Typed::Escape) && !d.p.floats.typing() && d.p.floats.is_open(Win::Chat));
    assert_eq!(kept().chat_words.text(), "dragon, need cleric");
    // (clear of the ping for the fixture's tell)
    d.wait(1100);
    d.p.cues.clear();
    for (s, is) in [("Halvor: good to see you, Tarin", true), ("Halvor: we NEED CLERIC now", true), ("Halvor: hello all", false), ("Tarin: I am a dragon", false)] {
        d.p.add_chat(s.into(), [1.0; 4]);
        d.frames(1);
        let r = rows(&d);
        assert!(r.iter().any(|r| s.starts_with(r.0.trim()) && r.2 == is), "{s}: {r:?}");
    }
    let pings = d.p.cues.iter().filter(|c| matches!(c, crate::sound::Cue::Named(crate::extras::ping::NAME, _))).count();
    assert_eq!(pings, 1, "two at once ring once");
    let clear = find(&d, &|a| a == Act::Clear);
    d.click(clear, false);
    assert_eq!(crate::settings::client().chat_words.text(), "");

    // a channel's colour, and the game's own again
    let page = find(&d, &|a| a == Act::Tab(3));
    d.click(page, false);
    let k = Kind::Guild.index();
    let at = find(&d, &|a| a == Act::Chat(Do::Channel(k)));
    d.click(at, false);
    let at = find(&d, &|a| a == Act::Chat(Do::Ink(5)));
    d.click(at, false);
    assert_eq!((crate::settings::client().chat_inks[k], kept().chat_inks[k]), (5, 5));
    let at = find(&d, &|a| a == Act::Chat(Do::Ink(0)));
    d.click(at, false);
    assert_eq!(crate::settings::client().chat_inks[k], 0);
    let done = find(&d, &|a| a == Act::Chat(Do::Done));
    d.click(done, false);
    assert!(!d.p.floats.is_open(Win::Chat));

    // with the pop-ups turned off it comes up all the same: there is no other page of it
    crate::settings::set_client(crate::settings::client().stone_with(|s| s.popups = false));
    let cog = cog_of(&d, 0);
    d.click(cog, false);
    d.frames(5);
    assert!(d.p.floats.is_open(Win::Chat) && d.p.mode == 0);
    assert!(d.key(Typed::Escape) && !d.p.floats.is_open(Win::Chat));
    crate::chat::style::CLOCK.set(None);
    crate::settings::testing::reset(false);
}

/// The cog, its window's pages and the looks, for the eye.
#[test]
#[ignore = "manual offline GPU fixture: requires local disc and output directory"]
fn offline_chat_options_png() {
    use crate::chat::style::{ChatStyle, Names, Stamps, Words};
    let cog = {
        let mut d = Desk::new();
        d.frames(3);
        d.p.wnd_chat.as_ref().unwrap().testing_cog().unwrap()
    };
    let (mut lib, src, out) = offline_assets();
    crate::settings::testing::reset(false);
    crate::settings::set_ui_mode(true).unwrap();
    crate::chat::style::CLOCK.set(Some(15 * 60 + 35));
    let kept = crate::settings::client();
    let talk = || {
        let mut p = build();
        for (s, c) in [
            ("Vaelstor tells the group: Tarin, can you pull the next one?", [0.502, 0.502, 1.0, 1.0]),
            ("Halvor shouts: selling a Runed Bastard Sword, tell me what it is worth to you", [0.25, 1.0, 0.25, 1.0]),
            ("Sorinthe: ready", [1.0; 4]),
        ] {
            p.add_chat(s.into(), c);
        }
        p
    };
    for (name, theme) in [("", kept.theme), ("-slate", crate::skin::stone::Theme::Slate)] {
        let base = kept.stone_with(|s| s.theme = theme);
        let mut shot = |n: &str, p: Play| take(&mut lib, &src, &out, &format!("cog-{n}{name}"), 1500, p);
        crate::settings::set_client(base);
        shot("plain", talk());
        let mut p = talk();
        let mut c = crate::chat::WndChat::new();
        c.testing_point(cog);
        p.wnd_chat = Some(c);
        shot("lit", p);
        let d = ChatStyle::default();
        for (n, look, me) in [
            ("roomy", ChatStyle { gap: 2, stamps: Stamps::Full, names: Names::Bold, ..d }, true),
            ("stripes", ChatStyle { gap: 1, line: 2, stamps: Stamps::Short, stripes: true, strip: Some(false), ..d }, true),
            ("line", ChatStyle { line: 0, names: Names::Line, strip: Some(true), ..d }, false),
        ] {
            crate::settings::set_client(base.stone_with(|s| (s.chat_look, s.chat_me) = (look, me)));
            shot(n, talk());
        }
        for (n, tab) in ["messages", "highlights", "window", "colors"].into_iter().zip(0..) {
            crate::settings::set_client(base.stone_with(|s| {
                (s.chat_look, s.chat_me, s.chat_words) = (ChatStyle { gap: 1, stamps: Stamps::Full, ..d }, true, Words::of("dragon, LFG cleric"));
                s.chat_inks[3] = 5;
            }));
            let mut p = talk();
            p.floats.chat.rest();
            (p.floats.chat.tab, p.floats.chat.channel) = (tab, 3);
            p.floats.raise(Win::Chat);
            shot(n, p);
        }
    }
    crate::chat::style::CLOCK.set(None);
    crate::settings::testing::reset(false);
}

/// Every race in a robe, as made, long and short (`longrobe`), side by side in the world.
#[test]
#[ignore = "manual offline GPU fixture: requires local disc and output directory"]
fn offline_robes_png() {
    use crate::longrobe::Length;
    let (mut lib, src, out) = offline_assets();
    if lib.file_named("CHAR.ESF").is_none() {
        lib.add("CHAR.ESF", esf::Container::open(crate::disc(None).unwrap().read("CHAR.ESF").unwrap()).unwrap());
    }
    let scene = src.scene(&lib);
    let (w, _, _) = src.walker(&mut lib, &scene).expect("offline world walker");
    let (at, eye) = (glam::Vec3::from(w.cam.walk.phys.position.to_array()), glam::Vec3::from(w.eye_position()));
    let fwd = glam::Vec3::new(at.x - eye.x, 0.0, at.z - eye.z).normalize();
    let side = fwd.cross(glam::Vec3::Y);
    // looking back at the eye
    let hpr = [fwd.x.atan2(fwd.z) + std::f32::consts::PI, 0.0, 0.0];
    crate::settings::testing::reset(false);
    crate::settings::set_ui_mode(true).unwrap();
    let kept = crate::settings::client();
    for length in [Length::Made, Length::Long, Length::Short] {
        for (kin, sex) in [(0, "Female"), (0, "Male"), (1, "Female"), (1, "Male")] {
            crate::settings::set_client(crate::settings::ClientOptions { robe_length: length, ..kept.clone() });
            let mut p = build();
            p.group.in_group = false;
            p.group.members.clear();
            p.pet_id = u32::MAX;
            p.target = u32::MAX;
            for s in 1..5 {
                p.entities.slots[s] = None;
            }
            for (i, race) in ["Human", "Elf", "DarkElf", "Barbarian", "Erudite", "Gnome", "Dwarf", "Troll", "Halfling", "Ogre"].into_iter().skip(5 * kin).take(5).enumerate() {
                let model = vi::hash::hash_resource_id(&format!("{race}{sex}"));
                let pos = (at + side * [-3.9, -2.7, -1.5, 1.6, 3.3][i] + fwd * 1.0).to_array();
                let c = net::entity::Creature { name: if race == "DarkElf" { "Dark Elf".into() } else { race.into() }, robe: 0, floor: at.y, p256: 2, ..Default::default() };
                p.entities.slots[1 + i] = Some(net::entity::Entity {
                    id: 0x500 + i as u32, kind: net::entity::TYPE_CREATURE, p18: 1, p19: 255, model, drawn_model: model, scale: 1.0, pos, actor_pos: pos,
                    hpr, actor_hpr: hpr, creature: Some(c), ..Default::default()
                });
            }
            crate::hideui::show();
            crate::hideui::toggle();
            take(&mut lib, &src, &out, &format!("robes-{}-{sex}-{kin}", length.key()), 1500, p);
        }
    }
    crate::settings::testing::reset(false);
}

/// The pet's card by hand: as wide as its name needs, its buttons beside it still.
#[test]
#[ignore = "manual offline GPU interaction test: requires local disc"]
fn the_pets_card_fits_its_name_by_hand() {
    use crate::hudlayout::{Piece, drawn};
    let mut d = Desk::new();
    (d.p.keyboard, d.p.touched) = (true, false);
    let mut wide = |name: &str| {
        d.p.pet_name = name.into();
        d.frames(3);
        let (card, bar) = (drawn(Piece::Pet).expect("the card"), drawn(Piece::PetBar).expect("its buttons"));
        assert!((0.0..6.0).contains(&(bar[0] - card[2])), "{name}: {card:?} {bar:?}");
        card[2] - card[0]
    };
    let (short, long, longest) = (wide("Rat"), wide("Deathfist champion"), wide("An Extraordinarily Long Winded Creature Of Old"));
    assert!(short < long && long < longest, "{short} {long} {longest}");
}

/// The hotbars' lock and what is dropped on a gem, by hand: an ability dragged out of its
/// window onto a full slot takes it, the old gem on the pointer, locked or not; locked, none
/// is moved or taken off.
#[test]
#[ignore = "manual offline GPU interaction test: requires local disc"]
fn hotbar_lock_and_swap_by_hand() {
    use crate::floats::Act;
    let mut d = Desk::new();
    // the login's own connection, for what is sent to be seen
    d.p.session.conn = fixture_play().session.conn;
    d.p.floats.raise(Win::Abilities);
    d.p.floats.place(Win::Abilities);
    d.frames(3);
    let cell = |d: &Desk, slot: i64| (0..400).flat_map(|y| (0..700).map(move |x| [x as f32 + 2.0, 42.0 + y as f32]))
        .find(|&f| d.p.pc_gem_at(render::ui::window_from_frame(SIZE, f), SIZE) == Some(slot)).expect("the slot on the bars");
    let (old, slot) = d.p.abilities.values().find(|a| a.valid != 0 && a.slot >= 0 && a.slot < 10).map(|a| (a.id, a.slot)).expect("a gem on the bars");
    let new = d.p.floats.hits.iter().find_map(|h| match h.act {
        Act::Ability(id) if d.p.abilities.get(&id).is_some_and(|a| a.valid == 0) => Some((id, mid(h.rect))),
        _ => None,
    });
    let (new, from) = new.unwrap_or_else(|| {
        // the list's first, taken off its bar
        let h = d.p.floats.hits.iter().find_map(|h| match h.act { Act::Ability(id) if id != old => Some((id, mid(h.rect))), _ => None }).unwrap();
        let a = d.p.abilities.get_mut(&h.0).unwrap();
        (a.valid, a.slot) = (0, -1);
        h
    });
    let to = cell(&d, slot);
    crate::settings::set_bars_locked(true).unwrap();
    d.p.session.record = Some(Vec::new());
    let (empty, there) = (0..400).step_by(6).flat_map(|y| (0..640).step_by(6).map(move |x| [x as f32, 42.0 + y as f32])).find_map(|f| {
        let s = d.p.pc_gem_at(render::ui::window_from_frame(SIZE, f), SIZE).filter(|_| !d.p.floats.covers(f))?;
        (d.p.gem_in_slot(s).is_none() && d.p.macro_gems.get(s).is_none()).then_some((s, f))
    }).expect("an empty slot in sight");
    // one on the bars is not moved there out of its window, nor taken off by a right click
    if let Some(p) = d.p.floats.hits.iter().find_map(|h| match h.act { Act::Ability(id) if d.p.abilities[&id].valid != 0 => Some(mid(h.rect)), _ => None }) {
        d.drag(p, there);
    }
    d.p.book_actions(vec![crate::spellbook::Out::Send0033(d.p.abilities[&old].display_index, slot), crate::spellbook::Out::Send00FE, crate::spellbook::Out::Move(old, empty), crate::spellbook::Out::ClearBar(0)]);
    d.frames(2);
    assert!(d.p.session.record.as_ref().unwrap().iter().all(|m| ![0x33, 0xFE].contains(&m.1[0])), "locked: nothing moved or taken off");
    // a new one is added
    d.drag(from, there);
    let want = (d.p.abilities[&new].display_index as u8, empty as u8);
    assert!(d.p.session.record.as_ref().unwrap().iter().any(|m| m.1[0] == 0x33 && m.1.ends_with(&[want.0, want.1])), "locked: a new one on an empty slot: {want:?} {:?}", d.p.session.record);
    assert_eq!(d.p.session.record.as_ref().unwrap().iter().filter(|m| m.1[0] == 0x33).count(), 1, "and nothing else");
    // and in another's place, locked or not
    d.p.session.record = Some(Vec::new());
    d.drag(from, to);
    assert!(d.p.spell_gem_waiting(), "locked: a new one in another's place");
    let index = d.p.abilities[&new].display_index;
    d.p.ability_slot(index, slot);
    d.frames(2);
    assert_eq!((d.p.gem_in_slot(slot).map(|a| a.id), d.p.carried_gem()), (Some(new), Some(old)), "the old gem is on the pointer");
    // there it is on no bar: it goes on one, or is let go
    assert!(d.p.bars_take(Some(old), slot) && !d.p.bars_take(Some(new), empty), "the new one is on the bars now");
    crate::settings::testing::reset(false);
}

/// The lock beside the bars, open and closed, in both interfaces.
#[test]
#[ignore = "manual offline GPU fixture: requires local disc and output directory"]
fn offline_hotbar_lock_png() {
    let out = std::path::PathBuf::from(std::env::var_os("EQOA_OFFLINE_HUD_OUT").expect("set EQOA_OFFLINE_HUD_OUT"));
    let (mut lib, src, _) = offline_assets();
    for (name, pc, locked) in [("lock-stone-open", true, false), ("lock-stone-shut", true, true), ("lock-default-open", false, false), ("lock-default-shut", false, true)] {
        crate::settings::testing::reset(false);
        crate::hudlayout::testing_reset();
        crate::settings::set_ui_mode(pc).unwrap();
        let mut c = crate::settings::client();
        (c.bars_locked, c.stacked_bars) = (locked, true);
        crate::settings::set_client(c);
        let mut p = build();
        p.keyboard = true;
        take(&mut lib, &src, &out, name, 1200, p);
    }
    // Stone's with the mouse on them, in both themes
    for (t, theme) in [("stone", crate::skin::stone::Theme::Stone), ("slate", crate::skin::stone::Theme::Slate)] {
        for state in ["rest", "row", "x", "sure", "lock", "shut", "handles"] {
            crate::settings::testing::reset(false);
            crate::hudlayout::testing_reset();
            crate::settings::set_ui_mode(true).unwrap();
            let c = crate::settings::client().stone_with(|s| s.theme = theme);
            crate::settings::set_client(crate::settings::ClientOptions { bars_locked: state == "shut", ..c });
            let mut p = build();
            p.keyboard = true;
            let m = &mut p.hud_menus;
            m.bar_over = matches!(state, "row" | "x" | "sure").then_some(1);
            m.clear_hover = matches!(state, "x" | "sure").then_some(1);
            m.lock_hover = matches!(state, "lock" | "shut");
            if state == "sure" { p.ask_clear_for_test(1); }
            if state == "handles" { p.extras.pointer = Some([330.0, 380.0]); }
            take(&mut lib, &src, &out, &format!("bars-{t}-{state}"), 1200, p);
        }
    }
    for size in [(1920, 1080), (1280, 720)] {
        crate::settings::testing::reset(false);
        crate::hudlayout::testing_reset();
        crate::settings::set_ui_mode(true).unwrap();
        let script = crate::viewer::Script { ms: 1200, controls: Default::default() };
        crate::viewer::shot_with(&mut lib, &src, None, Some(script), size, out.join(format!("ui-lock-{}.png", size.1)).to_str().unwrap(), Some(build())).expect("capture");
    }
    crate::settings::testing::reset(false);
}

/// The lock and every x are on the screen and on nothing else, whatever the window's size
/// and in both interfaces.
#[test]
#[ignore = "manual offline GPU interaction test: requires local disc"]
fn hotbar_lock_is_clear_at_every_size() {
    const SIZES: [(u32, u32); 14] = [(800, 600), (1024, 768), (1280, 720), (1280, 800), (1366, 768), (1600, 900), (1680, 1050), (1920, 1080), (1920, 1200), (2560, 1080), (2560, 1440), (3440, 1440), (3840, 2160), (1080, 1920)];
    let mut d = Desk::new();
    let mut bad = Vec::new();
    for pc in [true, false] {
        crate::settings::testing::reset(false);
        crate::hudlayout::testing_reset();
        crate::settings::set_ui_mode(pc).unwrap();
        crate::settings::set_client(crate::settings::ClientOptions { stacked_bars: true, ..crate::settings::client() });
        for size in SIZES {
            for _ in 0..4 {
                d.now += 40;
                d.p.hud(d.r.ui.as_mut().expect("disc UI"), &d.w, d.now, glam::Mat4::IDENTITY, size, true);
            }
            let b = crate::hudlayout::Beyond::of(size);
            let s = b.screen();
            d.p.hud_menus.clear_all = true;
            d.p.hud(d.r.ui.as_mut().expect("disc UI"), &d.w, d.now, glam::Mat4::IDENTITY, size, true);
            let boxes: Vec<[i32; 4]> = d.p.hud_menus.clear_hits.iter().map(|h| h.1).chain(d.p.hud_menus.lock_hit).collect();
            assert!(boxes.len() > 1, "{size:?}");
            for c in boxes {
                let at = |x: i32, y: i32| crate::hudlayout::frame_point(crate::hudlayout::Piece::SpellBars, [x as f32, y as f32], b);
                let (p, q) = (at(c[0], c[1]), at(c[2], c[3]));
                if p[0] < s[0] - 0.1 || p[1] < s[1] - 0.1 || q[0] > s[2] + 0.1 || q[1] > s[3] + 0.1 {
                    bad.push(format!("pc {pc} {size:?}: off the screen {p:?} {q:?}"));
                }
                for (piece, r) in crate::hudlayout::drawn_all() {
                    if piece != crate::hudlayout::Piece::SpellBars && !piece.clicks_through() && p[0] < r[2] - 0.1 && q[0] > r[0] + 0.1 && p[1] < r[3] - 0.1 && q[1] > r[1] + 0.1 {
                        bad.push(format!("pc {pc} {size:?}: on {piece:?} {r:?} at {p:?} {q:?}"));
                    }
                }
            }
        }
    }
    crate::settings::testing::reset(false);
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// What a controller has for the bars, the pets and the map: the book's own menu moves a
/// gem (the one there changing places with it) and clears a bar; in both interfaces.
#[test]
#[ignore = "manual offline GPU interaction test: requires local disc"]
fn a_controllers_book_moves_and_clears_by_hand() {
    use crate::pointer::key;
    let mut d = Desk::new();
    for pc in [true, false] {
        crate::settings::testing::reset(false);
        crate::hudlayout::testing_reset();
        crate::settings::set_ui_mode(pc).unwrap();
        d.p = build();
        d.p.take_modules(None);
        d.p.attach_ui(&mut d.r, &d.device, &d.queue, render::TARGET_FORMAT, &d.lib);
        d.p.keyboard = false;
        d.frames(3);
        // two on the first bar, as the server has them
        let ids: Vec<i64> = d.p.abilities.values().take(2).map(|a| a.id).collect();
        for a in d.p.abilities.values_mut() {
            let at = ids.iter().position(|&id| id == a.id);
            (a.valid, a.slot) = (at.is_some() as _, at.map_or(-1, |n| n as i64));
        }
        d.p.session.record = Some(Vec::new());
        d.p.start_actions(vec![(0x0801_0000, 0)]);
        d.frames(3);
        assert!(d.p.mode == 5 && d.p.book.visible, "the book, pc {pc}");
        let press = |d: &mut Desk, k: i32| {
            d.p.book_key(k, true);
            d.p.book_key(k, false);
            d.frames(2);
        };
        // the row of the popup with these words
        let choose = |d: &mut Desk, words: &str| {
            let menus = crate::client_image::Menus::default();
            let n = d.p.book.popup.rows(&menus).iter().position(|r| crate::spellbook::word(r.0).as_deref() == Some(words)).unwrap_or_else(|| panic!("{words}"));
            d.p.book.popup.list.sel = n as i32;
            press(d, key::CROSS);
        };
        // the server's answer to each toggle
        let answer = |d: &mut Desk| {
            for _ in 0..8 {
                let now = d.p.session.now();
                d.p.clear_bars_frame(now);
                let Some((index, slot)) = d.p.gem_asked_for_test() else { d.frames(1); continue };
                d.p.ability_slot(index, slot);
                d.frames(1);
            }
        };
        d.p.book.sel = d.p.book.rows.iter().position(|r| r.id == ids[0]).expect("in the list") as i32;
        press(&mut d, key::CROSS);
        choose(&mut d, "Move");
        assert_eq!((d.p.book.mode, d.p.book.slot), (2, 0));
        press(&mut d, key::DOWN);
        assert_eq!(d.p.book.slot, 1);
        press(&mut d, key::CROSS);
        answer(&mut d);
        let on = |d: &Desk, slot| d.p.gem_in_slot(slot).map(|a| a.id);
        assert_eq!((on(&d, 0), on(&d, 1), d.p.carried_gem()), (Some(ids[1]), Some(ids[0]), None), "changed places, pc {pc}");
        assert_eq!(d.p.mode, 5, "the book stays up");
        // No leaves the bar, Yes empties it
        for (word, left) in [("No", 2), ("Yes, clear bar 1", 0)] {
            press(&mut d, key::CROSS);
            choose(&mut d, "Clear a Bar");
            choose(&mut d, "Bar 1");
            choose(&mut d, word);
            answer(&mut d);
            assert_eq!(d.p.abilities.values().filter(|a| a.valid != 0).count(), left, "{word}, pc {pc}");
        }
    }
    crate::settings::testing::reset(false);
}

/// The book's menu and its two questions.
#[test]
#[ignore = "manual offline GPU fixture: requires local disc and output directory"]
fn offline_controller_menus_png() {
    let (mut lib, src, out) = offline_assets();
    for (ui, pc) in [("stone", true), ("default", false)] {
        for step in ["menu", "bars", "sure"] {
            crate::settings::testing::reset(false);
            crate::hudlayout::testing_reset();
            crate::settings::set_ui_mode(pc).unwrap();
            let mut p = build();
            p.keyboard = false;
            p.mode = 5;
            p.book.popup_for_test(&p.abilities, ["menu", "bars", "sure"].iter().position(|s| *s == step).unwrap());
            take(&mut lib, &src, &out, &format!("pad-{ui}-{step}"), 2500, p);
        }
    }
    crate::settings::testing::reset(false);
}

/// The memorize messages sent: (display index, slot).
fn sent_gems(d: &Desk) -> Vec<(u8, u8)> {
    d.p.session.record.iter().flatten().filter(|m| m.1[0] == 0x33).map(|m| (m.1[m.1.len() - 2], m.1[m.1.len() - 1])).collect()
}

/// Three rows shown and an ability on the fourth, by hand: locked, it goes on an empty slot
/// as a new one does; one in sight does not, and the chat says where it is.
#[test]
#[ignore = "manual offline GPU interaction test: requires local disc"]
fn locked_bars_take_one_off_a_hidden_row_by_hand() {
    use crate::floats::Act;
    let mut d = Desk::new();
    d.p.session.conn = fixture_play().session.conn;
    crate::settings::set_client(crate::settings::ClientOptions { pc_action_rows: 3, ..crate::settings::client() });
    d.p.floats.raise(Win::Abilities);
    d.p.floats.place(Win::Abilities);
    d.frames(3);
    let (id, from) = d.p.floats.hits.iter().find_map(|h| match h.act { Act::Ability(id) => Some((id, mid(h.rect))), _ => None }).unwrap();
    for a in d.p.abilities.values_mut().filter(|a| a.slot == 35 || (a.slot >= 20 && a.slot < 30)) {
        (a.valid, a.slot) = (0, -1);
    }
    let a = d.p.abilities.get_mut(&id).unwrap();
    (a.valid, a.slot) = (1, 35);
    let index = a.display_index;
    d.frames(2);
    let (empty, there) = (0..400).step_by(6).flat_map(|y| (0..640).step_by(6).map(move |x| [x as f32, 42.0 + y as f32])).find_map(|f| {
        let s = d.p.pc_gem_at(render::ui::window_from_frame(SIZE, f), SIZE).filter(|_| !d.p.floats.covers(f))?;
        (d.p.gem_in_slot(s).is_none() && d.p.macro_gems.get(s).is_none()).then_some((s, f))
    }).expect("an empty slot in sight");
    crate::settings::set_bars_locked(true).unwrap();
    d.p.session.record = Some(Vec::new());
    d.drag(from, there);
    assert_eq!(sent_gems(&d), [(index as u8, 35)], "off the row nobody sees first");
    d.p.ability_slot(index, 35);
    d.frames(2);
    assert_eq!(sent_gems(&d).last(), Some(&(index as u8, empty as u8)), "then on the slot");
    d.p.ability_slot(index, empty);
    d.frames(2);
    assert_eq!((d.p.gem_in_slot(empty).map(|a| a.id), d.p.carried_gem()), (Some(id), None));
    // now it is in sight: it stays
    d.p.session.record = Some(Vec::new());
    assert!(!d.p.bars_take(Some(id), 35) && sent_gems(&d).is_empty());
    crate::settings::testing::reset(false);
}

/// A right click on Stone's bars, by hand, turns an ability's auto and takes nothing off,
/// locked or not. One dragged well off the bars comes off them, a macro too; let go just
/// beside them it stays.
#[test]
#[ignore = "manual offline GPU interaction test: requires local disc"]
fn a_gem_comes_off_by_dragging_by_hand() {
    let mut d = Desk::new();
    d.p.session.conn = fixture_play().session.conn;
    d.frames(3);
    // as the window has a press on a gem, moved and let go
    let drag = |d: &mut Desk, from: [f32; 2], to: [f32; 2]| {
        let at = |k: f32| render::ui::window_from_frame(SIZE, [from[0] + (to[0] - from[0]) * k, from[1] + (to[1] - from[1]) * k]);
        let now = d.p.session.now();
        assert!(d.p.spell_gem_press(at(0.0), SIZE, now), "a gem at {from:?}");
        for k in 1..=6 {
            d.p.gem_pointer(Some(at(k as f32 / 6.0)), SIZE);
            d.frames(1);
        }
        assert!(d.p.spell_gem_release(at(1.0), SIZE, now + 100, None));
        d.frames(2);
    };
    let at = |d: &Desk, slot: i64| (0..448).step_by(3).flat_map(|y| (0..640).step_by(3).map(move |x| [x as f32, y as f32]))
        .find(|&f| d.p.pc_gem_at(render::ui::window_from_frame(SIZE, f), SIZE) == Some(slot) && !d.p.floats.covers(f));
    let gems: Vec<(i64, i64, [f32; 2])> = (0..40).filter_map(|s| Some((s, d.p.gem_in_slot(s)?.display_index, at(&d, s)?))).take(2).collect();
    assert_eq!(gems.len(), 2, "two spells in sight");
    d.p.session.record = Some(Vec::new());
    let on = crate::hudlayout::drawn(crate::hudlayout::Piece::SpellBars).unwrap();
    let (far, near) = ([320.0, 200.0], [gems[0].2[0], on[1] - 6.0]);
    for locked in [true, false] {
        crate::settings::set_bars_locked(locked).unwrap();
        let (auto, said) = (d.p.hud_menus.auto.clone(), d.p.chat_pending.len());
        d.click(gems[0].2, true);
        d.frames(2);
        assert!(sent_gems(&d).is_empty() && d.p.gem_in_slot(gems[0].0).is_some(), "locked {locked}: it stays");
        assert!(d.p.hud_menus.auto != auto || d.p.chat_pending.len() != said, "locked {locked}: its auto is asked about");
        if locked {
            drag(&mut d, gems[0].2, far);
            d.frames(2);
            assert!(sent_gems(&d).is_empty() && d.p.carried_gem().is_none(), "locked: it is not dragged");
        }
    }
    drag(&mut d, gems[0].2, near);
    d.frames(2);
    assert!(sent_gems(&d).is_empty() && d.p.gem_in_slot(gems[0].0).is_some() && d.p.carried_gem().is_none(), "beside the bars: back where it was");
    drag(&mut d, gems[0].2, far);
    assert_eq!(sent_gems(&d), [(gems[0].1 as u8, gems[0].0 as u8)]);
    d.p.ability_slot(gems[0].1, gems[0].0);
    d.frames(2);
    assert!(d.p.gem_in_slot(gems[0].0).is_none() && d.p.gem_in_slot(gems[1].0).is_some() && d.p.carried_gem().is_none(), "off, and the other stays");
    // a macro
    d.p.macro_gems.set(gems[0].0, crate::macrogems::Gem { name: "Hi".encode_utf16().collect(), line: "Hi".encode_utf16().collect() });
    d.frames(2);
    drag(&mut d, gems[0].2, near);
    assert!(d.p.macro_gems.get(gems[0].0).is_some() && d.p.macro_gems.held.is_none());
    drag(&mut d, gems[0].2, far);
    assert!(d.p.macro_gems.get(gems[0].0).is_none() && d.p.macro_gems.held.is_none());
    assert_eq!(sent_gems(&d).len(), 1);
    crate::settings::testing::reset(false);
}

/// The menu opened by hand has no line taken up: keys are the game's.
#[test]
#[ignore = "manual offline GPU interaction test: requires local disc"]
fn the_menu_opens_with_no_line_by_hand() {
    let mut d = Desk::new();
    for again in [false, true] {
        d.p.open_start_menu(true);
        d.frames(3);
        assert!(d.p.floats.is_open(Win::Options) && d.p.floats.settings.in_menu);
        assert!(!d.p.floats.typing(), "opened again {again}");
        let f = d.p.floats.hits.iter().find(|h| h.win == Some(Win::Options) && h.act == crate::floats::Act::Field).map(|h| mid(h.rect)).expect("the search");
        d.click(f, false);
        assert!(d.p.floats.typing());
        d.p.close_float(Win::Options);
        d.frames(2);
    }
    d.p.open_start_menu(true);
    d.frames(2);
    assert!(!d.p.floats.typing(), "the line it had when it was put away");
}

/// One line searches the settings, the game's menu and the keys, whichever tab is up;
/// a key found is changed there, and a tab pressed puts the search away.
#[test]
#[ignore = "manual offline GPU interaction test: requires local disc"]
fn one_search_goes_through_both_tabs_by_hand() {
    use crate::extras::field::Typed;
    use crate::floats::{Act, escape, settings::Do};
    let mut d = Desk::new();
    let tab_at = |d: &Desk, t: usize| d.p.floats.hits.iter().rev().find(|h| h.act == Act::Tab(t)).map(|h| mid(h.rect)).unwrap();
    let settings = |d: &Desk| d.p.floats.hits.iter().any(|h| matches!(h.act, Act::Set(Do::Step(..) | Do::Slide(..) | Do::Press(_))));
    // (the list down the left has rows of its own that do something)
    let menu = |d: &Desk| {
        let line = d.p.floats.hits.iter().find(|h| h.act == Act::Field).unwrap().rect[0];
        d.p.floats.hits.iter().any(|h| matches!(h.act, Act::Escape(escape::Do::Send(..))) && h.rect[0] >= line - 24.0)
    };
    let keys = |d: &Desk| d.p.floats.hits.iter().find_map(|h| match h.act {
        Act::Set(Do::Bind(row, 0)) => Some((row, mid(h.rect))),
        _ => None,
    });
    let look = |d: &mut Desk, words: &str| {
        d.p.floats.settings.field.text = words.into();
        d.p.floats.settings.top = 0;
        d.frames(2);
    };
    for tab in [0, 1] {
        d.p.open_options();
        d.frames(2);
        let at = tab_at(&d, tab);
        d.click(at, false);
        d.frames(2);
        assert!(d.p.floats.hits.iter().any(|h| h.act == Act::Field), "the line is up on tab {tab}");
        look(&mut d, "smooth health bars");
        assert!(settings(&d) && !menu(&d) && keys(&d).is_none(), "tab {tab}: {} {} {:?}", settings(&d), menu(&d), keys(&d));
        // "Show" holds it too: from the settings' tab the menu's Who is under those
        look(&mut d, "who");
        if tab == 0 {
            d.p.floats.settings.top = i32::MAX;
            d.frames(2);
            assert!(menu(&d) || keys(&d).is_some(), "the end of the list, tab {tab}");
            look(&mut d, "boot");
        }
        assert!(menu(&d), "tab {tab}");
        look(&mut d, "quick chat");
        let (row, at) = keys(&d).expect("the keys are found");
        d.click(at, false);
        d.frames(2);
        assert_eq!(d.p.options_wnd.waiting_pop(), Some((row, 0)), "waits for a key, tab {tab}");
        // a tab pressed: the search is gone, and so is the wait
        let at = tab_at(&d, tab);
        d.click(at, false);
        d.frames(2);
        assert!(!d.p.floats.settings.field.on() && d.p.options_wnd.waiting_pop().is_none(), "tab {tab}");
        assert_eq!(d.p.floats.settings.in_menu, tab == 1);
        d.key(Typed::Escape);
        d.frames(2);
    }
    crate::settings::testing::reset(false);
}

/// A pet pinned under the group's cards, and the button for the one targeted.
#[test]
#[ignore = "manual offline GPU fixture: requires local disc and output directory"]
fn offline_pins_png() {
    let (mut lib, src, out) = offline_assets();
    for (t, theme) in [("stone", crate::skin::stone::Theme::Stone), ("slate", crate::skin::stone::Theme::Slate)] {
        crate::settings::testing::reset(false);
        crate::settings::set_ui_mode(true).unwrap();
        crate::settings::set_client(crate::settings::client().stone_with(|s| s.theme = theme));
        let mut p = build();
        for (i, (id, name, hp)) in [(0x601u32, "Ghilan Noble", 200u8), (0x602, "Storm of Blades", 96)].into_iter().enumerate() {
            let c = net::entity::Creature { name: name.into(), p256: 3, level: 40, ..Default::default() };
            p.entities.slots[10 + i] = Some(net::entity::Entity { id, kind: net::entity::TYPE_CREATURE, p19: hp, creature: Some(c), ..Default::default() });
        }
        p.target = 0x601;
        p.pin_target();
        p.target = 0x602;
        take(&mut lib, &src, &out, &format!("pins-{t}"), 1200, p);
    }
    crate::settings::testing::reset(false);
}

/// How a chess table stands, as a server sends it.
fn chess_wire(t: &crate::chess::Table, open: bool) -> Vec<u8> {
    use crate::chess::Phase;
    fn text(b: &mut Vec<u8>, s: &str) {
        b.extend((s.len() as u32).to_le_bytes());
        b.extend(s.as_bytes());
    }
    let mut b = vec![1, 1, open as u8 | (t.rated as u8) << 1 | (t.check as u8) << 2 | (t.off as u8) << 3 | (t.held as u8) << 4];
    text(&mut b, &t.name);
    b.push(match t.phase {
        Phase::Free => 0,
        Phase::Waiting => 1,
        Phase::Playing => 2,
        Phase::Over => 3,
        Phase::Shut => 4,
    });
    b.push(if t.waiting { 3 } else { t.side.map_or(0, |s| s + 1) });
    for n in [t.most, t.bet, t.offer] {
        b.extend(n.to_le_bytes());
    }
    for s in &t.sides {
        text(&mut b, &s.name);
        b.extend(s.rating.to_le_bytes());
        b.extend(s.moved.to_le_bytes());
        b.extend(s.ms.to_le_bytes());
    }
    b.extend([t.turn, t.draw.map_or(0, |d| d + 1)]);
    b.extend(t.board);
    b.extend(t.last);
    b.extend(t.made.to_le_bytes());
    text(&mut b, &t.moves.join(" "));
    text(&mut b, &t.result);
    b.push(t.legal.len() as u8);
    b.extend(t.legal.iter().flatten());
    b
}

/// A board from a line of its ranks, the eighth first.
fn chess_board(s: &str) -> [u8; 64] {
    let mut b = [0; 64];
    for (r, rank) in s.split('/').enumerate() {
        let mut f = 0;
        for c in rank.chars() {
            match c.to_digit(10) {
                Some(n) => f += n as usize,
                None => {
                    let k = "pnbrqk".find(c.to_ascii_lowercase()).unwrap() as u8 + 1;
                    b[(7 - r) * 8 + f] = if c.is_uppercase() { k } else { k + 6 };
                    f += 1;
                }
            }
        }
    }
    b
}

/// A game some moves old, White's to play: the player White.
fn chess_game() -> crate::chess::Table {
    use crate::chess::{Phase, Side, Table};
    let sq = |s: &str| s.as_bytes()[0] - b'a' + 8 * (s.as_bytes()[1] - b'1');
    let to = |from: &str, all: &[&str]| all.iter().map(|t| [sq(from), sq(t), 0]).collect::<Vec<_>>();
    Table {
        name: "Chess Table One".into(),
        phase: Phase::Playing,
        side: Some(0),
        most: 100_000,
        bet: 25_000,
        sides: [Side { name: "Tarin".into(), rating: 1264, moved: 0, ms: 402_000 }, Side { name: "Vaelstor".into(), rating: 1318, moved: 0, ms: 371_000 }],
        board: chess_board("r1bq1rk1/ppp2ppp/2n2n2/3p4/1b1P4/2NBPN2/PP3PPP/R1BQK2R"),
        last: [sq("f8"), sq("b4")],
        made: 16,
        moves: "e4 e5 Nf3 Nc6 d4 exd4 c3 d5 exd5 Qxd5 cxd4 Nf6 Nc3 Qd8 Bd3 Bb4".split(' ').map(str::to_string).collect(),
        legal: [to("d3", &["c2", "b1", "e2", "f1", "e4", "f5", "g6", "h7", "c4", "b5", "a6"]), to("f3", &["e5", "g5", "d2", "h4", "g1"]), to("e1", &["g1", "e2", "f1", "d2"]), to("a2", &["a3", "a4"]), to("h2", &["h3", "h4"])].concat(),
        ..Table::default()
    }
}

/// The chess tables by hand: the board comes up as a window and play goes on; a piece is
/// clicked and then where it goes, or dragged there; a pawn is asked what it becomes; a
/// step back with Escape; resigning asks twice; the bet, the leaderboard, a game that goes
/// on with the window closed, and the page without the pop-ups.
#[test]
#[ignore = "manual offline GPU interaction test: requires local disc"]
fn chess_by_hand() {
    use crate::chess::{ChessUp, Does, Leader, Phase, Table, ask_close};
    use crate::floats::{Act, chess::Do};
    let mut d = Desk::new();
    let there = |d: &Desk, a: Do| d.p.floats.hits.iter().any(|h| h.win == Some(Win::Chess) && h.act == Act::Chess(a));
    let at = |d: &Desk, a: Do| -> [f32; 2] { mid(d.p.floats.hits.iter().rev().find(|h| h.win == Some(Win::Chess) && h.act == Act::Chess(a)).unwrap_or_else(|| panic!("{a:?} is not there")).rect) };
    let sent = |d: &Desk| d.p.session.record.as_deref().and_then(|r| r.last()).map(|(_, m)| m.clone());
    let count = |d: &Desk| d.p.session.record.as_deref().map_or(0, |r| r.len());
    let press = |d: &mut Desk, a: Do| {
        let p = at(d, a);
        d.click(p, false);
        d.frames(2);
    };
    d.p.session.conn = fixture_play().session.conn;
    d.p.session.record = Some(Vec::new());
    let game = chess_game();
    d.p.chess_data(&chess_wire(&game, true));
    d.frames(3);
    assert!(d.p.floats.is_open(Win::Chess) && d.p.mode == 0, "a window, and play goes on");
    // a click and a click: the bishop to h7
    press(&mut d, Do::Square(19));
    assert_eq!((d.p.chess.wnd.held(), count(&d)), (Some(19), 0));
    press(&mut d, Do::Square(55));
    assert_eq!(sent(&d), ChessUp::Move([19, 55, 0], 16).ask());
    d.p.chess_data(&chess_wire(&game, false));
    d.frames(2);
    // clicked again it is put down; a square it can not reach puts it down too
    press(&mut d, Do::Square(19));
    press(&mut d, Do::Square(19));
    assert_eq!((d.p.chess.wnd.held(), count(&d)), (None, 1));
    // dragged: the knight to e5, and one let go where it can not go
    let (from, to, no) = (at(&d, Do::Square(21)), at(&d, Do::Square(36)), at(&d, Do::Square(40)));
    d.drag(from, no);
    assert_eq!((d.p.chess.wnd.held(), count(&d)), (None, 1));
    d.drag(from, to);
    assert_eq!((sent(&d), count(&d)), (ChessUp::Move([21, 36, 0], 16).ask(), 2));
    d.p.chess_data(&chess_wire(&game, false));
    d.frames(2);
    // one picked up already is dragged as well
    press(&mut d, Do::Square(21));
    d.drag(from, to);
    assert_eq!(count(&d), 3);
    d.p.chess_data(&chess_wire(&game, false));
    d.frames(2);
    // Escape: the piece, then the window
    press(&mut d, Do::Square(19));
    assert!(d.p.floats_escape() && d.p.floats.is_open(Win::Chess) && d.p.chess.wnd.held().is_none());
    // resigning asks twice
    press(&mut d, Do::Deed(Does::Resign));
    assert_eq!(count(&d), 3);
    press(&mut d, Do::Deed(Does::Resign));
    assert_eq!(sent(&d), ChessUp::Resign.ask());
    // a pawn's last step
    let pawn = Table { board: chess_board("6k1/3P4/8/8/8/8/8/4K3"), legal: [5, 4, 3, 2].map(|k| [51, 59, k]).to_vec(), ..chess_game() };
    d.p.chess_data(&chess_wire(&pawn, false));
    d.frames(2);
    press(&mut d, Do::Square(51));
    press(&mut d, Do::Square(59));
    assert!(there(&d, Do::Become(5)) && !there(&d, Do::Square(51)) && count(&d) == 4);
    press(&mut d, Do::Become(2));
    assert_eq!(sent(&d), ChessUp::Move([51, 59, 2], 16).ask());
    // the window closed and the game going on: said, and the turn when it comes
    let theirs = Table { turn: 1, legal: Vec::new(), ..chess_game() };
    d.p.chess_data(&chess_wire(&theirs, false));
    d.frames(2);
    assert!(!there(&d, Do::Square(0)), "nothing to press on their turn");
    let last = |d: &Desk| d.p.chat.back().map_or(String::new(), |l| l.0.clone());
    assert!(d.p.floats_escape() && !d.p.floats.is_open(Win::Chess));
    d.frames(2);
    assert!(last(&d).starts_with("Chess: your game goes on") && count(&d) == 5, "its table is not let go of: {}", last(&d));
    d.p.chess_data(&chess_wire(&game, false));
    d.frames(2);
    assert!(last(&d) == "Chess: it's your move." && !d.p.floats.is_open(Win::Chess));
    d.p.chess_data(&chess_wire(&game, true));
    d.frames(2);
    assert!(d.p.floats.is_open(Win::Chess));
    // over: the bet by its steps, and the same again
    let over = Table { phase: Phase::Over, legal: Vec::new(), result: "Tarin wins by checkmate.".into(), bet: 0, ..chess_game() };
    d.p.chess_data(&chess_wire(&over, false));
    d.wait(700);
    d.now += 700;
    d.frames(2);
    for more in [true, true, true, false] {
        press(&mut d, Do::Bet(more));
    }
    press(&mut d, Do::Deed(Does::Sit));
    assert_eq!(sent(&d), ChessUp::Sit(250).ask());
    // the leaderboard, its list by the wheel, and back
    press(&mut d, Do::Deed(Does::Leaders));
    assert_eq!(sent(&d), ChessUp::Leaders.ask());
    let top = (0..40).map(|k| Leader { name: format!("Player {k}"), rating: 1600 - k, won: 9, lost: 3, drawn: 1 }).collect();
    d.p.chess.wnd.take_leaders(crate::chess::Leaders { games: 5, top, place: 0, mine: Leader { rating: 1200, ..Default::default() } });
    d.frames(2);
    let here = mid(d.p.floats.shown.iter().find(|s| s.win == Win::Chess).unwrap().rect);
    assert!(d.p.floats_wheel(here, -3.0, false) && d.p.floats.chess.top == 3);
    press(&mut d, Do::Back);
    assert!(there(&d, Do::Deed(Does::Leaders)) && d.p.floats.is_open(Win::Chess));
    // walked off from a table one has no part in: closed, and the server told
    d.walk(60.0);
    d.frames(2);
    assert!(!d.p.floats.is_open(Win::Chess));
    d.frames(2);
    assert_eq!(sent(&d), Some(ask_close("Chess Table One")));
    d.walk(-60.0);
    // the page, without the pop-ups
    crate::settings::set_client(crate::settings::client().stone_with(|s| s.popups = false));
    d.p.chess_data(&chess_wire(&game, true));
    d.frames(3);
    assert!(d.p.chess_owns() && !d.p.floats.is_open(Win::Chess));
    // and a page that was up as they are turned on
    crate::settings::set_client(crate::settings::client().stone_with(|s| s.popups = true));
    d.frames(3);
    assert!(!d.p.chess_owns() && d.p.floats.is_open(Win::Chess));
    crate::settings::testing::reset(false);
}

#[test]
#[ignore = "manual offline GPU fixture: requires local disc and output directory"]
fn offline_chess_png() {
    use crate::chess::{Leader, Leaders, Phase, Side, Table};
    let (mut lib, src, out) = offline_assets();
    crate::settings::testing::reset(false);
    crate::settings::set_ui_mode(true).unwrap();
    let kept = crate::settings::client();
    let base = |t: Table| {
        let mut p = build();
        p.floats.raise(Win::Chess);
        p.floats.place(Win::Chess);
        p.chess.wnd.take(t, 0);
        p
    };
    for (name, theme) in [("", kept.theme), ("-slate", crate::skin::stone::Theme::Slate)] {
        crate::settings::set_client(kept.stone_with(|s| s.theme = theme));
        let mut shot = |n: &str, p: Play| take(&mut lib, &src, &out, &format!("chess-{n}{name}"), 1500, p);
        shot("play", base(chess_game()));
        let mut p = base(chess_game());
        p.chess.wnd.press_at(19, &mut Vec::new());
        shot("held", p);
        shot("black", base(Table { side: Some(1), turn: 1, check: true, draw: Some(0), legal: Vec::new(), board: chess_board("r1b2rk1/ppp2ppB/2n2n2/6N1/1b1q4/2N5/PP3PPP/R1BQK2R"), last: [19, 55], made: 23, bet: 0, rated: false, ..chess_game() }));
        let mut p = base(Table { board: chess_board("6k1/3P4/8/8/8/5q2/8/4K3"), legal: [5, 4, 3, 2].map(|k| [51, 59, k]).to_vec(), sides: [Side { name: "Tarin".into(), rating: 1264, moved: 0, ms: 38_000 }, Side { name: "Vaelstor the Unyielding".into(), rating: 1318, moved: 0, ms: 371_000 }], ..chess_game() });
        p.chess.wnd.press_at(51, &mut Vec::new());
        p.chess.wnd.press_at(59, &mut Vec::new());
        shot("become", p);
        shot("over", base(Table { phase: Phase::Over, legal: Vec::new(), result: "Tarin wins by checkmate and takes 50,000 tunar.".into(), sides: [Side { name: "Tarin".into(), rating: 1281, moved: 17, ms: 122_000 }, Side { name: "Vaelstor".into(), rating: 1301, moved: -17, ms: 71_000 }], ..chess_game() }));
        let start = Table { board: chess_board("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR"), last: [255; 2], made: 0, moves: Vec::new(), legal: Vec::new(), ..chess_game() };
        shot("free", base(Table { phase: Phase::Free, side: None, ..start.clone() }));
        shot("theirs", base(Table { phase: Phase::Waiting, side: None, sides: [Side { name: "Vaelstor".into(), rating: 1318, ..Default::default() }, Side::default()], ..start.clone() }));
        shot("mine", base(Table { phase: Phase::Waiting, side: None, waiting: true, ..start }));
        let mut p = base(chess_game());
        let names = ["Vaelstor", "Isolde", "Edrulian", "Mirelda", "Tarin", "Aelwyn", "Brogan", "Cythera", "Dorn", "Elspeth", "Faldor", "Gwynna", "Hask", "Ilmar", "Jorah", "Kessa"];
        let top = names.iter().enumerate().map(|(k, n)| Leader { name: n.to_string(), rating: 1622 - 23 * k as u16, won: 41 - 2 * k as u16, lost: 9 + k as u16, drawn: k as u16 % 4 }).collect::<Vec<_>>();
        p.chess.wnd.show_leaders(Some(Leaders { games: 5, mine: top[4].clone(), top, place: 5 }));
        shot("leaders", p);
        let mut p = base(chess_game());
        p.floats.places.insert(Win::Chess, crate::floats::Place { at: [0.5, 0.2], percent: 70, size: None });
        shot("small", p);
    }
    crate::settings::testing::reset(false);
}

/// Crafting: what the player carries, knows and has learned. (name, trade, level, its place
/// among the trade's materials, rarity, where it is worn, what it takes, what it gives)
type Made = (&'static str, u8, u8, u8, u8, &'static [(&'static str, u16)], &'static [(i32, i32)]);
const MADE: [Made; 24] = [
    ("bronze ruby ring", 3, 3, 1, 2, &[("Bronze Bar", 1), ("Ring Wax Mold", 1), ("Ruby", 1)], &[(0, 5), (8, 20)]),
    ("bronze jade earring", 3, 3, 1, 1, &[("Bronze Bar", 1), ("Earring Wax Mold", 1), ("Jade", 1)], &[(4, 4)]),
    ("iron ring", 3, 2, 0, 0, &[("Iron Bar", 1), ("Ring Wax Mold", 1)], &[(14, 4)]),
    ("glass trinket", 3, 1, 10, 0, &[("Glass Shard", 2)], &[]),
    ("steel opal necklace", 3, 5, 2, 2, &[("Steel Bar", 1), ("Necklace Wax Mold", 1), ("Opal", 1)], &[(5, 9), (10, 40)]),
    ("heartsblood steel breastplate", 1, 5, 4, 3, &[("Steel Ore", 1), ("Plate Breastplate Mold", 1), ("Heartsblood Alloy", 1)], &[(14, 118), (1, 12), (8, 60), (27, 8), (12, 2)]),
    ("lazulite steel helm", 1, 5, 4, 1, &[("Steel Ore", 1), ("Plate Helm Mold", 1), ("Lazulite", 1)], &[(14, 61), (4, 7), (24, 5)]),
    ("steel gauntlets", 1, 5, 4, 0, &[("Steel Ore", 1), ("Plate Gauntlets Mold", 1)], &[(14, 55)]),
    ("steel greaves", 1, 5, 4, 0, &[("Steel Ore", 2), ("Plate Greaves Mold", 1)], &[(14, 80)]),
    ("steel banded boots", 1, 5, 4, 0, &[("Steel Ore", 1), ("Plate Boots Mold", 1)], &[(14, 50)]),
    ("zoisite brass chain coif", 1, 4, 3, 0, &[("Brass Ore", 1), ("Chain Coif Mold", 1), ("Zoisite", 1)], &[(14, 40), (2, 4)]),
    ("brass heater shield", 1, 4, 3, 0, &[("Brass Ore", 1), ("Heater Shield Mold", 1)], &[(14, 68)]),
    ("brass chain tunic", 1, 4, 3, 0, &[("Brass Ore", 1), ("Chain Tunic Mold", 1)], &[(14, 72)]),
    ("bronze chain gloves", 1, 3, 2, 0, &[("Bronze Ore", 1), ("Chain Gloves Mold", 1)], &[(14, 30)]),
    ("crude iron chain bracers", 1, 1, 0, 0, &[("Crude Iron Ore", 1), ("Chain Bracers Mold", 1)], &[(14, 10)]),
    ("nephrite combine steel breastplate", 1, 6, 5, 2, &[("Combine Steel Ore", 1), ("Plate Breastplate Mold", 1), ("Nephrite", 1)], &[(14, 140), (0, 14)]),
    ("fiery steel long sword", 0, 5, 4, 2, &[("Steel Ore", 1), ("Long Sword Mold", 1), ("Fire Crystal", 1)], &[(0, 6)]),
    ("steel battle axe", 0, 5, 4, 0, &[("Steel Ore", 2), ("Battle Axe Mold", 1)], &[]),
    ("iron dagger", 0, 2, 1, 0, &[("Iron Ore", 1), ("Dagger Mold", 1)], &[]),
    ("dull knife", 0, 1, 10, 0, &[("Crude Iron Ore", 1)], &[]),
    ("Wool Cap", 2, 3, 2, 0, &[("Wool", 1), ("Cap Pattern", 1)], &[(14, 12)]),
    ("Hemp Robe", 2, 5, 4, 1, &[("Hemp", 2), ("Robe Pattern", 1), ("Silver Thread", 1)], &[(5, 6), (10, 30)]),
    ("Hide Boots", 2, 6, 5, 0, &[("Hide", 1), ("Boots Pattern", 1)], &[(14, 33)]),
    ("Patchwork Cap", 2, 1, 18, 0, &[("Cloth Scrap", 2)], &[(14, 3)]),
];

fn utf16(s: &str) -> Vec<u16> {
    s.encode_utf16().collect()
}

fn made_detail(m: &Made, tool: bool) -> crate::craft::Detail {
    crate::craft::Detail {
        name: utf16(m.0),
        level: (5 * m.2).saturating_sub(2).max(1),
        rarity: m.4,
        count: 1,
        desc: if m.4 == 3 { utf16("Steel worked with heartsblood. It closes its wearer's wounds.") } else { Vec::new() },
        stats: m.6.to_vec(),
        ingredients: m.5.iter().map(|i| (utf16(i.0), i.1)).collect(),
        tools: vec![(utf16("Armor Crafting tool, tier 5"), u8::from(tool))],
        ..Default::default()
    }
}

/// What is carried to craft with, and the levels of it.
fn crafter(p: &mut Play) {
    let mut all: Vec<net::dump::NetItem> = [("Steel Ore", 14), ("Plate Breastplate Mold", 2), ("Heartsblood Alloy", 1), ("Lazulite", 3), ("Plate Helm Mold", 6), ("Plate Gauntlets Mold", 9), ("Plate Boots Mold", 3), ("Brass Ore", 5), ("Chain Tunic Mold", 4), ("Bronze Bar", 7), ("Ring Wax Mold", 12), ("Ruby", 2), ("Jade", 1), ("Iron Bar", 20), ("Zoisite", 2), ("Crude Iron Ore", 3), ("Wool", 8)]
        .into_iter().enumerate().map(|(k, (n, q))| {
            let mut it = net::dump::NetItem { inv_index: 500 + k as u32, ..thing(n, 40, -1, q, 1, crate::extras::database::art(n, "", -1, 0)) };
            (it.item.id, it.item.p54, it.item.max_hp) = (9000 + k as i64, 1, 0);
            it
        }).collect();
    for (k, (name, wear, worn, hp)) in [("Adept Armorsmith Hammer", 23, true, 64), ("Apprentice Jeweler's Kit", 25, false, 90), ("Adept Weaponsmith Hammer", 22, false, 100)].into_iter().enumerate() {
        let mut it = net::dump::NetItem { inv_index: 600 + k as u32, equip_slot: if worn { 19 } else { -1 }, cur_hp: hp, ..thing(name, 200, wear, 1, 20, if wear == 25 { 1270831960 } else { -133430711 }) };
        (it.item.id, it.quantity) = (9100 + k as i64, 1);
        all.push(it);
    }
    p.dump.inventory.items.retain(|i| i.equip_slot == -1);
    p.dump.inventory.items.truncate(5);
    p.dump.inventory.items.extend(all);
    let mut kept = thing("Steel Ore", 40, -1, 30, 1, 1577500738);
    kept.inv_index = 900;
    p.dump.bank.items.items = vec![kept];
    p.dump.player.level = 30;
    p.craft.slots = [[99, 2, 1, 98], [99, 5, 6, 98], [99, 3, 0, 98], [99, 3, 4, 98], [99, 99, 99, 98], [99, 99, 99, 98]].map(net::dump::CraftSlot);
}

/// A trade's book as the server sends it.
fn book_wire(skill: u8) -> Vec<u8> {
    let mut w = net::stream::Writer::default();
    let all: Vec<(usize, &Made)> = MADE.iter().enumerate().filter(|m| m.1.1 == skill).collect();
    w.u8(15).u32(0).u32(all.len() as u32);
    for (n, (i, m)) in all.into_iter().enumerate() {
        w.signed(0).signed(n as i64).signed(i as i64 + 1).u8(m.2).u8(m.1).u8(m.3).u8(m.4).wide(m.0);
    }
    w.data
}

fn detail_wire(id: i32, tool: bool) -> Vec<u8> {
    let d = made_detail(&MADE[id as usize - 1], tool);
    let text = |v: &[u16]| String::from_utf16_lossy(v);
    let mut w = net::stream::Writer::default();
    w.u8(16).u32(0).signed(i64::from(id)).signed(-1).signed(-1).u8(1).u8(1).u8(0).u8(d.rarity);
    w.data.extend(d.count.to_le_bytes());
    w.u8(d.level).wide(&text(&d.name)).wide(&text(&d.desc)).signed(d.stats.len() as i64);
    for (a, b) in &d.stats {
        w.signed(i64::from(*a)).signed(i64::from(*b));
    }
    w.signed(d.ingredients.len() as i64);
    for (n, q) in &d.ingredients {
        w.wide(&text(n));
        w.data.extend(q.to_le_bytes());
    }
    w.signed(1).wide(&text(&d.tools[0].0)).u8(d.tools[0].1);
    w.data
}

fn words32(sub: u8, v: &[u32]) -> Vec<u8> {
    std::iter::once(sub).chain(v.iter().flat_map(|n| n.to_le_bytes())).collect()
}

/// The crafting window by hand, the server played: the books and what each recipe takes
/// asked for one at a time, the one chosen first; the filters, the search and the order;
/// several made one after another, a failure, a refusal and its reason, one stopped; the
/// experiment clicked and dragged together, a find kept, what made nothing remembered; and
/// the game's own page without the pop-ups.
#[test]
#[ignore = "manual offline GPU interaction test: requires local disc"]
fn crafting_by_hand() {
    use crate::floats::{Act, craft::{Asked, Do, Pick}};
    let mut d = Desk::new();
    crafter(&mut d.p);
    d.p.session.conn = fixture_play().session.conn;
    d.p.session.record = Some(Vec::new());
    let at = |d: &Desk, a: Act| -> [f32; 2] { mid(d.p.floats.hits.iter().rev().find(|h| h.act == a).unwrap_or_else(|| panic!("{a:?} is not there")).rect) };
    let there = |d: &Desk, a: Do| d.p.floats.hits.iter().any(|h| h.act == Act::Craft(a));
    let press = |d: &mut Desk, a: Do| {
        let p = at(d, Act::Craft(a));
        d.click(p, false);
        d.frames(2);
    };
    let sent = |d: &Desk| d.p.session.record.as_deref().and_then(|r| r.last()).map_or(Vec::new(), |(_, m)| m.clone());
    let count = |d: &Desk| d.p.session.record.as_deref().map_or(0, |r| r.len());
    let hear = |d: &mut Desk, m: &[u8]| {
        let words = d.p.words.clone().unwrap_or_default();
        let out = d.p.craft.recv(m, crate::craft::Modes { recipe: true, experiment: true }, &words, 3);
        let out = d.p.craft_answer(m, out);
        d.p.craft_outs.extend(out);
    };
    // the server, until there is nothing more asked for
    let serve = |d: &mut Desk| {
        for _ in 0..200 {
            match d.p.floats.craft.asked {
                Some(Asked::Book(s)) => hear(d, &book_wire(s as u8)),
                Some(Asked::Detail(id)) => hear(d, &detail_wire(id, true)),
                _ => return,
            }
            d.frames(1);
        }
        panic!("it never has enough");
    };
    let names = |d: &Desk| d.p.floats.craft.shown.iter().map(|&i| d.p.floats.craft.all[i].name.clone()).collect::<Vec<_>>();
    let id = |n: &str| MADE.iter().position(|m| m.0 == n).unwrap() as i32 + 1;
    // ---- its icon; the books
    let icon = mid(d.p.hud.as_ref().unwrap().2.icon_at(crate::iconbar::Icon::Craft).unwrap());
    d.click(icon, false);
    d.frames(2);
    assert!(d.p.floats.is_open(Win::Craft) && d.p.mode == 0);
    assert_eq!(sent(&d), [0x01, 0x11, 6, 0, 0, 0, 0, 3, 0, 0, 0], "the jewelry book first, as the menu has them");
    let n = count(&d);
    d.frames(5);
    assert_eq!(count(&d), n, "one thing at a time");
    hear(&mut d, &book_wire(3));
    d.frames(1);
    assert_eq!(d.p.floats.craft.asked, Some(Asked::Book(1)));
    serve(&mut d);
    let c = &d.p.floats.craft;
    assert!(c.all.len() == MADE.len() && c.known.len() == MADE.len() && c.none.is_empty(), "{} {}", c.all.len(), c.known.len());
    let of = |d: &Desk, n: &str| d.p.floats.craft.all.iter().find(|e| e.name == n).unwrap().can;
    assert_eq!((of(&d, "steel gauntlets"), of(&d, "heartsblood steel breastplate"), of(&d, "Wool Cap")), (Some(9), Some(1), Some(0)));
    // ---- narrowed: a tick, a trade, a list, the search, and all of it again
    press(&mut d, Do::Only(0));
    assert!(names(&d).len() == 8 && !names(&d).contains(&"Wool Cap".to_string()), "{:?}", names(&d));
    let tab = at(&d, Act::Tab(2));
    d.click(tab, false);
    d.frames(2);
    assert!(names(&d).len() == 5 && names(&d).iter().all(|n| MADE.iter().any(|m| m.0 == n && m.1 == 1)), "{:?}", names(&d));
    press(&mut d, Do::Open(Pick::Rarity));
    press(&mut d, Do::Choose(Pick::Rarity, 1));
    assert_eq!(names(&d), ["lazulite steel helm"]);
    press(&mut d, Do::Reset);
    assert_eq!(names(&d).len(), 11);
    let line = at(&d, Act::Field);
    d.click(line, false);
    d.typed("gaunt");
    assert_eq!(names(&d), ["steel gauntlets"]);
    d.key(crate::extras::field::Typed::Enter);
    press(&mut d, Do::One(id("steel gauntlets")));
    // ---- three made, one of them at the second try, a second apart
    press(&mut d, Do::Step(1));
    press(&mut d, Do::Step(1));
    press(&mut d, Do::Make);
    let want = id("steel gauntlets") as u8;
    assert_eq!(sent(&d), [0x01, 0x11, 2, 0, 0, 0, 0, want, 0, 0, 0, 0, 0, 0, 0]);
    let made = |d: &mut Desk, xp: u32| {
        let mut m = words32(9, &[0, 0, 1, 5, 6, 98, xp, 0, 0]);
        let mut w = net::stream::Writer::default();
        w.wide("steel gauntlets");
        m.extend(w.data);
        hear(d, &m);
        for n in ["Steel Ore", "Plate Gauntlets Mold"] {
            d.p.dump.inventory.items.iter_mut().find(|i| i.item.name == n).unwrap().quantity -= 1;
        }
    };
    let n = count(&d);
    made(&mut d, 40);
    d.frames(3);
    assert_eq!(count(&d), n, "not within the second");
    d.wait(1100);
    assert_eq!(count(&d), n + 1);
    hear(&mut d, &words32(10, &[0, 0]));
    d.wait(1100);
    assert_eq!(count(&d), n + 2);
    made(&mut d, 40);
    d.wait(1100);
    // too soon for the server: asked again, and not counted
    hear(&mut d, &words32(5, &[0]));
    d.wait(500);
    assert_eq!(count(&d), n + 4);
    made(&mut d, 40);
    d.frames(2);
    let c = &d.p.floats.craft;
    assert!(c.run.is_none() && c.note.0 == "Made 3 of 3. 1 failed. +120 XP.", "{:?}", c.note);
    assert_eq!(of(&d, "steel gauntlets"), Some(6));
    // ---- all of them, stopped; then refused, and why
    press(&mut d, Do::MakeAll);
    assert_eq!(d.p.floats.craft.run.as_ref().map(|r| r.of), Some(6));
    press(&mut d, Do::Stop);
    assert!(d.p.floats.craft.run.is_none() && there(&d, Do::Make));
    made(&mut d, 40);
    d.wait(1100);
    press(&mut d, Do::Make);
    hear(&mut d, &[3]);
    d.p.add_chat("You have no room for it.".into(), [1.0, 63.0 / 255.0, 63.0 / 255.0, 1.0]);
    d.frames(2);
    assert_eq!(d.p.floats.craft.note.0, "You have no room for it.");
    // ---- another trade's tool is in the bags: said, and put on
    press(&mut d, Do::Reset);
    let tab = at(&d, Act::Tab(1));
    d.click(tab, false);
    d.frames(2);
    press(&mut d, Do::One(id("bronze ruby ring")));
    serve(&mut d);
    assert!(!there(&d, Do::Make) && there(&d, Do::Tool));
    let n = count(&d);
    press(&mut d, Do::Tool);
    assert_eq!(count(&d), n + 1, "the tool is put on");
    // ---- the book's own order, dragged
    press(&mut d, Do::Open(Pick::Sort));
    press(&mut d, Do::Choose(Pick::Sort, 6));
    let first = names(&d);
    let (a, b) = (at(&d, Act::Craft(Do::One(id("bronze ruby ring")))), at(&d, Act::Craft(Do::One(id("iron ring")))));
    d.drag(a, b);
    assert_eq!(sent(&d)[..3], [0x01, 0x11, 3]);
    hear(&mut d, &words32(8, &[0, id("bronze ruby ring") as u32, id("iron ring") as u32]));
    d.frames(2);
    assert_eq!(names(&d)[..3], [first[1].clone(), first[2].clone(), first[0].clone()]);
    // one of them out of the book: asked first
    press(&mut d, Do::One(id("glass trinket")));
    let here = d.p.floats.shown.iter().find(|s| s.win == Win::Craft).unwrap().rect;
    d.point([here[2] - 60.0, (here[1] + here[3]) / 2.0]);
    d.p.floats_wheel([here[2] - 60.0, (here[1] + here[3]) / 2.0], -9.0, false);
    d.frames(2);
    press(&mut d, Do::Remove);
    let yes = at(&d, Act::Answer(0));
    d.click(yes, false);
    d.frames(2);
    assert_eq!(sent(&d)[2], 1);
    hear(&mut d, &words32(2, &[id("glass trinket") as u32, 0]));
    d.frames(2);
    assert!(!names(&d).contains(&"glass trinket".to_string()));
    // ---- the experiment
    let tab = at(&d, Act::Tab(5));
    d.click(tab, false);
    d.frames(2);
    let inv = |d: &Desk, n: &str| d.p.dump.inventory.items.iter().find(|i| i.item.name == n).unwrap().inv_index;
    let (ore, mold) = (inv(&d, "Steel Ore"), inv(&d, "Plate Helm Mold"));
    press(&mut d, Do::Put(ore));
    let from = at(&d, Act::Craft(Do::Put(mold)));
    let to = at(&d, Act::Craft(Do::Out(0)));
    d.drag(from, [to[0] + 60.0, to[1]]);
    assert_eq!(d.p.floats.craft.parts.iter().map(|p| p.name.as_str()).collect::<Vec<_>>(), ["Steel Ore", "Plate Helm Mold"]);
    press(&mut d, Do::Mix);
    let m = sent(&d);
    assert_eq!((m[2], m[7]), (4, 4), "two things, zigzag");
    // a find: kept, and the books read again
    let mut m = vec![12u8, 7];
    for v in [0u32, 0, 1, 5, 7, 98, 90, 0, 77, 2, 9000, 1, 9004, 1] {
        m.extend(v.to_le_bytes());
    }
    hear(&mut d, &m);
    d.frames(2);
    assert!(d.p.floats.ask.is_some() && d.p.floats.craft.parts.is_empty() && d.p.floats.craft.tried.len() == 1);
    let yes = at(&d, Act::Answer(0));
    d.click(yes, false);
    d.frames(2);
    assert_eq!(sent(&d)[2..11], [5, 0, 0, 0, 0, 77, 0, 0, 0]);
    hear(&mut d, &words32(1, &[0]));
    d.frames(2);
    assert!(matches!(d.p.floats.craft.asked, Some(Asked::Book(_))), "read again");
    serve(&mut d);
    // nothing: remembered, once no reason has come
    press(&mut d, Do::Again);
    assert_eq!(d.p.floats.craft.parts.len(), 2);
    press(&mut d, Do::Mix);
    hear(&mut d, &[12, 2, 0, 0, 0, 0]);
    d.frames(2);
    assert!(d.p.floats.craft.barren.is_empty());
    d.wait(1600);
    assert!(d.p.floats.craft.barren.contains("plate helm mold|steel ore"));
    // for want of a tool: not that it makes nothing
    press(&mut d, Do::Out(1));
    press(&mut d, Do::Mix);
    hear(&mut d, &[12, 2, 0, 0, 0, 0]);
    d.p.add_chat("You need your Armor Crafting tool equipped.".into(), [1.0, 63.0 / 255.0, 63.0 / 255.0, 1.0]);
    d.wait(1600);
    assert_eq!(d.p.floats.craft.barren.len(), 1);
    // ---- put away with some still to make: said
    d.p.floats.craft.run = Some(crate::floats::craft::Run { of: 9, made: 4, due: i64::MAX, ..Default::default() });
    d.p.close_float(Win::Craft);
    assert!(d.p.chat.back().unwrap().0.starts_with("Crafting stopped. Made 4 of 9."), "{:?}", d.p.chat.back());
    // ---- the menu's own entries, and the game's page without the pop-ups
    d.p.start_actions(vec![(0xA702_0000, 0)]);
    d.frames(2);
    assert!(d.p.floats.is_open(Win::Craft) && d.p.floats.craft.experiment() && d.p.mode == 0);
    d.p.start_actions(vec![(0xA701_0000, 2)]);
    d.frames(2);
    assert_eq!(d.p.floats.craft.trade(), Some(2));
    d.p.close_float(Win::Craft);
    d.p.craft.pending = 0;
    crate::settings::set_client(crate::settings::client().stone_with(|s| s.popups = false));
    d.p.start_actions(vec![(0xA701_0000, 2)]);
    d.frames(2);
    assert!(d.p.mode == 6 && !d.p.floats.is_open(Win::Craft));
    crate::settings::testing::reset(false);
}

#[test]
#[ignore = "manual offline GPU fixture: requires local disc and output directory"]
fn offline_crafting_png() {
    use crate::craft::Recipe;
    use crate::floats::craft::{Known, Part, Pick, Run, Tone, Tried};
    let (mut lib, src, out) = offline_assets();
    crate::settings::testing::reset(false);
    crate::settings::set_ui_mode(true).unwrap();
    let kept = crate::settings::client();
    let base = || {
        let mut p = build();
        crafter(&mut p);
        p.floats.raise(Win::Craft);
        p.floats.place(Win::Craft);
        let (sid, name) = (p.player.server_id, p.dump.player.name.clone());
        let c = &mut p.floats.craft;
        c.character(sid, &name);
        for s in 0..4u8 {
            c.books[s as usize] = Some(MADE.iter().enumerate().filter(|m| m.1.1 == s).map(|(i, m)| Recipe { order: i as i32, id: i as i32 + 1, level: m.2, skill: m.1, comp: m.3, difficulty: m.4, name: utf16(m.0), ..Default::default() }).collect());
        }
        for (i, m) in MADE.iter().enumerate() {
            c.known.insert(i as i32 + 1, Known { detail: made_detail(m, true), tool: if m.1 == 1 { 600 } else { 0 } });
        }
        c.liked.extend([7, 8]);
        p
    };
    let id = |n: &str| MADE.iter().position(|m| m.0 == n).unwrap() as i32 + 1;
    for (name, theme) in [("", kept.theme), ("-slate", crate::skin::stone::Theme::Slate)] {
        crate::settings::set_client(kept.stone_with(|s| s.theme = theme));
        let mut shot = |n: &str, p: Play| take(&mut lib, &src, &out, &format!("craft-{n}{name}"), 1500, p);
        let mut p = base();
        p.floats.craft.chosen = Some(id("heartsblood steel breastplate"));
        shot("all", p);
        let mut p = base();
        p.floats.craft.show(1);
        p.floats.craft.progress[1] = Some(([5, 6], [310, 500]));
        p.floats.craft.chosen = Some(id("steel gauntlets"));
        p.floats.craft.run = Some(Run { id: 8, name: "steel gauntlets".into(), of: 9, made: 4, failed: 1, xp: 160, due: i64::MAX });
        p.floats.craft.say("You have created \"steel gauntlets.\" You receive 40 XP in Armor Crafting.", Tone::Good);
        shot("run", p);
        let mut p = base();
        p.floats.craft.chosen = Some(id("bronze ruby ring"));
        p.floats.craft.only[0] = true;
        p.floats.craft.open = Some(Pick::Material);
        shot("filters", p);
        let mut p = base();
        p.floats.craft.show(3);
        p.floats.craft.chosen = Some(id("bronze ruby ring"));
        p.extras.float_at = Some([425.0, 185.0]);
        shot("tool", p);
        let mut p = base();
        p.floats.craft.show_experiment();
        p.floats.craft.parts = [("Steel Ore", 9000), ("Plate Breastplate Mold", 9001), ("Heartsblood Alloy", 9002)].map(|(n, i)| Part { id: i, name: n.into(), icon: crate::extras::database::art(n, "", -1, 0) }).to_vec();
        p.floats.craft.last = p.floats.craft.parts.clone();
        p.floats.craft.tried = vec![Tried { what: vec!["Steel Ore".into(), "Plate Helm Mold".into()], came: "steel helm".into(), tone: Tone::Good }, Tried { what: vec!["Steel Ore".into(), "Ruby".into()], came: "Nothing".into(), tone: Tone::Plain }];
        shot("mix", p);
        let mut p = base();
        p.floats.craft.books = Default::default();
        p.floats.places.insert(Win::Craft, crate::floats::Place { at: [0.5, 0.4], percent: 100, size: Some(Win::Craft.least()) });
        shot("empty", p);
        let mut p = base();
        p.floats.craft.chosen = Some(id("lazulite steel helm"));
        p.floats.places.insert(Win::Craft, crate::floats::Place { at: [0.5, 0.4], percent: 100, size: Some(Win::Craft.least()) });
        shot("small", p);
    }
    crate::settings::testing::reset(false);
}

/// What the official update of 2026-12-31 put in Settings, for the eye: the Original look
/// and Item Art.
#[test]
#[ignore = "manual offline GPU fixture: requires local disc and output directory"]
fn offline_official_1231_png() {
    let (mut lib, src, out) = offline_assets();
    crate::settings::testing::reset(false);
    crate::settings::set_ui_mode(true).unwrap();
    let kept = crate::settings::client();
    let groups = crate::options::groups();
    for (name, theme) in [("", kept.theme), ("-slate", crate::skin::stone::Theme::Slate)] {
        crate::settings::set_client(kept.stone_with(|s| s.theme = theme));
        for (n, item) in [("original", 595), ("item-art", 570)] {
            let mut p = build();
            up(&mut p, &Win::Options);
            p.floats.settings.choose(groups.iter().position(|g| g.0 == "Graphics").unwrap());
            p.floats.settings.look = Some(item);
            take(&mut lib, &src, &out, &format!("1231-{n}{name}"), 1500, p);
        }
    }
    crate::settings::testing::reset(false);
}
