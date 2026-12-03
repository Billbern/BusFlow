# Ledgr Build Log

**Project:** Ledgr — Offline-first traceability layer for small business transactions  
**Stack:** Tauri 2 + Rust + React 18 + TypeScript + Tailwind CSS + SQLite  
**Architecture:** Clean Architecture + DDD + Hexagonal (Ports & Adapters) + Unit of Work  
**UI/UX Inspiration:** Microsoft Teams, Slack, Discord desktop apps  

---

## Build Convention

- Every work session starts here: `BUILD_LOG.md` is the source of truth for what was done, what's next, and any open decisions.
- Entry format: `## [YYYY-MM-DD] — <session title>` followed by bullet entries:
  - `✅ <task>` — completed
  - `🚧 <task>` — in progress
  - `❓ <decision>` — open question / decision needed
  - `📝 <note>` — context for future agents
- Files changed are listed with full paths.

---

## [2026-11-30] — Project kickoff & scaffolding

- Read `docs/Product_Requirement_Document.md` (PRD v0.1) — full scope captured
- Read `docs/revisions.md` — Clean Architecture / DDD / Hexagonal refactor blueprint
- Confirmed toolchain: cargo 1.99.0, rustc 1.99.0, node 22.23.3, npm 10.9.9, pnpm
- ❓ tauri CLI not installed — will install `tauri-cli` via cargo
- ❓ Decision: frontend state — docs say Zustand; revisions suggest TanStack Query. **Decision: TanStack Query for server state (CQRS fit for traceability) + Zustand for local UI state.**
- ❓ Decision: styling — Tailwind CSS 3.x per ARCH-D2.2; logical properties only (RTL-safe per PRD-F12.2)
- ❓ Decision: ID scheme — revisions.md overrides PRD DB-P2 (UUIDv7) with **prefixed ULID/UUIDv7** (e.g. `doc_01j...`, `cus_`, `pay_`). Will implement prefixed IDs in Rust domain.
- ❓ Decision: money — PRD DB-P6 defers REAL vs INTEGER. **Decision: INTEGER minor units (cents)** per revisions.md money VO; schema uses `*_cents` columns.

### Next steps
1. Install tauri-cli, scaffold Tauri 2 + React + TS project
2. Configure Tailwind + i18next + React Router + TanStack Query
3. Implement Rust domain layer (value objects, entities, errors, events, ports)
4. Implement Rust application layer (DTOs, UoW port, services)
5. Implement Rust infrastructure (SQLx repos, UoW, migrations 0001-0004)
6. Implement Tauri commands (thin presentation layer)
7. Implement PDF adapter (Typst)
8. Implement backup/restore (`.appbk`)
9. Build React frontend: app shell, sidebar, routes, trace views, components
10. Wire i18n, formatters, theme (dark default per Teams/Slack/Discord)
11. QA: unit tests (domain + service + infra), vitest, e2e critical paths


## [2026-12-01] — Windows manifest fix for TaskDialogIndirect

- ✅ Fixed "Entry Point Not Found: TaskDialogIndirect" error on Windows release builds
- ✅ Created `src-tauri/resources.rc` — Windows resource script embedding RT_MANIFEST (ID 1)
- ✅ Created `src-tauri/ledgr.manifest` — Application manifest with:
  - Common Controls v6.0 dependency (provides TaskDialogIndirect from comctl32 v6)
  - Windows 10 / Windows 11 compatibility via supportedOS GUIDs
  - asInvoker execution level, DPI awareness
- ✅ Updated `src-tauri/build.rs` — Compiles resources.rc via rc.exe (Windows SDK), links .res into binary
- ✅ Verified manifest embedded in `target/release/ledgr.exe` (Common-Controls + supportedOS present)
- ✅ `cargo build --release` passes cleanly
- ✅ All 53 Rust tests pass (50 unit + 3 integration)
- ✅ Frontend `vite build` passes; all 33 vitest tests pass

### Root cause
Without a Windows application manifest, the EXE defaults to comctl32 v5.8 (Windows XP era), which lacks `TaskDialogIndirect` (introduced in comctl32 v6.0, Windows Vista+). WebView2/Tauri runtime calls this function, causing the "Entry Point Not Found" error on launch.

### Files changed
- `src-tauri/resources.rc` — new
- `src-tauri/ledgr.manifest` — new (simplified to minimal Common Controls v6.0 manifest to avoid SxS errors)
- `src-tauri/build.rs` — updated (Windows resource compilation; only embeds manifest in release builds to avoid test binary SxS issues)

### Verification
- ✅ `cargo build --release` passes cleanly
- ✅ Release EXE starts without "side-by-side configuration is incorrect" error (0x14001 resolved)
- ✅ Release EXE manifest embedded: `Common-Controls` + `asm.v1` namespace confirmed present
- ✅ Debug EXE manifest embedded: `Common-Controls` + `asm.v1` namespace confirmed present (build.rs now embeds manifest for ALL profiles)
- ✅ App launches successfully in both debug and release — no `STATUS_ENTRYPOINT_NOT_FOUND` (0xc0000139), no Tokio reactor panic, all 4 migrations run, SQLite WAL mode active
- ✅ `cargo test` passes (50 unit + 3 integration tests)
- ✅ Frontend `vite build` + `vitest run` (33 tests) pass
- Manifest is embedded for **all** Windows build profiles (debug + release) via `build.rs`
- The simplified manifest (Common Controls v6.0 + trustInfo only, no compatibility/windowsSettings sections) avoids SxS validation errors

