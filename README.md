# Chrona

**Make every minute count.** A premium, offline-first desktop time tracker built with Tauri 2, Rust, React, TypeScript and SQLite.

## Status

Chrona is in active development. The first repository build establishes the app shell, theme system, local database, Rust-backed task tracking, stopwatch/countdown, lightweight reports, and a Linux AppImage workflow. Desktop integrations that depend on a running Linux desktop (tray, global shortcuts, idle detection) are kept behind Tauri plugins and should be validated on Fedora KDE before a stable release.

## Development

### Requirements

- Rust stable and the Tauri Linux development dependencies
- Node.js 20+
- npm
- SQLite is bundled through the Rust SQLite driver (no external database server)

On Fedora, install the Tauri prerequisites documented at https://v2.tauri.app/start/prerequisites/ for Fedora/RHEL, then:

```bash
npm install
npm run tauri dev
```

### Build

```bash
npm run build
rsvg-convert -w 512 -h 512 src-tauri/icons/icon.svg -o src-tauri/icons/icon.png
npm run tauri build -- --bundles appimage
```

The SVG application mark is converted to the PNG bundle icon with `rsvg-convert` (Fedora: install `librsvg2-tools`). The AppImage is emitted under `src-tauri/target/release/bundle/appimage/`.

## Data

The application stores its SQLite database in the OS application data directory. Timer state is persisted with UTC timestamps, so elapsed time is derived from timestamps and survives window hiding, app restarts and system sleep. JSON export is available from Settings. Database restore, global shortcuts, automatic startup registration, and operating-system idle sensing are not yet implemented.

## License

MIT. See [LICENSE](LICENSE).
