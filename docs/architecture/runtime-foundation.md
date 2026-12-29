# Runtime Foundation (r0.6) — Architecture

Status: design baseline for implementation. This document describes the current repository and the next safe increment. It does not claim that the runtime services below already exist.

## 1. Verified repository baseline

Inspected the default branch `main` of `bbflp/MyLauncher`.

- Frontend: Tauri 2, React 19, TypeScript, Vite 6.
- Backend: Rust 2021, Tauri 2.
- Persistence: bundled SQLite through `rusqlite`.
- Current Rust entry point: `src-tauri/src/main.rs`.
- Current frontend entry point: `src/main.tsx`.
- Current app window: one transparent 1280x800 window configured in `src-tauri/tauri.conf.json`.
- Current commands include library load/save, Steam scan, game launch, session history, Discover catalog, and updater commands.
- Current session tracking lives in `src-tauri/src/activity.rs`; it polls Windows process information through PowerShell.
- Current game launching lives in `launch_game` in `main.rs`; it starts Steam URLs or a selected executable.
- The frontend currently has no tray, global shortcut, overlay window, or background-runtime lifecycle.
- Tauri capabilities currently authorize only the `main` window.
- Existing app data is stored in Tauri's app-data directory, including `library.sqlite`.

### Version/release discrepancy to resolve before the first binary release

The current default-branch manifests report version `1.1.0` (`package.json`, `Cargo.toml`, and `tauri.conf.json`), while the latest published GitHub Release inspected during this review is `v1.0.1`. The README still describes r0.1/r0.2. Do not silently change version numbers as part of the runtime work. Before publishing r0.6, reconcile the version source of truth, release tag, updater comparison, and changelog.

## 2. Product decisions

These are accepted product requirements:

- Overlay is a full-screen control center, not a small corner widget.
- Visual direction is Liquid Glass: translucent surfaces, controlled blur, subtle borders, layered depth, and restrained orange/turquoise accents.
- Primary global toggle: `Alt+C`.
- Secondary configurable toggle: `Alt+X`.
- Starting a game from MyLauncher should hide the main window to the system tray.
- Hiding the main window must not stop music, game-session tracking, sync, or overlay hotkeys.
- The PC is the music sync server and durable secondary copy for the iPhone's offline BBFLP Music library.
- Overlay must not inject code into game processes or use DLL injection.

## 3. Runtime model

### First implementation: one native runtime, multiple windows

Use one Tauri/Rust application process initially. Keep the existing main window and create a second Tauri webview window for the overlay when needed. Rust background services remain alive while the main window is hidden.

This is preferable to immediately spawning a second executable: it avoids duplicated app state, IPC bootstrapping, updater coordination, and multiple-instance races. If profiling later proves that a service needs process isolation, extract that service behind a versioned IPC boundary in a later milestone.

Runtime responsibilities:

- **App lifecycle:** initialize state, register plugins, create/manage windows, coordinate shutdown.
- **Main window:** existing launcher UI.
- **Overlay window:** dedicated frontend entry point and window label; created lazily and reused.
- **System tray:** show/hide main window, show overlay when appropriate, and provide an explicit Exit action.
- **Global shortcuts:** register/unregister user-configured shortcuts and route them to the overlay controller.
- **Background services:** session tracking, music playback, sync server, and hardware monitoring. Services start only when their owning milestone is implemented and must not be coupled to main-window visibility.

### Window behavior

- Main-window close button should hide to tray after the user has opted into tray behavior; explicit Exit from the tray performs a real shutdown.
- Main-window minimize continues to minimize normally unless the user setting says otherwise.
- Overlay is a borderless, transparent, topmost window sized to the active display and shown/hidden without destroying its webview.
- Overlay must release focus and hide cleanly when dismissed. Keyboard and mouse input should return to the game.
- Do not claim universal support for exclusive-fullscreen games. Topmost external windows are generally most reliable with borderless/windowed games; exclusive fullscreen and some anti-cheat/game configurations may prevent display. No process injection or anti-cheat bypass is allowed.
- Provide a visible fallback: if the overlay cannot be shown over a game, the same control center remains available as a normal window.

## 4. Proposed module boundaries

Keep modules small and expose typed commands/events rather than letting React call platform APIs directly.

| Module | Responsibility | First milestone |
|---|---|---|
| `app_runtime` | App state, lifecycle, service ownership | r0.6 |
| `system_tray` | Tray menu, show/hide, explicit exit | r0.6 |
| `hotkeys` | Global shortcut registration and routing | r0.6 |
| `overlay` | Window creation, visibility, monitor sizing | r0.6/r0.7 |
| `game_service` | Launch context and game lifecycle events | r0.6 |
| `session_manager` | Session start/stop and persistence | existing base; harden later |
| `music_engine` | Local playback and queue | r0.9 |
| `sync_server` | Paired-device API and file sync | r1.0 |
| `game_monitor` | FPS, frame time, hardware telemetry | r0.8 |

Suggested frontend layout:

```text
src/
  app/
  pages/
  overlay/
    OverlayApp.tsx
    views/
      Overview.tsx
      Music.tsx
      Hardware.tsx
      Notes.tsx
      Tools.tsx
  shared/
    events.ts
    commands.ts

src-tauri/src/
  app_runtime.rs
  system_tray.rs
  hotkeys.rs
  overlay.rs
  game_service.rs
  activity.rs
  steam.rs
  catalog.rs
  updater.rs
```

