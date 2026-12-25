# The Stone UI

This repository is the official EQOA client with the Stone UI on top. The Stone UI wins
wherever the two meet. The official client's own guide is the CLAUDE.md at the root: its
fidelity rules hold here too. Its "Releases" part does not: here nothing goes out by a push.

## Where things go

- New UI code goes in files of its own: `crates/eqoa/src/floats` (windows), `skin` (the look),
  `extras` (searches, notices), `stone` (what it adds to an official file `x.rs` is `stone/x.rs`).
- An official file gets a hook only: a line or two that calls into those. The fewer and the
  shorter, the fewer updates need a hand. Never reformat or tidy an official file.
- A new setting changes no official file: its field, default, line in `save` and `read` are in
  `stone/settings.rs` (`StoneOptions`), its row, name and value in `stone/options.rs`.
- The PC interface shows none of the official client's new settings rows until their number is in
  `stone/official-rows.txt`. After an update, `target/official-rows-new.txt` (the tests write it)
  has the ones left out. Tell the owner of them.
- What is new for players: a section on top of `stone/NOTES.md`, in their words, with each change.

## An official update

`python stone/take-official.py upstream/master`, then read `target/official-update.md`: every spot
where their code was not taken. A fix of theirs in there is worked into the Stone UI's lines by hand.
`stone/official.txt` says which official commit is underneath. Never push to the official repository.

## Building and publishing

- `stone\build.ps1` builds, tests and packs it all in `target\release-files`, as GitHub does.
- Only the Publish button (`.github/workflows/publish.yml`) makes a release. Ask the owner first.
- The launcher is `stone/launcher`. Raise its version in its Cargo.toml when it changes, or players'
  launchers do not take the new one. Its file name never changes: the website links to it.
- `cargo run --release --example pictures -- <folder>` there draws every stage of its window.

## Never in here

Game data, a disc image, decrypted modules, `account*.opt`, real players' or characters' names,
an email address, or anything from the owner's private client.
