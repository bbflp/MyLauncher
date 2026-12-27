# MyLauncher Discover & Downloads Architecture

Status: r1.1 provider integration in progress. Discover combines live Steam store data with local open-project fixtures.
Current application baseline: Tauri 2, React 19, TypeScript, Rust, SQLite.

## 1. Goals and boundaries

Discover is a catalog for finding games. It is not the installed-game library and it is not a download engine.

The system is split into four independent domains:

1. **Catalog**: normalized game metadata, search, filters, sorting, game details.
2. **Sources (providers)**: adapters that read metadata and download offers from external services.
3. **Downloads**: queue, transfer lifecycle, progress, pause/resume/cancel, destination management.
4. **Library**: installed or user-added games that can be launched and tracked.

A game can appear in Discover without being installed. A game enters Library only after the user installs it or explicitly adds an existing installation. Download completion must not silently imply that an executable is safe or ready to run.

## 2. High-level application layout

```text
React UI
  DiscoverPage / GameDetails / DownloadCenter
             |
       typed Tauri commands + events
             |
Rust application services
  CatalogService ---- ProviderRegistry ---- Provider adapters
  DownloadService --- Download backends
  LibraryService ---- existing Steam/library integration
             |
          SQLite
```

The React layer owns presentation and transient UI state. Rust owns network access, source adapters, download orchestration, filesystem operations, and persistent records. Long-running operations report progress through Tauri events; the UI must not poll large data blobs or perform downloads itself.

## 3. Provider architecture

Use a compile-time provider registry in the first versions. Each provider implements a common contract and converts its native response into the shared catalog model.

Conceptual contract:

- `id()`: stable provider identifier, e.g. `github_releases`.
- `display_name()`: human-readable source name.
- `capabilities()`: search, categories, details, download offers, pagination.
- `search(query, filters, page)`: return normalized catalog entries.
- `get_details(source_game_id)`: return full metadata.
- `get_downloads(source_game_id)`: return available offers, when supported.

Provider adapters must not write directly to SQLite, mutate Library, or start downloads. They only fetch, validate, and normalize source data. CatalogService coordinates providers, merges results for display, applies common filtering/sorting where possible, and handles provider-specific pagination.

Initial candidate providers:
- Steam Store: live store search and featured top sellers/specials, regional pricing, and official purchase links.
- GitHub Releases: projects whose maintainers publish game builds/releases.
- ModDB and IndieDB: game and standalone project downloads, subject to supported public endpoints and each service's terms.
- Game Jolt: only through supported/authorized API access.

Do not assume every source exposes the same metadata or a stable public API. Capabilities are explicit and optional. A provider that cannot search can still expose curated entries; one that has no direct download URL can link to its official project page.

## 4. Normalized domain models

Catalog game:

- `catalog_id`: internal stable ID.
- `provider_id` + `source_game_id`: unique source identity.
- `title`, `summary`, `description`.
- `developers[]`, `publishers[]`.
- `genres[]`, `platforms[]`, `tags[]`.
- `cover_url`, `hero_url`, optional screenshots.
- `official_page_url`.
- `release_date`, `updated_at`, `created_at`.
- `is_free` and `license_label` only when the source provides reliable evidence.
- `metadata_json` for source-specific fields that do not belong in the shared model.

Download offer:

- `offer_id`, `catalog_id`, `provider_id`.
- `label`, `version`, `platform`, `architecture`.
- `transport`: direct, torrent, or external.
- `target_url` or magnet/torrent descriptor.
- `size_bytes`, `checksum`, `checksum_algorithm`, when available.
- `license/redistribution notes` where supplied by the source.

Never invent missing sizes, checksums, popularity, release dates, or license data. Missing values remain null and the UI omits them.

## 5. Persistence

Keep the existing Library data and migration path intact. Add separate SQLite tables rather than extending the current JSON blob:

- `catalog_games`: normalized metadata and provider identity.
- `catalog_assets`: covers, banners, screenshots and their source URLs.
- `download_offers`: source-provided install/download choices.
- `download_tasks`: task state, offer reference, destination, timestamps and error.
- `download_history`: completed, cancelled, and failed task summaries.
- `provider_state`: last sync, pagination cursors, cache expiry, and provider status.

Use schema migrations with a recorded database version. Catalog cache can be deleted and rebuilt without affecting Library. Download task records must survive application restarts. Store secrets separately from these tables.

## 6. Download subsystem

DownloadService owns a queue and a backend abstraction:

- Direct backend: HTTP/HTTPS downloads with streaming writes, progress, retry policy, and optional checksum verification.
- Torrent backend: later integration through the user's local qBittorrent Web API.
- External backend: opens the official source page when a provider does not expose a supported direct transfer.

The UI receives events such as task-created, progress, state-changed, and task-error. Each task has a stable ID and explicit states:

`queued -> resolving -> downloading -> verifying -> completed`

Additional terminal or transitional states: `paused`, `cancelled`, `failed`. Resume is supported only when the selected backend and server support it. Progress includes bytes received, total bytes if known, and measured speed.

Downloads go to a user-selected root folder, with a per-game subfolder policy. Validate destination paths, prevent path traversal, handle duplicate names, and never overwrite an existing installation without confirmation. Do not execute downloaded files automatically. Show source, destination, checksum status, and a clear confirmation before adding an installation to Library.

## 7. qBittorrent integration

Use qBittorrent as an optional local transfer engine, not as the Discover catalog.

- Connect only to a user-configured local qBittorrent Web API endpoint.
- Check API availability/version and authentication before enabling torrent actions.
- Keep credentials out of localStorage and ordinary SQLite records; use an OS-protected credential store where available.
- Expose only the required operations: add torrent/magnet, inspect task, pause, resume, remove task, and read progress.
- Do not silently add torrents or enable remote access.
- Discover may show a torrent offer only when the provider supplies an authorized torrent or the user explicitly supplies one. No automated scraping/search for pirated commercial game releases.

The rest of Download Center should work even if qBittorrent is not installed or running.

## 8. Tauri command and event boundary

Suggested command groups (names are provisional):

Catalog:
- `catalog_search`
- `catalog_get_details`
- `catalog_get_downloads`
- `catalog_refresh_provider`
- `catalog_list_providers`

Downloads:
- `download_create`
- `download_pause`
- `download_resume`
- `download_cancel`
- `download_list_tasks`
- `download_set_directory`

Torrent integration:
- `torrent_connection_status`
- `torrent_configure`
- `torrent_add_offer`

Events:
- `download://progress`
- `download://state`
- `download://error`
- `catalog://provider-status`

Validate all arguments in Rust. Do not expose arbitrary shell execution or generic filesystem commands to the frontend.

## 9. Discover UI contract

Discover has two persisted display modes:

- **Grid**: large cover, title, short description, genre and source.
- **List**: compact cover on the left, title, genre/developer, source, and size only when known.

Search, filters, and sorting behave identically in both modes. Initial filters: source, genre, platform, free/paid only when verified. Steam region can be set independently. Sorting: title, recently updated, release date, and popularity only for providers that supply a meaningful metric. Do not compare incompatible popularity numbers across providers.

A game details page shows metadata, official source link, available offers, platform/version details, and provenance. Download action is disabled when no supported offer exists.

## 10. Delivery sequence

### r1.0 - Foundation and Discover UI
- [x] Add shared catalog domain types and provider contract.
- [x] Add an isolated Discover page and navigation entry.
- [x] Implement grid/list, search, genre/platform filters, sorting, and game details.
- [x] Add clearly labelled local demo fixtures; no fake download actions.
- [x] Move catalog persistence into dedicated SQLite tables and add schema migration (user_version=1).
- [x] Add a Rust-side provider registry and Tauri catalog commands; live source adapters remain the next task.
- No download execution in this milestone.

### r1.1 - Real catalog providers
- [x] Add Steam Store provider with live featured/search results, price/discount metadata, region selector, and official store links.
- [ ] Add GitHub Releases provider.
- Add source attribution, cache expiry, pagination, rate-limit handling, and provider health.
- Do not promise every source until its access method is verified.

### r1.2 - Direct downloads
- Add DownloadService, persistent queue, progress events, pause/resume/cancel where supported.
- Add checksum verification and safe destination handling.

### r1.3 - qBittorrent
- Optional local connection, authentication, task synchronization, and torrent lifecycle.
- Support only authorized/user-provided torrents.

### r1.4 - Download Center and Library handoff
- Full queue/history UI and recovery after restart.
- Explicit post-download install-folder selection and Library registration.
- Keep downloaded archives separate from confirmed installed games.

## 11. Non-goals and design constraints

- No monolithic Discover component and no provider-specific branching throughout React.
- No dynamic third-party code execution as plugins.
- No direct network requests from React components.
- No catalog cache mixed into Library records.
- No automatic execution of downloaded files.
- No scraping or automation intended to locate pirated commercial game copies.
- No dependency on qBittorrent for ordinary direct downloads.
- Preserve the existing offline Library and launcher behavior when all providers are unavailable.
