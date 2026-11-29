# Unified Dynamic Localization Notes: Impulse & tweak-ui Migration

Status: Architecture-reviewed across two independent swarms (`architecture-n5pRUG`, 11 confirmed findings; `architecture-InW5cE`, 12 confirmed findings; all integrated). Ready for phased implementation on Windows alongside the `tweak-ui` migration and `../tweak-ui/PERF_NOTES.md`.
Scope: `locales/`, `crates/i18n/`, `crates/model/`, `crates/wand/`, `crates/client/`, `crates/remote/`, `crates/shell/`, `crates/checks/`, `web/panel/`, `.claude/rules/{i18n,panel,model,client,shell}.md`, plus the generic defaults layer in `../tweak-ui/ui/src/look.rs`.

## Goals & Hard Invariants

- **Single repository dictionary per language:** consolidate `crates/shell/locales/`, `crates/wand/locales/`, and `web/panel/locales/` into one root `locales/` folder (`locales/languages.json`, `locales/en.ftl`, `locales/<tag>.ftl`), keeping zero English literals in Rust/TypeScript (only `Key("...")` / `t('...')`).
- **Natural casing in `.ftl` files:** eliminate `ALL CAPS` translations by relying on `tweak-ui`'s theme-level role casing (`Style::Hud` `caps: true` vs `Style::Soft`).
- **Offline-first hybrid distribution:** embed reviewed `locales/` languages automatically at build time (zero per-language Rust boilerplate), while layering `%LOCALAPPDATA%\Impulse\locales\` at runtime for overrides, user-supplied cheat translation packs, and new external languages without recompilation.
- **Strict crate & domain boundaries:** preserve `GRAPH` (`crates/checks/src/graph.rs`), `i18n` purity (no GPUI, no direct disk I/O, no workspace deps), `model` source-neutrality (`.claude/rules/model.md`), `SourceId::APP` ownership (`crates/model/src/ids.rs`), and plugin catalog isolation (`.claude/rules/i18n.md`).
- **Coordinated `tweak-ui` boundary:** follow `poc/design-lab/DESIGN.md:53-56` - `tweak-ui` provides only a generic non-persistent defaults mechanism; Impulse keeps all language, script, and font-file policy.

---

## 1. Unified Dictionaries, Domain Isolation & Panel Projection

### Repository Layout
```
locales/
  languages.json       # language metadata (tag, name, match, content, fonts, fallbacks, panel_script)
  en.ftl               # sole English baseline (app + wand-* + panel-*)
  ru.ftl               # single translation file per language
  ja.ftl
  ...
