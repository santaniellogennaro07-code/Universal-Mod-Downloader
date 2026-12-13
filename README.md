# Universal Mod Downloader

Small, fast desktop app (Rust, `egui`) for Windows 10/11.
Find your games, pick a mod folder for each, browse mods from several sites.

## Features
- Finds games from **Steam, Epic, GOG, Minecraft launcher** and **offline copies** (folders you add in Settings).
- Mod folder chosen by you **per game**, remembered.
- **Providers** (modular): Modrinth, CurseForge, Nexus Mods. Leaderboard sorted by number of mods for the selected game.
- Home shows **popular mods**. Search top right: mod name, plus a version like `1.20.1`
  (e.g. `sodium 1.20.1`). File name is shown when the site gives it and used as a filter on the results.
- **Start with Windows**: option, default OFF.
- **No telemetry.** See [PRIVACY.md](PRIVACY.md).

## Use
1. Download the zip from Releases, unzip, run `universal-mod-downloader.exe`.
2. Pick a game, pick its mod folder.
3. Optional: Settings, add API keys:
   - CurseForge: key from <https://console.curseforge.com>
   - Nexus Mods: personal key from your Nexus account (Site preferences, API)
   Modrinth needs no key.

Direct download into the mod folder works for Modrinth (newest file, hash checked:
check game version and loader yourself). CurseForge and Nexus: "Open page" and download on the site.

## Build
```
cargo build --release
```
Needs Rust 1.80+. Result: `target/release/universal-mod-downloader.exe`.
A GitHub Action (`.github/workflows/release.yml`) builds and zips it when you push a tag like `v0.1.0`.

## Add a provider
Make `src/providers/<name>.rs`, implement `ModProvider`, add it to `providers::all`.

## Limits (v0.1)
- Game name matching with providers is by name: odd names may not match.
- Nexus search uses their GraphQL v2 API (best effort).
- Not signed: Windows SmartScreen may warn on first run.
- Replace `OWNER` in `Cargo.toml` and `src/providers/mod.rs` with your GitHub name.