This is a target organization, not a requirement to move all existing files in one refactor. Existing working modules should remain in place until a specific change requires extraction.

## 5. Tauri integration approach

Use Tauri 2 native window management and tray support. Add the official Tauri 2 global-shortcut plugin for system-wide shortcuts. Add the single-instance plugin if testing confirms it is compatible with the existing Windows startup/update flow.

Before adding dependencies:
- Verify current compatible Tauri plugin versions.
- Register only the permissions needed by the main and overlay windows.
- Give the overlay its own capability/window label.
- Keep the current restrictive Content Security Policy; do not use remote scripts.
- Do not grant generic shell or unrestricted filesystem access to the frontend.

Shortcuts:
- Default toggle: `Alt+C`.
- Alternate toggle: `Alt+X`.
- They are alternatives, not two mandatory simultaneous bindings; user can configure one or more later.
- Registration conflicts must be reported and must not crash startup.
- Reserve a safe fallback action in the tray/menu if shortcut registration fails.

## 6. Game launch and session lifecycle

Current `launch_game` starts the process/Steam URL but does not itself return a structured process/session handle. Existing session tracking is a separate command and currently polls the installation directory through PowerShell.

For r0.6:
1. Introduce a typed launch request/result without breaking existing Library data.
2. Emit a game-launch event only after the launch request succeeds.
3. Hide the main window to tray after a successful launch initiated by MyLauncher.
4. Start/associate session tracking using the existing game identity and install directory where available.
5. Keep session tracking independent from window visibility.
6. Handle Steam-launched games separately from directly launched EXEs; Steam may spawn a child process and the original launcher process is not the game lifetime.
7. Do not claim a session is complete until the monitored game has actually exited or the tracking strategy reaches a documented timeout/error state.

Avoid an immediate rewrite of `activity.rs`; first isolate the launch/session contract and add tests around the current behavior.

## 7. Persistent data and compatibility

- Keep existing `library.sqlite` and the current library JSON record untouched.
- Continue using the Tauri app-data directory for application metadata.
- Place user-owned large assets (music, artwork, screenshots, notes exports) in a separately configurable data root, not in the install directory.
- Introduce SQLite migrations with `PRAGMA user_version` or a dedicated migrations table before adding new persistent domains.
- Runtime preferences (tray behavior, hotkeys, overlay display) must have defaults and survive updates.
- An app update must never delete music, notes, session history, or user library data.

## 8. Security and reliability

- Bind the future Sync Server to loopback/LAN only when explicitly enabled; never expose an unauthenticated listener.
- Pair devices with a short-lived QR/token flow and rotate/revoke device credentials.
- Require authenticated encrypted transport for remote access; do not implement public port-forwarding as a default.
- Verify file hashes before accepting synchronized music assets.
- Never delete the PC backup because a source file disappeared from the phone.
- Do not inject into games, patch game memory, bypass anti-cheat, or automate protected game interfaces.
- Keep background loops bounded and event-driven where possible; avoid repeated PowerShell process-list scans at high frequency.

## 9. Delivery plan and acceptance criteria

### r0.6 — Runtime Foundation

Deliver only the lifecycle foundation; do not add music sync or hardware monitoring yet.

Acceptance criteria:
- [ ] App starts once; a second launch focuses/restores the existing instance.
- [ ] Tray icon and menu are available.
- [ ] Main window can be hidden and restored without terminating the app.
- [ ] Explicit Exit from tray fully shuts down the app.
- [ ] Global `Alt+C` toggles a placeholder overlay window.
- [ ] Configurable alternate shortcut `Alt+X` can be registered without duplicate handlers.
- [ ] Shortcut conflicts fail gracefully and leave tray access available.
- [ ] Launching a game from the existing Library hides the main window only after launch succeeds.
- [ ] Session tracking continues while the main window is hidden.
- [ ] Existing Library, Discover, profile, settings, and updater behavior remains intact.
- [ ] Windows GitHub Actions build succeeds; no user data is migrated or deleted.

### r0.7 — Liquid Glass Overlay

- Full-screen borderless transparent overlay window.
- Display-aware sizing and DPI handling.
- Overview/Music/Hardware/Notes/Tools navigation shell.
- Smooth open/close transitions and reliable focus release.
- Placeholder widgets only until their backing services exist.

### r0.8 — Game Monitor

- PresentMon-backed FPS, frame time, and 1% low.
- CPU/GPU/RAM/VRAM/temperature metrics with explicit unavailable states.
- Session summaries and low-overhead sampling.

### r0.9 — BBFLP Music Integration

- New Music page in MyLauncher.
- Local PC playback and playlist/artwork/metadata support.
- Overlay transport controls.
- No dependency on network connectivity for playback.

### r1.0 — PC-hosted music synchronization

- PC-hosted sync service.
- Device pairing and revocation.
- Wi-Fi sync and optional secure remote connectivity.
- Hash-based file transfer and metadata/playlist reconciliation.
- Append-only backup semantics for source-side deletions.

### r1.1 — Overlay tools

- Game-linked notes.
- Screenshots.
- Audio mixer.
- Network metrics and session history.

## 10. Implementation guardrails

1. Inspect the current code before every structural change.
2. Prefer additive changes and small commits.
3. Preserve existing user data and updater compatibility.
4. Build and test on Windows CI after each runtime change.
5. Do not publish a release until manifest/signature generation and the version/tag mismatch are resolved.
6. Clearly distinguish verified behavior from planned behavior.