```
Delete `crates/shell/locales/`, `crates/wand/locales/`, and `web/panel/locales/`.

### Prefixes & Explicit Domain Mapping (Fixes: R2-F1, R2-F6)
There are zero key collisions between `shell` (444 keys) and `wand` (34 keys), and 5 semantic collisions between `shell` and `web/panel` (70 keys): `run-idle`, `run-stopping`, `library-favorites`, `library-empty`, `library-no-match`.

1. **Namespaces:**
   - `shell` (`app`): unprefixed keys (`page-*`, `cheats-*`, `map-*`, `settings-*`, etc.).
   - `wand`: rename all keys in `crates/wand/src/texts.rs` to `wand-*` (`Key("wand-signed-out")`, etc.). `wand` keeps `Text::key(&crate::source(), "wand-...")` (respecting `SourceId::APP`), stops embedding `.ftl` files, and returns empty `Files::default()` from `Source::texts()`.
   - `web/panel`: prefix all panel keys with `panel-`, resolving all collisions (`vite dev` / `/?demo` reads `../../locales/` directly).
2. **No blanket plugin fallback into core (`Catalog::text`, R2-F1):**
   - Map **only** explicit built-in core domains (`"app"` / `SourceId::APP`, and `"wand"`) to the unified `locales/` bundle stack (`[override, bundled, en]`).
   - External/plugin domains (`plugin-*`) and unknown domains must **never** fall through to the core `locales/` bundle; they resolve strictly within their own registered `Source::texts()` (plus optional `%LOCALAPPDATA%\Impulse\locales\plugins\<source-id>\<tag>.ftl`).
3. **Closed panel projection (`i18n::panel_projection`, R1-F7, R2-F6):**
   - `panel-*` messages and any Fluent `-terms` they reference must form a closed subset (referencing an `app` or `wand-*` message from `panel-*` is forbidden).
   - Use one shared `i18n::panel_projection(ftl)` extractor for `en.ftl`, shipped `.ftl`, and disk overrides so mixed desktop strings never leak to paired devices or consume the WebSocket byte budget.

---

## 2. Crate Boundaries, Protocol & Validation Contracts

- **`i18n` (no GPUI, no workspace dependencies, no disk I/O):**
  - Embed `locales/languages.json` and `locales/*.ftl` via `rust-embed` (already in workspace `Cargo.lock`).
  - Accept pre-read bytes/strings from callers rather than touching the filesystem directly.
  - Implement `Catalog` with layered `FluentBundle` resolution (`[override, bundled, en]`, falling through per message whenever `!errors.is_empty()`), deterministic `Inventory`, `panel_projection`, and the shared AST validator + `Coverage` calculator.
- **`model` (R2-F2):**
  - Keep `Trainers::trainer` unchanged - never expose pack schemas or merge policy through `model`.
  - Add optional source-original strings on `model::Cheat` / `model::Trainer` (e.g., `original` / `notes_original`, plus option originals when applicable) populated **only** when a source translates away from English (`None` for `en-US`, zero extra allocations).
- **`wand` (R1-F2, R2-F10):**
  - Delete `crates/wand/locales/`; `crates/wand/src/texts.rs` holds `Key("wand-...")` constants only; `Source::texts()` returns empty. Keep `wand::locale::SERVED`.
  - In `wand::trainer::read`, also translate `Selection` `args.options` via `i18n.strings` and store original English strings when replaced. `wand` remains unaware of user cheat packs.
- **`client`:**
  - Add `locales: "locales"` to `client::storage::Paths`.
  - Own user cheat pack schema/resolution (`CheatPack`) and `Sheet::reproject` inside `client::trainer`.
  - Protocol `v2` in `client::api` (R2-F4): bump `VERSION` (`1 -> 2`), bump `KINDS` (`5 -> 6` in `client/src/api/link.rs`), **remove `language` from `View::Hello`**, and add `View::Locale { tag: String, layers: Vec<String>, script: PanelScript }`. Regenerate `web/panel/src/api.ts` via `IMPULSE_BLESS=1 cargo test -p client api`.
- **`remote`:** stays transport-only; drop `web/panel/locales/` assumptions; keep `socket::MESSAGE = 64 KB`.
- **`checks` & rules (R1-F8, R2-F12):**
  - Add dev-dependency `checks -> i18n` in `Cargo.toml` and `GRAPH` (`crates/checks/src/graph.rs`).
  - Add `locales/**` to `.claude/rules/i18n.md`, update `.claude/rules/{i18n,panel}.md`, and replace `crates/i18n/src/tests.rs::the_panel_ships_every_language` with a check binding `languages.json`, shipped `locales/*.ftl`, and `i18n::panel_projection`.
  - Remove hardcoded font literals from `crates/checks/src/captions.rs::NAMES` once moved to `languages.json`.

---

## 3. `tweak-ui` Integration (Auto-Caps, `Words`, Fonts & `look`)

### Casing & `tweak_ui::Words`
- Rewrite `locales/*.ftl` in natural Sentence case. Under `Style::Hud`, roles `Eyebrow`, `Meta`, `Tag`, `Name`, `Label`, `Heading`, `Lead`, `Title`, `Headline`, and `Display` enable `caps: true` (`TextTransform::Uppercase`); `Style::Soft` keeps normal casing.
- **Migration attention points:**
  1. **`tweak_ui::Words`:** `Settings` updates `tweak_ui::set_words(cx, ...)` (`off`, `on`, `decrease`, `increase`) whenever `Texts` commits (add keys for `decrease` and `increase` to `locales/en.ftl`).
  2. **Interpolations inside `caps: true`:** substituted arguments (`{ $why }`, `{ $file }`, `{ $name }`, `{ $version }`) also transform to uppercase inside `caps: true` roles. Keep file paths, raw error details, and user-typed strings in `Body` / `Hint` / `Code` (`caps: false`) or split label and value.
  3. **Outside `tweak-ui` widgets:** `crates/shell/src/systray.rs` passes text straight to Win32 without `TextTransform`; `crates/shell/src/map/stage/paint.rs` takes `Tokens::ui_font()` + fallbacks during migration.

### Font Layering & DirectWrite Startup Loading (Fixes: R1-F5, R1-F6, R2-F9)
- **Kit vs app split (`poc/design-lab/DESIGN.md:53-56`):**
  - Add only a generic, non-persistent defaults patch mechanism in `../tweak-ui/ui/src/look.rs` (e.g., `look::set_defaults(cx, patch)`): layered **above** preset defaults (`hud`/`web`) and **below** user `theme.json` (`look.file`) and `look.session`, preserved across `pick`/`paste`, never persisted to `theme.json`. Zero locale, script, or font-file knowledge enters `tweak-ui`. (Coordinate with `../tweak-ui/PERF_NOTES.md` §1 single-edit validation / `publish` layering.)
  - Impulse (`shell`) computes the effective font + fallback `Patch` from `languages.json` (or script auto-detection for external `.ftl` lacking `.json`), checks `all_font_names()`, merges the global `FontFallbacks` tail, and calls `look::set_defaults`: explicit user `"font"` in `theme.json` still wins, while script fallbacks stay attached.
- **DirectWrite startup-only custom `.ttf`/`.otf` registration (R1-F5):**
  - `gpui-pre-windows/src/direct_write.rs` appends fonts into a process-lifetime `IDWriteFontSetBuilder1` without unload/replace support.
  - Register `%LOCALAPPDATA%\Impulse\locales\fonts\*.ttf|otf` **once at startup** from pre-read validated bytes (capped, e.g., `<= 8` files / `32 MB` total; `log::warn!` on errors, never panic). New or replaced `.ttf`/`.otf` files require app restart; `.ftl`, system fonts, and `locales/cheats/` reload live.

---

## 4. Async Preparation, TOCTOU-Free FS Boundary, Locale Tags & Single Commit

### TOCTOU-Free Filesystem Trust Boundary (Fixes: R1-F12, R2-F11)
When scanning `%LOCALAPPDATA%\Impulse\locales\`:
1. Validate tag & filenames strictly: ASCII BCP 47 tag (`[A-Za-z0-9-]`, len 1..35), reject traversal, Windows reserved device names (`CON`, `PRN`, `AUX`, `NUL`, `COM1..9`, `LPT1..9`), and Windows case-collisions.
2. Open once and validate **against the opened object/handle** inside the trusted `locales` root: reject symlinks, NTFS junctions, and reparse points (`FILE_ATTRIBUTE_REPARSE_POINT`), verify canonical containment, and read once with `take(MAX_BYTES + 1)` (`.ftl <= 512 KB`, `.json <= 64 KB`, font `<= 32 MB`, directory scan budget `<= 8 MB` / 64 locales).
3. Pass **already-read bounded bytes/strings** to every consumer (`i18n`, `CheatPack` parser, `cx.text_system().add_fonts(...)`); consumers never re-open files by path.

### Four Distinct Locale Tags (Fixes: R1-F11, R2-F7)
Keep these four roles explicitly separate:
1. **`requested_tag` (`Prefs.language: Option<String>`):** persisted user choice (`None` = system). Never overwritten in `settings.json` if an external file temporarily vanishes.
2. **`effective_ui_tag` (`Texts`):** resolved UI catalog (`override -> bundled -> "en"`).
3. **`content_tag` (`content_locale`):** tag forwarded to sources (`Trainers`, `Maps`, `Titles`), resolved from `requested_tag` (or system when `None`, or `content` override in `languages.json`). Decoupled from `effective_ui_tag` so a pack-only locale (e.g., `ko` without UI `.ftl`) still asks sources for `ko`.
4. **`cheat_pack_tag`:** matched deterministically against discovered `locales/cheats/` packs using `requested_tag` (not `wand::locale::SERVED`, so `uk` never collapses onto `en`).

### Deterministic Inventory, Background Prep & Single `Settings::commit` (Fixes: R1-F9, R2-F8)
- Build a sorted `Inventory` combining shipped languages, external `.ftl`, and pack-only locales (shown as `CHEATS` / `0%` so users can select them). `SettingsView` captures displayed tags in dropdown callbacks rather than indexing live state.
- Run disk scanning, FTL parsing, `Coverage` computation, and `CheatPack` parsing on `blocking::unblock` with a monotonic `request_id: u64`.
- Retain only compact `LocaleSummary` structs for inactive locales (drop parsed trees immediately) plus active `Catalog` + `Arc<CheatPack>`.
- Route **all** state updates (`Settings::new`, language switch, `Reload`, `SourcesChanged`) through one `Settings::commit` method on the UI thread: drop stale `request_id`, read **current** `registry.texts()` at commit time (so late async results never resurrect removed plugins), and publish atomically: `Texts` (`(effective_ui_tag, content_tag, revision, cheats_revision)`), `look::set_defaults`, `tweak_ui::set_words`, `gpui_kit::component::set_locale`, `cx.refresh_windows()`, and `cx.notify()`.
- `LogView::copy_label` keys its cache on `revision` (not just language tag) so `Reload` invalidates it.

---

## 5. User-Supplied Cheat Translation Packs (`locales/cheats/`)

User-supplied disk packs only (no third-party trainer catalogs committed to Git).

### On-Disk Layout & Resolution (`client::trainer::CheatPack`, Fixes: R2-F2, R2-F3)
```
%LOCALAPPDATA%\Impulse\locales\cheats\
  <tag>.json             # global phrasebook ("strings") + optional "games" / "trainers" maps
  <tag>\                 # optional per-game / per-trainer JSON files
```
Each pack holds:
- `strings`: global English phrasebook `{ "<english>": "<translated>" }` (covers recurring cheat names, descriptions, instructions, and options across all games, including languages outside `wand::locale::SERVED`).
- `games` (keyed by opened `GameId` as `model::Ref`) and `trainers` (keyed by `offer.id` as `model::Ref`):
  - Keeps opened `GameId` overrides isolated even when Game A uses Game B's linked trainer (`Offer.id`).
  - Contains optional `notes` (rendered via `crates/shell/src/cheats/notes.rs` preserving the `http://`/`https://` link filter), local `strings`, and per-`cheat.id` overrides (`name`, `description`, `instructions`, `options`).

Resolution order per field:
`games[open_game_id].cheats[id]` -> `trainers[offer_id].cheats[id]` -> `games[open_game_id].strings[en]` -> `trainers[offer_id].strings[en]` -> `global.strings[en]` -> source translation -> original English.

### Cache-Only Pack Reloads, `Shelf` & `Hold` (Fixes: R2-F5, R2-F10)
- **Zero HTTP on pack reload (R2-F10):** `Sheet` keeps the source's baseline fields. When only `cheats_revision` changes (`content_locale` unchanged), `Trainers` runs an in-memory `Sheet::reproject` across `shown` and `waiting` sheets **without** calling `Shelf::outdate` or `Registry::trainer` - updating even stale disk copies immediately with zero network traffic.
- **Generation-checked `Shelf` admission & release (R2-F5):** `Trainers::open` tags its task with `(content_locale, offer_id)` generation, validates freshness at `shelf.put` admission (not only at task completion), and applies the current `CheatPack` / rejects obsolete waiting sheets in `Shelf::release` when a run drops its `Hold`.
- **Remote Panel:** receives updated cheat/note strings automatically via `View::Trainer`.

---

## 6. Remote Panel (`web/panel` + `crates/remote` + `client::api`)

- **`Remote` subscription (R1-F3):** observe global `Texts` (`observe_global::<Texts>`) for locale, reload, and `SourcesChanged`; keep observing `Settings` only for server lifecycle and accent.
- **Protocol v2 (`client::api`, R2-F4):** remove `Hello.language`; `View::Locale { tag: String, layers: Vec<String>, script: PanelScript }` (`KINDS = 6`) is the sole authority for tag, script, and layers.
- **Bounded projected layers (R1-F7, R1-F10, R2-F6):** `layers` holds `[override_panel_ftl, shipped_panel_ftl]` already filtered by `i18n::panel_projection`, so a malformed override entry falls back to shipped translation before English. Enforce a serialized JSON frame cap after projection (e.g., `<= 32 KB`, safely under `socket::MESSAGE = 64 KB`), dropping an oversized override layer with a warning.
- **Safe typography (R1-F13):** pass a closed `PanelScript` enum (`Default`, `CjkSc`, `CjkTc`, `Ja`, `Ko`) instead of desktop `.ttf` family names; `web/panel` maps it to local CSS font stacks + `<html lang={tag}>`.
- **Frontend fallback (`web/panel/src/i18n/texts.ts`):** evaluate `[...layers, ENGLISH]` (defaulting to `ENGLISH` until `View::Locale` arrives) and check `errors.length === 0` during `formatPattern`.

---

## 7. Shared Validator, Coverage Metrics & `crates/checks`

- **Single AST validator & `Coverage` in `i18n` (reused by `checks -> i18n`, R1-F8):**
  - Verifies `crates/shell/src` (non-`wand-` / non-`panel-`), `crates/wand/src` (`wand-*` only), and `web/panel/src` (`panel-*` only) against `locales/en.ftl`.
  - Validates every `<tag>.ftl` against `locales/en.ftl` for: non-empty `message.value`, no duplicate IDs, resolved references + closed `panel-*` boundary, and exact `$variable` AST parity.
  - Produces `Coverage { total, valid, missing, extra, broken }` (plus `app` / `wand` / `panel` breakdowns). Runtime argument type mismatches (e.g., non-numeric arg on a plural selector) remain runtime fallbacks.
- **Settings UI (`Settings -> App -> Language`):**
  - Shows completion `%` when `< 100%`, `OVERRIDE`/`CUSTOM` badge, and `CHEATS` badge for pack-only locales.
  - Exposes **Open folder**, **Export `en.ftl`**, **Reload**, and `valid / total` status (warning + log details on `broken`).

---

## 8. Known Constraints & Explicit Tradeoffs

1. **No RTL support:** `set_use_isolating(false)` stays off (GPUI renders isolation marks as boxes); layout does not mirror.
2. **UTF-8 byte-length invariant in `gpui-pre` `TextTransform::Uppercase` (`tr`/`de`):** `TextTransform::apply` only transforms characters whose uppercase UTF-8 byte length matches lowercase (`ß` stays lowercase, `ı` stays `ı`, `i` uppercases to `I` rather than `İ`). Known caveat under `Style::Hud` `caps: true`.
3. **`gpui-component` (`rust-i18n`):** stock input context menus rely on upstream dictionaries and fall back to English for unsupported locales.
4. **Content locales (`wand::locale::SERVED`):** maps (and trainers without a `locales/cheats/` pack) still depend on `SERVED`; map overrides are out of scope because map payloads lack original English strings.
5. **Restart required for new `.ttf`/`.otf` files:** DirectWrite registers fonts process-wide at startup; `.ftl` edits, system fonts, and `locales/cheats/` hot-reload.
6. **Online catalog download deferred (Phase 4):** community translation fetching from GitHub/CDN layers cleanly onto `%LOCALAPPDATA%\Impulse\locales\` once Phases 1-3 land.

---

## 9. Phased Implementation Roadmap

- **Phase 1 - Consolidation, Panel Projection & Shared Validator (cross-platform testable on macOS/Windows):**
  1. Merge `crates/shell/locales/*`, `crates/wand/locales/*`, and `web/panel/locales/*` into `locales/` (`en.ftl`, `<tag>.ftl`, `languages.json`) in Sentence case with `wand-` and `panel-` prefixes; delete the 3 crate-local `locales/` directories.
  2. Implement `i18n` validator, `panel_projection`, `Coverage`, and `rust-embed`; wire `checks -> i18n` in `Cargo.toml` + `GRAPH`; update `crates/checks/src/{texts,captions}.rs`, `.claude/rules/{i18n,panel}.md`, and `crates/i18n/src/tests.rs`.
- **Phase 2 - Core `i18n` & `tweak-ui` Integration (align with `../tweak-ui/PERF_NOTES.md`):**
  1. Replace static `LANGUAGES`/`is_cyrillic`/`is_cjk` in `i18n` with embedded `languages.json` + explicit core-domain mapping (`app`, `wand`), keeping plugins strictly isolated.
  2. In `../tweak-ui/ui/src/look.rs`, add generic `look::set_defaults` below `theme.json` while landing `../tweak-ui/PERF_NOTES.md` §1 (`Look` fast path); wire `tweak_ui::set_words` (`decrease`/`increase`) and `Tokens::ui_font()` in `crates/shell/src/map/stage/paint.rs` during the `tweak-ui` UI migration.
- **Phase 3 - Dynamic Overrides, Cheat Packs, Background Prep, Startup Fonts & Remote Panel (Windows verification via `scripts/check.ps1` + `scripts/smoke.ps1`):**
  1. Implement `Paths::locales`, TOCTOU-free bounded file loader, startup font registration from `locales/fonts/`, and unified async `Settings::commit` with monotonic `request_id`.
  2. Add source `original` strings to `model::Cheat`/`Trainer` and `wand::trainer` (`Selection::options` included); implement `client::trainer::CheatPack`, `Sheet::reproject` (zero HTTP on pack reload), and generation-guarded `Shelf::put`/`release`.
  3. Ship `client::api` v2 (`View::Locale`, `KINDS = 6`, remove `Hello.language`, `PanelScript`, `IMPULSE_BLESS=1`), `Remote` `observe_global::<Texts>`, projected bounded layers (`<= 32 KB`), and multi-layer `texts.ts` checking `errors.length === 0`.
  4. Build the Settings UI translator tools (coverage `%`, badges, Open folder, Export `en.ftl`, Reload).
- **Phase 4 (Optional later) - Online Community Catalog:**
  - Publish `locales/index.json` from CI and allow downloading/updating `<tag>.ftl` into `%LOCALAPPDATA%\Impulse\locales\` from Settings.
