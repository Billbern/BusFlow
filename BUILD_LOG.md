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
- `src-tauri/ledgr.manifest` — new
- `src-tauri/build.rs` — updated (Windows resource compilation)