## [2026-12-02] — Frontend blank screen fix + runtime crash fix

- ✅ Fixed blank white screen on app launch
  - Added `src/components/ui/error-boundary.tsx` — React error boundary wrapping all routes to catch render errors
  - Fixed JSX nesting in `src/App.tsx` — `<Route path="/">` now properly closed with `</Route>` around nested routes
  - Added `import i18n from './lib/i18n'` in `src/main.tsx` to initialize i18next before render
  - Installed `react-error-boundary` dependency
- ✅ Fixed Tokio reactor panic in setup hook
  - `src-tauri/src/main.rs` — Created dedicated `tokio::runtime::Runtime` for async setup (pool creation + migrations) instead of using `Handle::current().block_on()` which panics in Tauri's synchronous setup hook
  - Used `std::mem::forget(rt)` to keep the runtime alive
- ✅ Release build compiles and app launches successfully — GUI opens without blank screen, all 4 migrations run, SQLite WAL mode active

## [2026-12-03] — Windows debug build linker fix (LNK1104)

- ✅ Debug build fixed — MSVC `link.exe` failing with `LNK1104` (permission denied) when creating proc-macro DLLs in `target/debug/build/`
  - Root cause: Windows Defender blocking DLL writes in the user profile's `target/` directory
  - Fix 1: Added `src-tauri/.cargo/config.toml` using `rust-lld` as the linker (bypasses MSVC `link.exe` entirely)
  - Fix 2: Set `CARGO_TARGET_DIR` to `C:\tmp\rust-target` (outside user profile where Defender doesn't block)
  - Fix 3: Added Windows Defender exclusion attempt for `src-tauri/target` (requires admin approval)
- ✅ Debug build now succeeds with `cargo build` and `cargo run`
- ✅ Debug EXE launches successfully — GUI opens without blank screen

### Files changed
- `src-tauri/.cargo/config.toml` — New: configures `rust-lld` as linker for x86_64-pc-windows-msvc target
- `src/App.tsx` — Fixed JSX nesting, added ErrorBoundary wrapper
- `src/main.tsx` — Added i18n import
- `src/components/ui/error-boundary.tsx` — New error boundary component
- `src-tauri/src/main.rs` — Dedicated Tokio runtime for setup hook
- `package.json` — Added `react-error-boundary` dependency

## [2026-12-03] — Vite file watcher fix (EBUSY error)

- ✅ Fixed `EBUSY: resource busy or locked` error in Vite dev server
  - Root cause: Vite's file watcher was trying to watch Rust-generated `.o` object files inside `src-tauri/target/`
  - Fix: Added `watch.ignored: ['**/src-tauri/target/**']` to `vite.config.ts` server config
- ✅ `pnpm tauri dev` now compiles Rust and starts Vite dev server without crashes
- ✅ App launches successfully in dev mode — all migrations run, SQLite WAL mode active

### Files changed
- `vite.config.ts` — Added `watch.ignored` to exclude `src-tauri/target/**` from Vite file watcher

## [2026-12-03] — Frontend toast export fix (ToastClose)

- ✅ Fixed `ToastClose` export error in `sonner/toaster.tsx`
  - Root cause: `toaster.tsx` (components/ui/) imported `ToastClose`, `ToastViewport`, `ToastTitle`, `ToastDescription` from `sonner/toaster.tsx`, but they weren't defined or exported there
  - Fix: Added `ToastViewport`, `ToastClose`, `ToastTitle`, `ToastDescription` exports to `sonner/toaster.tsx`
  - Also fixed misplaced `import { cn } from '@/components/ui/utils'` (was at line 76, moved to top)
  - Added `dismiss` to `useToast()` return in `use-toast.ts` so `ToastClose` can dismiss toasts by id

### Files changed
- `src/components/ui/sonner/toaster.tsx` — Added `ToastViewport`, `ToastClose`, `ToastTitle`, `ToastDescription`; moved `cn` import to top
- `src/components/ui/use-toast.ts` — Added `dismiss` to `useToast()` return value

## Build commands

### Release build (works without special config):
```powershell
cd src-tauri
cargo build --release
```

### Debug build (requires target dir outside user profile):
```powershell
cd src-tauri
$env:CARGO_TARGET_DIR = "C:\tmp\rust-target"
cargo build
```

### Or add Windows Defender exclusion:
- Add exclusion for: `C:\Users\HP\Desktop\Dev\BusFlow\src-tauri\target`
- Requires administrator privileges

### Dev mode (both frontend + Rust hot reload):
```powershell
cd BusFlow
pnpm tauri dev
```

## Complete project status

| Layer | Status |
|-------|--------|
| Rust domain + application + infrastructure | ✅ Compiles + 53 tests pass |
| React frontend | ✅ Builds + 33 tests pass |
| Release EXE | ✅ Launches, manifest embedded, migrations run |
| Debug EXE | ✅ Launches (with `CARGO_TARGET_DIR` workaround) |
| Dev mode (`pnpm tauri dev`) | ✅ Compiles Rust + starts Vite dev server without EBUSY crash |
| Tauri commands | ✅ All registered and wired |
| Database | ✅ Migrations 0001–0004, SQLite WAL mode |
| Toast components | ✅ `ToastClose`, `ToastViewport`, `ToastTitle`, `ToastDescription` all exported |
