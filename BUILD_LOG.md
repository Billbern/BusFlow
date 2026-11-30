# BusFlow Build Log

**Project:** BusFlow — Offline-first traceability layer for small business transactions  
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


## [2026-11-30] — React frontend implementation

- ✅ Fixed `package.json` — corrected `lucide-react` version from `^0.4.0` to `^0.404.0`
- ✅ Installed npm dependencies via pnpm
- ✅ Created `src/index.css` — Tailwind CSS with light/dark theme variables, logical properties ready
- ✅ Created `src/main.tsx` — App entry with QueryClientProvider, BrowserRouter, i18n init
- ✅ Created `src/App.tsx` — Route configuration with lazy-loaded components
- ✅ Created `src/lib/i18n/index.ts` — i18next initialization with English locale
- ✅ Created `src/lib/i18n/locales/en.json` — Complete English translations (all namespaces)
- ✅ Created `src/lib/api/client.ts` — Typed API client wrapping all Tauri commands
- ✅ Created `src/lib/format/index.ts` — Money, date, status formatting helpers
- ✅ Created `src/lib/query/hooks.ts` — React Query hooks for all domain entities
- ✅ Created `src/lib/store/useAppStore.ts` — Zustand store for theme, sidebar, business context
- ✅ Created `src/components/ui/utils.ts` — cn() utility class merger
- ✅ Created `src/components/ui/button.tsx` — CVA-based Button component
- ✅ Created `src/components/ui/input.tsx` — Input component
- ✅ Created `src/components/ui/use-toast.ts` — Toast hook and state management
- ✅ Created `src/components/ui/sonner/toaster.tsx` — Toast display component
- ✅ Created `src/components/ui/toaster.tsx` — Toast provider re-export
- ✅ Created `src/components/layout/AppShell.tsx` — Main layout with Sidebar + Header
- ✅ Created `src/components/layout/Sidebar.tsx` — Collapsible navigation sidebar
- ✅ Created `src/components/layout/Header.tsx` — Top header with theme toggle
- ✅ Created `src/components/common/StatusPill.tsx` — Document status badge
- ✅ Created `src/components/common/Money.tsx` — Currency-formatted money display
- ✅ Created `src/components/common/EmptyState.tsx` — Empty states for documents, customers, products
- ✅ Created `src/routes/Dashboard/index.tsx` — Dashboard with metrics, quick actions, recent activity
- ✅ Created `src/routes/Documents/index.tsx` — Documents list with search and status
- ✅ Created `src/routes/Documents/New.tsx` — Document creation with line items, draft/issue
- ✅ Created `src/routes/Documents/View.tsx` — Document trace view (chain, items, payments, audit)
- ✅ Created `src/routes/Customers/index.tsx` — Customers list with search
- ✅ Created `src/routes/Customers/New.tsx` — Customer creation form
- ✅ Created `src/routes/Customers/Timeline.tsx` — Customer timeline trace view
- ✅ Created `src/routes/Products/index.tsx` — Products list with stock indicators
- ✅ Created `src/routes/Products/New.tsx` — Product creation form
- ✅ Created `src/routes/Products/Trace.tsx` — Product trace view with movements
- ✅ Created `src/routes/Payments/New.tsx` — Payment posting form
- ✅ Created `src/routes/Search/index.tsx` — Universal search results page
- ✅ Created `src/routes/Setup/index.tsx` — First-run business setup wizard
- ✅ Created `src/routes/Settings/index.tsx` — Business settings page
- ✅ Created `src/routes/Backup/index.tsx` — Backup and restore page

### Next steps
1. ✅ TypeScript compilation verified (`tsc --noEmit` passes)
2. ✅ Vitest unit tests written and passing (17 format + 4 hooks + 4 money + 3 empty state + 5 status pill = 33 tests)
3. ✅ Playwright E2E test file created (`e2e/traceability.spec.ts`, 8 critical paths)
4. ⏳ Tauri CLI installation — network timeouts, retry when connectivity available
5. ⏳ PDF Typst integration — minimal PDF 1.4 generator works; Typst is enhancement
6. ⏳ Backup encryption — already implemented (APPBK format, Argon2id, AES-256-GCM)

### Completed this session
- ✅ `src/lib/format/index.test.ts` — 17 unit tests for formatting helpers
- ✅ `src/lib/query/hooks.test.tsx` — 4 unit tests for React Query hooks
- ✅ `src/components/common/StatusPill.test.tsx` — 5 component tests
- ✅ `src/components/common/Money.test.tsx` — 4 component tests
- ✅ `src/components/common/EmptyState.test.tsx` — 3 component tests (with i18n mock)
- ✅ `src/test/setup.ts` — Vitest setup with jsdom + react-i18next mock
- ✅ `vite.config.ts` — Added vitest config (jsdom environment, globals, setupFiles)
- ✅ `src/components/ui/button.tsx` — Fixed CVA import (cva instead of classVarianceAuthority)
- ✅ `src/lib/query/hooks.ts` — Fixed import path ('./client' → '../api/client')
- ✅ `e2e/traceability.spec.ts` — 8 critical traceability E2E test paths
- ✅ `src-tauri/src/application/services/document_service.rs` — Added `get_document_entity()` method
- ✅ `src-tauri/src/presentation/tauri_commands/pdf_cmd.rs` — Fixed to fetch and render actual document
- ✅ `src-tauri/src/infrastructure/backup/mod.rs` — Already complete (.appbk manifest, encryption, atomic restore)
- ✅ `src-tauri/src/infrastructure/backup/crypto.rs` — Already complete (APPBK format, Argon2id, AES-256-GCM)