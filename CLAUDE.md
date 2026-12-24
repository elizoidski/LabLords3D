# Lab Lords 3D

Lab Lords 3D, version 3 (The Living World), in Rust. Read `HANDOFF.md` first: what changed from v9, how to build and
test, known issues and next ideas. `README.md` is the player manual and feature list.

- Build and run: `cargo run --release` from this folder.
- Keep the game's rules, prices and AI as they are unless the owner asks for a gameplay change.
- It only borrows the blocky toy style. No Roblox names, logos or assets, and it does not run in Roblox.
- After any change run `LL_TEST=20` and one `LL_FUZZ` run (see `HANDOFF.md`). This is not a git repo: start one, or
  keep a copy, before big edits.
