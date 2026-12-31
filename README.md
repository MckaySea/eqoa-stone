# EQOA Stone UI

*EverQuest Online Adventures* on your PC, with an interface in carved stone: windows you can move,
one search for every item, spell and quest, drops with their chances, a proper auction house, and more.

**[Download the launcher](https://github.com/MckaySea/eqoa-stone/releases/latest/download/EQOA-Stone-UI-Launcher.exe)**
and run it. It gets the game, keeps it up to date and starts it. There is nothing to install.

You need your own *Frontiers* disc image (SLUS-20744) and an account on a server. Nothing of the
game is in here.

Windows may say it does not know the launcher, as it is not signed: More info, then Run anyway.

[What is new, and all versions](https://github.com/MckaySea/eqoa-stone/releases)

## Build it yourself

All of the source is here, the launcher's too (`stone/launcher`). On Windows, with
[Git](https://git-scm.com) and [Rust](https://rustup.rs):

```
git clone https://github.com/MckaySea/eqoa-stone.git
cd eqoa-stone
powershell -ExecutionPolicy Bypass -File stone\build.ps1
```

It builds and tests the game and the launcher, and puts them in `target\release-files`. The
releases are made on GitHub with the same script. For the game alone: `cargo run --release -p eqoa`.

---

This is a changed version of the [EQOA client](https://github.com/DabDavis/eqoa-rust-client-vanilla)
by DabDavis and contributors. Please report problems with
the interface or the launcher here, not to them. Free software under the
[AGPL 3.0 or later](LICENSE). Items, spells and quests are from
[EQOA-Data](https://github.com/Jadiction/EQOA-Data) by Jadiction and contributors, and what each kind
of loot holds and what shops pay from the open database of [eqoa-server](https://github.com/DabDavis/eqoa-server). Not connected with
the game's owners.
