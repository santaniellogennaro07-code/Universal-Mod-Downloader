# Privacy

- **No telemetry.** No analytics, no crash reports, no tracking, no account.
- **Local data only.** Settings live in `%APPDATA%\UniversalModDownloader\config\config.json`:
  mod folders per game, scan folders, autostart flag, and the API keys you type in.
  Delete the file to erase everything. Nothing is uploaded.
- **Network.** The app talks only to `api.modrinth.com`, `api.curseforge.com` and
  `api.nexusmods.com`, and only when you open a game, search, or click download.
  These sites see your IP address and your API key, as with any API use.
  See their own privacy policies.
- **Game scan.** Reads Steam/Epic/GOG manifests and the folders you add. Nothing leaves the PC.
- **Autostart.** OFF by default. When on, writes one value in
  `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`. Turn it off and the value is removed.
- **API keys** are stored as plain text in `config.json` (user profile only).
  Use your own personal keys, never share the file.

## Licences and API terms
Each site has its own terms. Use only your own API keys. Downloads from Nexus Mods
are done on their website. Mods have their own licences: check them before sharing.
