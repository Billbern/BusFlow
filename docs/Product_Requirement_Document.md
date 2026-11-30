# Project Documentation Set — v0.1

**Working title:** *[TBD — referred to throughout as "the App"]*
**Document set version:** 0.1 (MVP baseline)
**Status:** Draft for review. Every section is meant to be buildable from; open questions are flagged inline with `❓`.

---

## Part 0 — Document Index

| ID | Document | Purpose | Audience |
|---|---|---|---|
| PRD | Product Requirements | What to build and why | Everyone |
| ARCH | Architecture Specification | How the system is structured | Engineering |
| DB | Database Specification | The data model of record | Engineering |
| TRC | Traceability Specification | The core invariant set that defines the product | Everyone |
| API | Tauri Command Contract | How frontend and backend talk | Frontend + Backend |
| UX | UI/UX Specification | What the user sees and does | Design + Frontend |
| I18N | Internationalization Spec | Global-first requirements | Frontend + Product |
| SEC | Security, Backup & Integrity | Threat model + data protection | Backend + Product |
| LIC | Licensing & Activation | Business model mechanics | Backend + Business |
| ROAD | Development Roadmap | Sequence of milestones | Everyone |
| QA | Testing Strategy | What "done" means | QA + Engineering |
| GLO | Glossary | Domain vocabulary | Everyone |

**Reading order for a new contributor:** GLO → PRD → TRC → UX → ARCH → DB → API → the rest as needed.

**Document conventions:**
- IDs: `PRD-F1`, `ARCH-D3`, `DB-T7`, `TRC-R2`, `UX-S4` — stable, referenceable.
- Requirement keywords: **MUST** (v0.1 blocker), **SHOULD** (v0.1 desirable), **MAY** (v0.1+).
- Every non-trivial decision carries a one-line rationale. Decisions are logged in `ARCH-D` with `Status: accepted | proposed | superseded`.

---

# Part 1 — Product Requirements Document (PRD)

## 1.1 One-line pitch

> **The App is the traceability layer for small business transactions** — every quotation, invoice, receipt, payment, and stock movement is linked into a single audit trail that the owner can follow in either direction, offline, on a laptop.

## 1.2 Problem statement

Small business owners running on a laptop and no dedicated accounting staff lose track of three things daily:

1. **Money** — who owes them, how much, for what, and when it was last chased.
2. **Goods/services** — what left the shop, on which document, to whom, and whether it was paid for.
3. **Chain of custody** — the relationship between a quotation, the invoice it became, the payments against it, and the receipt issued.

Existing tools fall into three traps:
- **Ledger tools** (QuickBooks, Zoho Books) — correct but heavy, cloud-dependent, expensive, and designed for accountants.
- **Document tools** (invoice generators, template packs) — fast but amnesiac: documents are produced, not linked. No trace survives.
- **Spreadsheets** — flexible but fragile; links are manual and break on copy.

**The gap:** a lightweight, offline, desktop-native system where **traceability is the product**, not a report.

## 1.3 Target users

Global. Not localized to one country. The three primary personas below appear in every market we've explored.

| Persona | Context | Current tools | Traceability pain |
|---|---|---|---|
| **The Owner-Operator** (boutique, provision store, restaurant, salon) | 1–5 staff, one laptop at the counter, phone-tethered internet | Exercise book, receipt pad, WhatsApp | "Who owes me, and for what?" |
| **The Freelancer / Contractor** (design, trades, consulting) | Solo, laptop-primary, quote-heavy | Word/Excel templates, email | "Which quote became which invoice; did I get paid?" |
| **The Small Distributor** (wholesaler, supplier) | 3–20 staff, desktop PC, some inventory | Spreadsheets, paper goods-received notes | "Where did stock go, and to whom?" |

Secondary: bookkeepers serving multiple micro-businesses; multi-branch owners; export/import traders.

## 1.4 Jobs to be done (ranked)

| # | Job | Traceability angle |
|---|---|---|
| J1 | When I sell on credit, help me remember **who owes me** and what for. | Customer → documents → payments |
| J2 | When a customer asks "where's my stuff / what did I pay for?", help me answer in seconds. | Customer timeline |
| J3 | When I quote, let the quote become the invoice become the receipt **without re-typing**. | Document chain |
| J4 | When stock leaves the shelf, let me know **which customer has it** and whether it's been paid for. | Product trace |
| J5 | When something is wrong (a refund, a mistake, a dispute), let me see **exactly what happened and when**. | Audit log |
| J6 | When my laptop dies, let me lose nothing. | Encrypted backup |

## 1.5 Product principles

| ID | Principle | Consequence |
|---|---|---|
| P1 | **Traceability over feature count.** | Reject features that don't deepen the trace. |
| P2 | **Issued documents are immutable.** | Editing is achieved through linked corrections, never mutation. |
| P3 | **Every mutation is auditable.** | No write path exists outside the audit helper. |
| P4 | **Offline-first, always.** | The app fully functions without network. Cloud is optional. |
| P5 | **Global defaults, not country hacks.** | No hardcoded currency, tax, phone, or language. |
| P6 | **Local-language ready from day one.** | Every string externalized; CSS logical properties only. |
| P7 | **One screen, one job.** | Top-level navigation is shallow; depth comes from trace drill-down. |
| P8 | **The app is not the source of truth for the user — their records are.** | Export everything, always. Data is never locked in. |

## 1.6 Scope — v0.1 (MVP)

**In scope (all MUST unless marked):**

| Module | Included | Refs |
|---|---|---|
| Business profile & settings | Currency, locale, tax presets, payment labels, logo | PRD-F1 |
| Customer management | CRUD, timeline view, walk-in customer | PRD-F2 |
| Product / service management | CRUD, unit, price, stock-tracked flag | PRD-F3 |
| Document workflow | Quotation → Invoice → Receipt; immutability; void; convert | PRD-F4 |
| Line items | Per-line tax, discount | PRD-F4 |
| Payment posting | Append-only ledger; reversal | PRD-F5 |
| Stock movement ledger | In/out/adjust/reverse | PRD-F6 |
| Audit log | Every mutation writes an event; UI view | PRD-F7 |
| Trace views | Document chain, customer timeline, product trace | PRD-F8 |
| Universal search / trace bar | Cross-entity | PRD-F9 |
| PDF export + print + native share | Localized formatting; chain footer | PRD-F10 |
| Encrypted file backup / restore | `.appbk` archive | PRD-F11 |
| i18n framework | Strings externalized, RTL-safe CSS | PRD-F12 |
| First-run setup | ≤ 5 minutes to first document | PRD-F13 |

**Explicitly out of v0.1 (see ROAD for phasing):**
- Cloud/Google Drive backup
- QR phone companion
- Full inventory (multi-location, reorder points, barcodes)
- Expense tracking, petty cash
- Purchase orders / supplier ledger
- Multi-user, roles, permissions
- Advanced reports (P&L, aging beyond 90 days)
- Cloud sync, multi-device
- Mobile native apps

## 1.7 Functional requirements

### PRD-F1 — Business profile & settings
- **F1.1** On first run, the user MUST complete a setup flow (business name, currency, locale, timezone, optional logo). ❓ *Can setup be skipped with defaults derived from OS locale? — Proposed: yes, with a prompt before first document.*
- **F1.2** Currency MUST be selectable from ISO 4217. `Intl.NumberFormat` used for display.
- **F1.3** Tax presets MUST be user-definable (label + rate). Multiple presets supported. Default "No tax" exists.
- **F1.4** Payment method labels MUST be user-editable strings mapped to canonical methods.
- **F1.5** Logo, address, contact fields MUST appear on PDF documents.

### PRD-F2 — Customers
- **F2.1** CRUD on customers with soft delete.
- **F2.2** A single "Walk-in customer" record is auto-created and non-deletable. Quick-select on any document.
- **F2.3** Customer timeline view shows every document and payment in chronological order, both directions.
- **F2.4** Customer list shows current balance owed (derived).

### PRD-F3 — Products / services
- **F3.1** CRUD with soft delete. Fields: name, SKU (optional), default price, unit, `track_stock` flag.
- **F3.2** Products with `track_stock = false` still appear on documents but produce no stock movements.
- **F3.3** Product trace view shows every movement and every line item, both directions.
- **F3.4** Product list shows current cached stock (for tracked products) and last movement date.

### PRD-F4 — Documents
- **F4.1** Three document types: `quotation`, `invoice`, `receipt`. One shared `document` table. See DB.
- **F4.2** Document lifecycle: `draft` → `sent` (issued) → terminal (`accepted`/`rejected`/`expired` for quotes; `partial`/`paid`/`void` for invoices). See TRC-R1.
- **F4.3** Once issued, a document MUST NOT be editable. Mutations occur via void (with reason) or via a linked correction document.
- **F4.4** Quotation → Invoice conversion creates a new document with `parent_id` set. The quote becomes `converted` (derived state — has children).
- **F4.5** Invoice → Receipt: a receipt MAY be created explicitly (documenting a payment) OR auto-created when a payment is posted. ❓ *Proposed: auto-create by default; explicit override available.*
- **F4.6** Line items support per-line discount (absolute or percentage — ❓ *proposed: percentage, stored as `line_disc` real*) and per-line tax rate.
- **F4.7** Totals recompute server-side; client-submitted totals are never trusted.
- **F4.8** Document numbering is per-business, per-type, sequential, no gaps except for voids. Format `{prefix}-{0000}`.

### PRD-F5 — Payments
- **F5.1** A payment records cash-in. It is append-only. Reversal creates a new negative-amount payment with `reversed_by_id` on the original.
- **F5.2** Posting a payment MUST atomically: insert payment, update `document.amount_paid`, recompute status, write audit event, and (per F4.5) create a receipt document.
- **F5.3** Payment methods: `cash`, `card`, `bank_transfer`, `mobile_money`, `cheque`, `other`. Free-text note for specifics.

### PRD-F6 — Stock movements
- **F6.1** A movement is append-only. Reversal via `reversed_by_id`.
- **F6.2** Movement types: `in_purchase`, `in_return`, `in_adjustment`, `in_transfer`, `out_sale`, `out_damage`, `out_adjustment`, `out_transfer`.
- **F6.3** When a tracked product appears on an issued invoice, an `out_sale` movement is created atomically in the same transaction.
- **F6.4** `product.stock_qty` is a cache; MUST be recomputed in the same transaction as any movement.

### PRD-F7 — Audit log
- **F7.1** Every mutation to `business`, `customer`, `product`, `document`, `line_item`, `payment`, `stock_movement` writes exactly one `audit_event` row in the same transaction.
- **F7.2** Audit rows capture before/after JSON snapshots, actor, timestamp (UTC), and device origin.
- **F7.3** The audit log MUST be user-viewable (filterable by entity, time) and exportable.
- **F7.4** Audit rows are never deleted or edited. (See TRC-R5.)

### PRD-F8 — Trace views
- **F8.1** **Document chain view:** clicking any document shows its chain (quote ↔ invoice ↔ receipts), its goods (line items → stock movements), and its audit events.
- **F8.2** **Customer timeline view:** all documents and payments, chronological, every row clickable to its trace.
- **F8.3** **Product trace view:** all movements and line items, chronological, with links to documents/customers.
- **F8.4** No trace view is a dead end — every linked entity navigates to its own trace view.

### PRD-F9 — Universal search
- **F9.1** A persistent search box accepts doc numbers, customer names, product names, payment references, and amounts.
- **F9.2** Results grouped by entity type; each result navigates to its trace view.
- **F9.3** Search MUST function offline against the local DB (no network).

### PRD-F10 — PDF and export
- **F10.1** Documents render to PDF using the business's logo, currency formatting, locale formatting, and tax breakdown.
- **F10.2** A chain footer lists ancestors (e.g. "Converted from QTN-0012") and descendants if any.
- **F10.3** Sharing via OS native share sheet (WhatsApp, email, AirDrop, etc.) and "Save as PDF" both available.

### PRD-F11 — Backup & restore
- **F11.1** Export produces a single encrypted archive (`.appbk`) containing the full DB snapshot + attachments (logo) + a manifest with schema version.
- **F11.2** Restore validates manifest, schema version compatibility, and encryption before applying. On mismatch, it fails safely without touching the current DB.
- **F11.3** Backup reminder: app nudges after N days without backup (N configurable; default 7).

### PRD-F12 — Internationalization
- **F12.1** All UI strings live in locale JSON files. No string literals in components.
- **F12.2** All CSS uses logical properties (no `left`/`right`; use `inline-start`/`inline-end`).
- **F12.3** v0.1 ships English only. Framework must be in place for translation.

### PRD-F13 — First-run setup
- **F13.1** Target: install → first document shared in **< 5 minutes**.
- **F13.2** Setup offers OS-derived defaults for currency, locale, timezone; the user confirms or changes.
- **F13.3** A seeded "demo mode" with sample data is available and clearly separate from real data.

## 1.8 Non-functional requirements

| ID | Requirement | Target |
|---|---|---|
| NFR-1 | Cold start time (first window visible) | < 2.0 s on i3 / 4 GB RAM |
| NFR-2 | Warm navigation between screens | < 150 ms |
| NFR-3 | PDF generation (1 page) | < 1.5 s |
| NFR-4 | DB write latency (typical document issue) | < 50 ms |
| NFR-5 | App package size (installer) | < 30 MB |
| NFR-6 | Idle RAM | < 250 MB |
| NFR-7 | Crash-free sessions | > 99.5% |
| NFR-8 | Autosave recovery window (crash) | < 2 s of lost work |
| NFR-9 | Backup archive for 5,000 documents | < 20 MB |
| NFR-10 | Windows 10 1809+ and Windows 11 supported | MUST |
| NFR-11 | macOS 12+ | SHOULD |
| NFR-12 | Linux (Ubuntu 22.04 LTS, AppImage) | MAY |

## 1.9 Success metrics (v0.1 launch + 30 days)

| Metric | Target | Meaning |
|---|---|---|
| Time install → first document shared | < 5 min | Onboarding works |
| Day-7 retention | > 40% | Product fits routine |
| Users with ≥ 3 linked documents in one chain by day 7 | > 40% | Chain feature is used |
| Trace/search bar used within day 1 | > 30% | Traceability pain is real |
| Users opening audit log within day 7 | > 10% | Traceability visible enough to matter |
| Crash-free sessions | > 99.5% | Stability |
| NPS ≥ 30 at day 30 | — | Directional |

## 1.10 Risks & assumptions

| ID | Risk | Mitigation |
|---|---|---|
| R1 | Users perceive "traceability" as corporate jargon and ignore it. | Anchor UI in plain language ("Where did it go?", "Who owes you?"). Test copy in interviews. |
| R2 | Immutable documents frustrate users who expect to fix typos. | Clear void + correction flow with reason field; make correction obvious, not punitive. |
| R3 | Global-first scope delays launch. | v0.1 ships one locale; the *architecture* is global, not the *feature set*. |
| R4 | Offline + immutable = data loss risk if backup fails. | File-based backup is a v0.1 blocker; crash-safe autosave. |
| R5 | Single-writer DB becomes a bottleneck. | SQLite in WAL mode handles > 500 ops/s. Single-user desktop cannot saturate it. |
| R6 | PDF layout doesn't satisfy every jurisdiction's invoice requirements. | Templates are data-driven; add country-specific templates as variants. |
| R7 | Licensing/activation friction kills conversion. | Online activation once, generous grace period (14 days), fully offline after. |

## 1.11 Open questions

- ❓ Should receipts be auto-created on payment by default, or require an explicit action? (Proposed: auto.)
- ❓ Should the App auto-update, or prompt? (Proposed: prompt with release notes.)
- ❓ Do we ship a "demo mode" pre-populated with sample data? (Proposed: yes, toggleable.)
- ❓ Do we build line-item discounts as percentage or absolute? (Proposed: percentage, absolute shown as computed.)

---

# Part 2 — Architecture Specification

## 2.1 System context

```
┌─────────────────────────────────────────────────────────────┐
│                    USER'S DESKTOP MACHINE                    │
│                                                              │
│  ┌────────────────────────────────────────────────────────┐  │
│  │                 THE APP (Tauri 2)                      │  │
│  │                                                        │  │
│  │  ┌──────────────────────────────┐                      │  │
│  │  │  React + TS FRONTEND         │                      │  │
│  │  │  ─ screens, forms, trace UI  │                      │  │
│  │  └──────────────┬───────────────┘                      │  │
│  │                 │ Tauri IPC (invoke)                   │  │
│  │  ┌──────────────▼───────────────┐                      │  │
│  │  │  RUST BACKEND (single-writer)│                      │  │
│  │  │  ─ commands (thin)           │                      │  │
│  │  │  ─ core (business logic)     │                      │  │
│  │  │  ─ repos (SQL)               │                      │  │
│  │  │  ─ audit helper (mandatory)  │                      │  │
│  │  │  ─ pdf generator             │                      │  │
│  │  │  ─ backup/restore            │                      │  │
│  │  └──────────────┬───────────────┘                      │  │
│  │                 │                                       │  │
│  │  ┌──────────────▼───────────────┐                      │  │
│  │  │  SQLITE (local file, WAL)    │                      │  │
│  │  └──────────────────────────────┘                      │  │
│  │                                                        │  │
│  │  (reserved: local HTTP server for phone companion)     │  │
│  └────────────────────────────────────────────────────────┘  │
│                                                              │
│            │ file system (backups, PDFs, logo)               │
│            ▼                                                  │
│  ┌──────────────────────────────┐                             │
│  │  USER-CHOSEN BACKUP LOCATION │  (any: Drive, USB, folder)  │
│  └──────────────────────────────┘                             │
└─────────────────────────────────────────────────────────────┘

External (v1.1+): Google Drive API, Dropbox, etc. — never required for core use.
```

## 2.2 Technology stack

| Layer | Choice | Version pin | Rationale |
|---|---|---|---|
| Desktop shell | Tauri | 2.x | Small binary, native webview, Rust backend |
| UI | React | 18.x | Mature ecosystem; TS-first |
| Language (frontend) | TypeScript | 5.x strict | Type safety across IPC |
| Language (backend) | Rust | 1.78+ stable | Safety, performance, native |
| Styling | Tailwind CSS | 3.x | Utility-first, logical-property support |
| State (frontend) | Zustand | 4.x | Minimal, no boilerplate |
| Routing | React Router | 6.x | File-free route config |
| Forms | react-hook-form + zod | latest | Validation + typed schemas |
| i18n | i18next + react-i18next | latest | Mature; ICU plural support |
| DB | SQLite | bundled | Single-file, zero-config, local-first |
| DB driver | `sqlx` (async, compile-time checked) | 0.7.x | Type-checked SQL; migrations built in |
| PDF | `typst` (Rust) + custom templates | latest | Modern layout engine; no headless browser |
| QR (v1.1) | `qrcode` crate | latest | TBD |
| HTTP server (v1.1) | `axum` | 0.7.x | Same async runtime as Tauri |
| Encryption (backup) | `age` or AES-256-GCM via `ring` | latest | See SEC |
| Crypto (activation) | Ed25519 signatures | — | See LIC |
| Testing (Rust) | `cargo test`, `proptest` | — | Unit + property |
| Testing (TS) | Vitest + Testing Library | — | Unit + component |
| E2E | Playwright (Tauri test mode) or WebDriver | — | Critical paths |

## 2.3 Architectural decisions (ADR log)

| ID | Decision | Status | Rationale |
|---|---|---|---|
| AD-1 | Tauri over Electron | Accepted | Smaller binary; native webview; better fit for low-spec hardware |
| AD-2 | SQLite as sole local store; WAL mode; single writer | Accepted | Simplest correct model; adds phone companion without refactor |
| AD-3 | Rust owns all mutations; frontend is a view + command caller | Accepted | Enforces invariants (audit, immutability) at one layer |
| AD-4 | Audit written in the same DB transaction as the mutation | Accepted | Atomicity guarantees no unaudited state |
| AD-5 | Immutability after `issued_at`; corrections via linked docs | Accepted | Core product thesis; matches real bookkeeping |
| AD-6 | File-based encrypted backup in v0.1; cloud API deferred | Accepted | Removes OAuth surface; works with all clouds |
| AD-7 | i18n externalization from day one | Accepted | Global product; retrofitting is 10× cost |
| AD-8 | PDF via Typst, not headless Chromium | Accepted | Smaller footprint; faster; no JS-in-PDF surface |
| AD-9 | No ORM; hand-written SQL in `repos/` | Accepted | Traceability demands precise SQL; compile-time checks via sqlx |
| AD-10 | Reservation of `src-tauri/src/server/` for future phone companion | Accepted | Architectural hedge; no v0.1 code |
| AD-11 | Soft delete everywhere; never hard delete user data | Accepted | Preserves audit; matches traceability |
| AD-12 | Single-user model; multi-user is v1.2+ design, not implementation | Accepted | Ship faster; hooks left in schema (`actor`) |

## 2.4 Component breakdown

### Frontend (React + TS)

```
src/
├── main.tsx               — bootstrap; i18n init; Tauri detection
├── App.tsx                — router; app shell
├── routes/
│   ├── Setup.tsx          — first-run wizard
│   ├── Dashboard.tsx
│   ├── Documents/
│   │   ├── List.tsx
│   │   ├── New.tsx
│   │   ├── View.tsx        (trace: chain + goods + audit)
│   │   └── EditDraft.tsx
│   ├── Customers/
│   │   ├── List.tsx
│   │   ├── New.tsx
│   │   ├── Edit.tsx
│   │   └── Timeline.tsx    (trace)
│   ├── Products/
│   │   ├── List.tsx
│   │   ├── New.tsx
│   │   ├── Edit.tsx
│   │   └── Trace.tsx       (trace)
│   ├── Payments/
│   │   ├── New.tsx
│   │   └── List.tsx
│   ├── Search.tsx          — universal search
│   ├── Settings.tsx
│   └── Backup.tsx
├── components/
│   ├── ui/                 — Button, Input, Sheet, Toast, …
│   ├── trace/              — ChainView, AuditList, MovementList
│   ├── document/           — LineItemEditor, TotalsPanel, DocumentHeader
│   └── layout/             — AppShell, Sidebar, SearchBar
├── lib/
│   ├── api/                — one module per backend command domain
│   ├── types/              — generated by ts-rs from Rust structs
│   ├── i18n/               — locale JSON + init
│   └── format/             — Intl-based formatters
└── styles/
    └── globals.css         — Tailwind + tokens
```

### Backend (Rust + Tauri)

```
src-tauri/src/
├── main.rs                 — Tauri builder; DB init; command registration
├── state.rs                — AppState struct (Arc<Db>, config, etc.)
├── commands/               — THIN Tauri command handlers
│   ├── mod.rs
│   ├── business.rs
│   ├── customer.rs
│   ├── product.rs
│   ├── document.rs
│   ├── payment.rs
│   ├── stock.rs
│   ├── audit.rs
│   ├── trace.rs
│   ├── search.rs
│   ├── backup.rs
│   └── settings.rs
├── core/                   — pure business logic; unit-tested
│   ├── totals.rs
│   ├── numbering.rs
│   ├── status.rs           — state-machine guards
│   ├── immutability.rs     — reject post-issue edits
│   ├── reminder.rs
│   └── chain.rs            — quote→invoice→receipt construction
├── db/
│   ├── mod.rs              — Db struct; pool; max_connections = 1
│   ├── audit.rs            — write_audit() helper (mandatory)
│   ├── tx.rs               — helper: with_tx closure
│   ├── migrations/
│   │   ├── 0001_init.sql
│   │   ├── 0002_documents.sql
│   │   ├── 0003_ledgers.sql
│   │   └── 0004_views.sql
│   └── repos/              — SQL lives here
│       ├── business_repo.rs
│       ├── customer_repo.rs
│       ├── product_repo.rs
│       ├── document_repo.rs
│       ├── payment_repo.rs
│       ├── stock_repo.rs
│       ├── audit_repo.rs
│       ├── trace_repo.rs
│       └── search_repo.rs
├── pdf/
│   ├── mod.rs
│   ├── render.rs
│   └── templates/
│       └── default.typ     — Typst template
├── backup/
│   ├── mod.rs
│   ├── archive.rs          — .appbk format
│   └── crypto.rs           — encrypt/decrypt
├── i18n/                   — Locale data used by PDFs (dates, currency labels)
└── server/                 — RESERVED for phone companion (empty in v0.1)
    └── README.md
```

## 2.5 Data flow — the write path

**Every write follows this pattern. No exceptions.**

```
Frontend invoke("record_payment", {...})
    │
    ▼
commands::payment::record_payment()          ← validation only; no logic
    │
    ▼
let mut tx = db.pool().begin()               ← single connection
    │
    ▼
document_repo::apply_payment(&mut tx, ...)   ← repo: SQL + business rules
    ├── SELECT invoice FOR UPDATE (single conn → serialized)
    ├── core::status::validate_transition()
    ├── core::totals::recompute()
    ├── INSERT payment
    ├── UPDATE document (amount_paid, status)
    ├── INSERT receipt document (per F4.5)
    └── db::audit::write_audit(&mut tx, ...)  ← mandatory; helper enforces
    │
    ▼
tx.commit()
    │
    ▼
return Result<RecordedPayment, AppError>      ← typed; frontend updates UI
```

**Key invariants enforced here:**
- The audit row is written **inside** the same transaction. (TRC-R5)
- Immutability is enforced by `core::status::validate_transition()`. (TRC-R2)
- Totals are recomputed server-side. (PRD-F4.7)
- No mutation path exists outside `repos/`. (ARCH-D3)

## 2.6 Data flow — the read path

Reads do not require a transaction but do go through `repos/` for consistency:

```
Frontend invoke("trace_document", { documentId })
    → commands::trace::trace_document()
    → trace_repo::fetch_document_trace(pool, id)
    → returns { document, chain, line_items, stock_movements, audit_events }
    → Frontend renders DocumentChainView
```

Reads never mutate. Read-only commands do not write audit events.

## 2.7 Error model

All commands return `Result<T, AppError>`. `AppError` is a tagged enum:

```rust
pub enum AppError {
    NotFound { entity: &'static str, id: String },
    Validation { field: &'static str, reason: String },
    Immutable { doc_no: String, reason: &'static str },
    Conflict { reason: String },           // e.g. duplicate doc_no
    Io { message: String },
    Crypto { message: String },
    Internal { message: String },
}
```

Serialized to the frontend as `{ code, message, details? }`. Frontend maps `code` → localized message. No raw error text reaches the UI as user-facing copy.

## 2.8 Cross-cutting concerns

**Logging.** `tracing` crate. Levels: `error` (failures), `warn` (recoverable), `info` (lifecycle: startup, backup, restore), `debug` (dev only). Logs written to a rotating file in app data dir; size cap 10 MB. User-facing "Open logs folder" in Settings.

**Config.** `app_settings` table (see DB). No config files. Everything DB-backed so backup captures it.

**Secrets.** No secrets stored in v0.1 (offline). Backup encryption key derived from a user passphrase (see SEC). Activation token stored encrypted.

**Localization.** UI: `react-i18next`. PDFs: Rust-side locale lookups for currency formatting and date formatting (via `icu` crate or `chrono` + manual). Business locale drives both.

**Time.** All timestamps UTC. `business.timezone` stored as IANA name. "Today" / "this week" boundaries computed business-locally.

## 2.9 Extensibility points (planned, not built)

| Point | Where | Unlocks |
|---|---|---|
| Local HTTP server | `src-tauri/src/server/` | Phone companion; same repos called from axum handlers |
| Cloud backup provider | `src-tauri/src/backup/providers/` trait | Google Drive, Dropbox, OneDrive |
| Additional PDF templates | `src-tauri/src/pdf/templates/` | Country-specific layouts |
| Extra locales | `src/lib/i18n/locales/` | New languages |
| Additional entity types (POs, expense docs) | `document.type` CHECK extended | Purchases, expenses |
| Multi-user | `audit_event.actor` already exists | Roles, permissions |
| Multi-business | All tables already have `business_id` | Branch/multi-shop |

## 2.10 Build & distribution

- **Build:** GitHub Actions matrix — `windows-latest`, `macos-latest`, `ubuntu-22.04`.
- **Signing:** Windows Authenticode cert (obtain); macOS Developer ID + notarization (obtain).
- **Update channel:** Tauri updater, signed manifests; release notes fetched from a static file.
- **Installer:** NSIS on Windows, `.dmg` on macOS, `.AppImage`/`.deb` on Linux.
- **Crash reporting:** opt-in only (v1.1). v0.1: none.

## 2.11 Non-goals (architectural)

- No server-side component in v0.1.
- No web app in v0.1 (frontend is desktop-only).
- No plugin system in v0.1.
- No event sourcing (audit log is a record, not the source of truth).
- No ORM.

---

# Part 3 — Database Specification

## 3.1 Principles

| ID | Principle |
|---|---|
| DB-P1 | Every table (except `app_settings`) has `business_id` — multi-business is free later. |
| DB-P2 | All primary keys are UUIDv7 (time-sortable). |
| DB-P3 | All timestamps are UTC ISO-8601 text (`TEXT` column, `YYYY-MM-DDTHH:MM:SS.sssZ`). |
| DB-P4 | Soft delete (`deleted_at`) on user-visible entities; never on ledgers. |
| DB-P5 | Ledgers (`payment`, `stock_movement`, `audit_event`) are append-only. |
| DB-P6 | Money stored as `REAL` — **decision deferred**, see ❓ below. |
| DB-P7 | Foreign keys enabled (`PRAGMA foreign_keys = ON`). |
| DB-P8 | WAL mode; `synchronous = NORMAL`. |
| DB-P9 | All write transactions set `BEGIN IMMEDIATE` to avoid lock upgrades. |
| DB-P10 | Derived caches (`document.amount_paid`, `product.stock_qty`) are recomputed in the same transaction as any change to their source. |

> ❓ **DB-P6 decision needed:** `REAL` (float) vs `INTEGER` (minor units, e.g. cents). Recommendation: **`INTEGER` in minor units** for all monetary fields (`total_cents`, `amount_paid_cents`), with a per-business `currency_exponent` (usually 2, sometimes 0 or 3). This eliminates float rounding errors in financial records — non-negotiable for traceability integrity. **The schema below uses minor-unit INTEGER.** Please confirm; if you prefer `REAL`, tell me and I'll rewrite.

## 3.2 Entity relationships

```
business ──────┬── customer ──────────┐
               │                      │
               ├── product ───────────┼──────┐
               │                      │      │
               ├── document ──┬─ line_item ─┘
               │              │
               │              ├─ payment (postings)
               │              │
               │              └─ stock_movement (source/target)
               │
               ├── payment
               ├── stock_movement
               └── audit_event

document.parent_id ─── self-referential (quote → invoice → receipt)
```

## 3.3 Schema — full DDL

### Migration 0001 — core

```sql
-- PRAGMAs set at connection open, not here.

CREATE TABLE business (
  id                    TEXT PRIMARY KEY,
  name                  TEXT NOT NULL,
  legal_name            TEXT,
  logo_path             TEXT,
  address_line1         TEXT,
  address_line2         TEXT,
  city                  TEXT,
  state                 TEXT,
  postal_code           TEXT,
  country               TEXT,                          -- ISO 3166-1 alpha-2
  phone                 TEXT,
  email                 TEXT,
  website               TEXT,
  currency              TEXT NOT NULL DEFAULT 'USD',   -- ISO 4217
  currency_exponent     INTEGER NOT NULL DEFAULT 2,
  locale                TEXT NOT NULL DEFAULT 'en-US', -- BCP-47
  timezone              TEXT NOT NULL DEFAULT 'UTC',   -- IANA
  tax_presets_json      TEXT NOT NULL DEFAULT '[{"label":"No tax","rate":0}]',
  payment_labels_json   TEXT NOT NULL DEFAULT '{}',    -- {"mobile_money":"Mobile Money", ...}
  invoice_prefix        TEXT NOT NULL DEFAULT 'INV',
  receipt_prefix        TEXT NOT NULL DEFAULT 'RCP',
  quote_prefix          TEXT NOT NULL DEFAULT 'QTN',
  next_invoice_no       INTEGER NOT NULL DEFAULT 1,
  next_receipt_no       INTEGER NOT NULL DEFAULT 1,
  next_quote_no         INTEGER NOT NULL DEFAULT 1,
  created_at            TEXT NOT NULL,
  updated_at            TEXT NOT NULL,
  deleted_at            TEXT
);

CREATE TABLE customer (
  id            TEXT PRIMARY KEY,
  business_id   TEXT NOT NULL REFERENCES business(id) ON DELETE CASCADE,
  name          TEXT NOT NULL,
  phone         TEXT,
  whatsapp      TEXT,
  email         TEXT,
  address_line1 TEXT,
  address_line2 TEXT,
  city          TEXT,
  state         TEXT,
  postal_code   TEXT,
  country       TEXT,
  notes         TEXT,
  is_walkin     INTEGER NOT NULL DEFAULT 0,
  created_at    TEXT NOT NULL,
  updated_at    TEXT NOT NULL,
  deleted_at    TEXT
);
CREATE INDEX idx_customer_business ON customer(business_id, name) WHERE deleted_at IS NULL;
CREATE UNIQUE INDEX uq_walkin_per_business ON customer(business_id) WHERE is_walkin = 1;

CREATE TABLE product (
  id            TEXT PRIMARY KEY,
  business_id   TEXT NOT NULL REFERENCES business(id) ON DELETE CASCADE,
  name          TEXT NOT NULL,
  sku           TEXT,
  default_price_cents INTEGER NOT NULL DEFAULT 0,
  unit          TEXT NOT NULL DEFAULT 'pcs',
  track_stock   INTEGER NOT NULL DEFAULT 0,
  stock_qty     REAL NOT NULL DEFAULT 0,          -- cache; see DB-P10
  is_active     INTEGER NOT NULL DEFAULT 1,
  created_at    TEXT NOT NULL,
  updated_at    TEXT NOT NULL,
  deleted_at    TEXT
);
CREATE INDEX idx_product_business ON product(business_id, name) WHERE deleted_at IS NULL;
CREATE UNIQUE INDEX uq_product_sku ON product(business_id, sku) WHERE sku IS NOT NULL AND deleted_at IS NULL;
```

### Migration 0002 — documents

```sql
CREATE TABLE document (
  id                     TEXT PRIMARY KEY,
  business_id            TEXT NOT NULL REFERENCES business(id) ON DELETE CASCADE,
  type                   TEXT NOT NULL CHECK (type IN ('quotation','invoice','receipt')),
  doc_no                 TEXT NOT NULL,
  customer_id            TEXT REFERENCES customer(id) ON DELETE SET NULL,
  parent_id              TEXT REFERENCES document(id) ON DELETE SET NULL,
  issue_date             TEXT NOT NULL,
  due_date               TEXT,
  expiry_date            TEXT,
  currency               TEXT NOT NULL,
  currency_exponent      INTEGER NOT NULL DEFAULT 2,
  exchange_rate_to_base  REAL,                          -- null if same as business currency
  subtotal_cents         INTEGER NOT NULL DEFAULT 0,
  discount_cents         INTEGER NOT NULL DEFAULT 0,
  tax_cents              INTEGER NOT NULL DEFAULT 0,
  total_cents            INTEGER NOT NULL DEFAULT 0,
  amount_paid_cents      INTEGER NOT NULL DEFAULT 0,    -- cache; DB-P10
  status                 TEXT NOT NULL DEFAULT 'draft'
                         CHECK (status IN ('draft','sent','partial','paid','void',
                                           'accepted','rejected','expired')),
  notes                  TEXT,
  issued_at              TEXT,                          -- set on draft → sent; immutable after
  voided_at              TEXT,
  void_reason            TEXT,
  created_at             TEXT NOT NULL,
  updated_at             TEXT NOT NULL,
  deleted_at             TEXT,
  UNIQUE (business_id, type, doc_no)
);
CREATE INDEX idx_doc_business_type ON document(business_id, type, issue_date DESC) WHERE deleted_at IS NULL;
CREATE INDEX idx_doc_customer      ON document(business_id, customer_id, issue_date DESC) WHERE deleted_at IS NULL;
CREATE INDEX idx_doc_parent        ON document(parent_id);
CREATE INDEX idx_doc_outstanding   ON document(business_id, status)
  WHERE type = 'invoice' AND status IN ('sent','partial') AND deleted_at IS NULL;

CREATE TABLE line_item (
  id              TEXT PRIMARY KEY,
  document_id     TEXT NOT NULL REFERENCES document(id) ON DELETE CASCADE,
  product_id      TEXT REFERENCES product(id) ON DELETE SET NULL,
  position        INTEGER NOT NULL,
  description     TEXT NOT NULL,
  qty             REAL NOT NULL DEFAULT 1,
  unit_price_cents INTEGER NOT NULL DEFAULT 0,
  line_disc_pct   REAL NOT NULL DEFAULT 0,              -- 0..100
  line_tax_rate   REAL NOT NULL DEFAULT 0,              -- percent, e.g. 15.0
  line_tax_label  TEXT,                                 -- snapshot of the preset label
  line_total_cents INTEGER NOT NULL DEFAULT 0,          -- computed; see core::totals
  UNIQUE (document_id, position)
);
CREATE INDEX idx_line_document ON line_item(document_id, position);
CREATE INDEX idx_line_product  ON line_item(product_id) WHERE product_id IS NOT NULL;
```

### Migration 0003 — ledgers

```sql
CREATE TABLE payment (
  id                TEXT PRIMARY KEY,
  business_id       TEXT NOT NULL REFERENCES business(id) ON DELETE CASCADE,
  document_id       TEXT REFERENCES document(id) ON DELETE SET NULL,   -- the invoice paid
  receipt_id        TEXT REFERENCES document(id) ON DELETE SET NULL,   -- the receipt documenting it
  customer_id       TEXT REFERENCES customer(id),
  amount_cents      INTEGER NOT NULL,                                  -- positive = cash in; negative = reversal
  method            TEXT NOT NULL CHECK (method IN ('cash','card','bank_transfer','mobile_money','cheque','other')),
  method_note       TEXT,
  paid_at           TEXT NOT NULL,
  reversed_by_id    TEXT REFERENCES payment(id),
  reversed_at       TEXT,
  reversed_reason   TEXT,
  created_at        TEXT NOT NULL
);
CREATE INDEX idx_payment_invoice  ON payment(document_id) WHERE reversed_at IS NULL;
CREATE INDEX idx_payment_customer ON payment(business_id, customer_id, paid_at DESC);
CREATE INDEX idx_payment_business ON payment(business_id, paid_at DESC);

CREATE TABLE stock_movement (
  id                TEXT PRIMARY KEY,
  business_id       TEXT NOT NULL REFERENCES business(id) ON DELETE CASCADE,
  product_id        TEXT NOT NULL REFERENCES product(id),
  movement_type     TEXT NOT NULL CHECK (movement_type IN (
    'in_purchase','in_return','in_adjustment','in_transfer',
    'out_sale','out_damage','out_adjustment','out_transfer'
  )),
  qty               REAL NOT NULL,                                     -- signed
  unit_cost_cents   INTEGER,
  document_id       TEXT REFERENCES document(id) ON DELETE SET NULL,
  line_item_id      TEXT REFERENCES line_item(id) ON DELETE SET NULL,
  location_id       TEXT,                                              -- future
  occurred_at       TEXT NOT NULL,
  reversed_by_id    TEXT REFERENCES stock_movement(id),
  reversed_at       TEXT,
  reversed_reason   TEXT,
  note              TEXT,
  created_at        TEXT NOT NULL
);
CREATE INDEX idx_stock_product  ON stock_movement(business_id, product_id, occurred_at DESC) WHERE reversed_at IS NULL;
CREATE INDEX idx_stock_document ON stock_movement(business_id, document_id);

CREATE TABLE audit_event (
  id            TEXT PRIMARY KEY,
  business_id   TEXT NOT NULL,
  entity_type   TEXT NOT NULL CHECK (entity_type IN (
    'business','customer','product','document','line_item','payment','stock_movement'
  )),
  entity_id     TEXT NOT NULL,
  action        TEXT NOT NULL CHECK (action IN (
    'create','update','issue','void','delete','restore','reverse','convert','pay'
  )),
  actor         TEXT NOT NULL DEFAULT 'owner',
  before_json   TEXT,
  after_json    TEXT,
  note          TEXT,
  occurred_at   TEXT NOT NULL,
  device_origin TEXT NOT NULL DEFAULT 'desktop'
);
CREATE INDEX idx_audit_entity ON audit_event(business_id, entity_type, entity_id, occurred_at DESC);
CREATE INDEX idx_audit_time   ON audit_event(business_id, occurred_at DESC);

CREATE TABLE reminder_log (
  id           TEXT PRIMARY KEY,
  business_id  TEXT NOT NULL,
  customer_id  TEXT NOT NULL,
  document_id  TEXT NOT NULL,
  tone         TEXT,
  message      TEXT,
  sent_at      TEXT NOT NULL
);
CREATE INDEX idx_reminder_customer ON reminder_log(business_id, customer_id, sent_at DESC);

CREATE TABLE app_settings (
  key   TEXT PRIMARY KEY,
  value TEXT NOT NULL
);
-- Known keys: 'schema_version', 'last_backup_at', 'activation_json', 'onboarding_complete'
```

### Migration 0004 — views

```sql
CREATE VIEW v_outstanding AS
SELECT business_id, customer_id,
       SUM(total_cents - amount_paid_cents) AS owed_cents,
       COUNT(*) AS docs,
       MIN(issue_date) AS oldest_issue_date
FROM document
WHERE type = 'invoice'
  AND status IN ('sent','partial')
  AND deleted_at IS NULL
GROUP BY business_id, customer_id;

CREATE VIEW v_customer_timeline AS
SELECT business_id, customer_id, occurred_at, 'document' AS kind, id AS ref_id,
       doc_no AS label, type AS subkind, total_cents AS amount_cents
FROM document
WHERE customer_id IS NOT NULL AND deleted_at IS NULL
UNION ALL
SELECT business_id, customer_id, paid_at, 'payment', id, method, 'payment', amount_cents
FROM payment
WHERE customer_id IS NOT NULL AND reversed_at IS NULL;

CREATE VIEW v_product_trace AS
SELECT business_id, product_id, occurred_at, 'movement' AS kind, id AS ref_id,
       movement_type AS subkind, qty, document_id
FROM stock_movement WHERE reversed_at IS NULL
UNION ALL
SELECT d.business_id, li.product_id, d.issue_date, 'line_item', li.id, d.type, li.qty, d.id
FROM line_item li JOIN document d ON d.id = li.document_id
WHERE li.product_id IS NOT NULL AND d.deleted_at IS NULL;
```

## 3.4 Invariants (enforced where)

| ID | Invariant | Enforced by |
|---|---|---|
| DB-I1 | `document.doc_no` unique per (business, type) | UNIQUE index |
| DB-I2 | `document.status` ∈ allowed set | CHECK |
| DB-I3 | `payment.method` ∈ allowed set | CHECK |
| DB-I4 | `line_item.position` unique per document | UNIQUE |
| DB-I5 | `stock_movement.qty` signed consistently with `movement_type` | `core::stock::validate` (app layer) |
| DB-I6 | `document.amount_paid_cents` = Σ non-reversed payments for that document | Recomputed in `document_repo::recompute_paid` |
| DB-I7 | `product.stock_qty` = Σ non-reversed `stock_movement.qty` | Recomputed in `stock_repo::recompute_stock` |
| DB-I8 | Every mutation row has ≥ 1 audit_event | `db::audit::write_audit` mandatory helper — see TRC-R5 |
| DB-I9 | Issued documents are immutable | `core::status::validate_transition` + repo guard — see TRC-R2 |
| DB-I10 | Foreign keys always valid | `PRAGMA foreign_keys = ON` |

## 3.5 Migrations strategy

- **Tool:** `sqlx::migrate!` — migrations are `.sql` files in `db/migrations/` with numeric prefixes.
- **Direction:** forward-only. No down migrations in shipped code (they cause data risk). Reversals happen through app features, not schema.
- **Version recorded:** `PRAGMA user_version` (auto with sqlx) + `app_settings.schema_version`.
- **Backward compatibility rule:** every migration must be compatible with the immediately previous app version for **at least one release** — users upgrade late. This means additive changes only in `0.x.1` patches; breaking changes are reserved for minor bumps with a backup prompt.
- **Pre-migration backup:** the app MUST create a pre-migration backup (silent, encrypted, to app data dir) before applying a schema upgrade that could fail.

## 3.6 Seed data

On first run, insert:
- One `business` row (from setup wizard values).
- One `customer` row with `is_walkin = 1`, name `"Walk-in customer"` (translatable via i18n).
- One `product` row optional ("Sample item" only in demo mode).
- `app_settings`: `schema_version`, `onboarding_complete = false`.

## 3.7 Sample queries (used in repos)

**Trace a document (chain + goods + audit):**

```sql
-- Chain: ancestors + descendants
WITH RECURSIVE up AS (
  SELECT * FROM document WHERE id = ?1
  UNION ALL
  SELECT d.* FROM document d JOIN up ON up.parent_id = d.id
),
down AS (
  SELECT * FROM document WHERE parent_id = ?1
  UNION ALL
  SELECT d.* FROM document d JOIN down ON d.parent_id = down.id
)
SELECT * FROM up UNION SELECT * FROM down;
```

**Customer 360:**

```sql
SELECT * FROM v_customer_timeline
WHERE business_id = ?1 AND customer_id = ?2
ORDER BY occurred_at DESC;
```

**Search:**

```sql
-- Union across entity types; ranked by prefix match first.
SELECT 'document' AS kind, id, doc_no AS label, total_cents AS meta
FROM document
WHERE business_id = ?1 AND deleted_at IS NULL
  AND (doc_no LIKE ?2 || '%' OR doc_no LIKE '%' || ?2 || '%')
UNION ALL
SELECT 'customer', id, name, NULL
FROM customer
WHERE business_id = ?1 AND deleted_at IS NULL
  AND name LIKE '%' || ?2 || '%'
UNION ALL
SELECT 'product', id, name, default_price_cents
FROM product
WHERE business_id = ?1 AND deleted_at IS NULL
  AND name LIKE '%' || ?2 || '%'
LIMIT 50;
```

## 3.8 Backup format (`.appbk`)

```
┌──────────────────────────────────────────┐
│ MAGIC "APPBK\x01"                        │  8 bytes
│ FORMAT_VERSION u32                       │  4 bytes
│ SALT [16]                                │  16 bytes
│ NONCE [24]                               │  24 bytes (XChaCha20-Poly1305)
│ ────────────── encrypted payload ─────── │
│  ↓ plaintext:                            │
│  ┌────────────────────────────────────┐  │
│  │ MANIFEST (JSON)                    │  │
│  │  { app_version, schema_version,    │  │
│  │    created_at, business_id,        │  │
│  │    counts: {docs, customers,...} } │  │
│  ├────────────────────────────────────┤  │
│  │ DB SNAPSHOT (sqlite .db, VACUUM)   │  │
│  ├────────────────────────────────────┤  │
│  │ ATTACHMENTS (logo.png, etc.)       │  │
│  └────────────────────────────────────┘  │
│                                          │
│ AUTH TAG [16]                            │  last 16 bytes
└──────────────────────────────────────────┘

Key derivation: Argon2id(passphrase, salt) → 32-byte key
Cipher: XChaCha20-Poly1305 (or age crate format)
```

Restore validates: magic, version, tag → then applies to a *new* DB file, then swaps atomically on success.

---

# Part 4 — Traceability Specification

This is the keystone document. Every other document defers to it for the traceability invariants.

## 4.1 Definition

**Traceability** in the App means: for any of the five entities — **Customer, Product, Document, Payment, Stock movement** — the user can, in ≤ 3 clicks, see (a) every other entity it is linked to, (b) the full audit history of every mutation, and (c) walk the graph in either direction.

## 4.2 The five entities and their links

| Entity | Links to |
|---|---|
| **Customer** | Documents (as `customer_id`), Payments (as `customer_id`) |
| **Product** | Line items (as `product_id`), Stock movements (as `product_id`) |
| **Document** | Customer, parent/children (chain), Line items, Payments (as `document_id`), Stock movements (as `document_id`) |
| **Payment** | Document, Customer, Receipt (a document), Reversal (self) |
| **Stock movement** | Product, Document (source/target), Line item, Reversal (self) |

**Every link is a column, not a convention.** No joins implied by string matching. This is what makes trace queries honest.

## 4.3 Rules (binding)

### TRC-R1 — Lifecycle
- A document's `status` MUST transition only per this graph:
  ```
  draft ──issue──▶ sent ──pay──▶ partial ──pay──▶ paid
                    │
                    ├──void──▶ void      (any sent/partial → void)
                    │
                    └──[quotation only]
                         ├──accept──▶ accepted
                         ├──reject──▶ rejected
                         └──expire──▶ expired
  ```
- No other transition is allowed. Enforced in `core::status::validate_transition`.

### TRC-R2 — Immutability of issued documents
- Once `issued_at IS NOT NULL`, the following fields on `document` MUST NOT change: `doc_no`, `type`, `customer_id`, `parent_id`, `issue_date`, `due_date`, `expiry_date`, `currency`, `exchange_rate_to_base`, `subtotal_cents`, `discount_cents`, `tax_cents`, `total_cents`, `notes` (once sent).
- Line items of an issued document MUST NOT be created, edited, or deleted.
- Only allowed mutations on issued documents: `status` (per TRC-R1), `amount_paid_cents` (via payment posting), `voided_at`, `void_reason`, `updated_at`.
- Enforced in `core::immutability::check` called by `document_repo::update` and `line_item_repo::*`.

### TRC-R3 — Ledger append-only
- `payment` and `stock_movement` rows MUST NOT be updated except to set `reversed_by_id`, `reversed_at`, `reversed_reason`.
- Deleting a ledger row MUST be rejected at the repo layer.
- A reversal MUST create a new row with opposite sign (payments) or mirrored `movement_type` (stock), with `reversed_by_id` on the original pointing to the reversal.
- Only one reversal per row is allowed. Chained reversals use new rows.

### TRC-R4 — Derivations
- `document.amount_paid_cents` = Σ `payment.amount_cents` where `document_id = ?` AND `reversed_at IS NULL`. Recomputed inside every transaction that inserts or reverses a payment.
- `product.stock_qty` = Σ `stock_movement.qty` where `product_id = ?` AND `reversed_at IS NULL`. Recomputed inside every transaction that inserts or reverses a movement.
- Never accept client-supplied values for these fields.

### TRC-R5 — Mandatory audit
- Every mutation to `business`, `customer`, `product`, `document`, `line_item`, `payment`, `stock_movement` MUST write exactly one `audit_event` row **inside the same transaction**.
- The repo layer MUST NOT expose raw `INSERT`/`UPDATE`/`DELETE` on these tables. All writes go through functions that call `db::audit::write_audit`.
- `audit_event` rows MUST NOT be updated or deleted.
- Enforced by:
  1. Repo functions take `&mut Transaction<'_>` — they cannot commit alone.
  2. `write_audit` returns `Result<()>`. Any repo that skips it is caught by a test in `db/tests/audit_coverage.rs` that enumerates all public repo write functions and asserts each emits an audit row in its test.

### TRC-R6 — Soft delete
- User-visible entities (`customer`, `product`, `document`, `business`) use `deleted_at`, never hard delete.
- Queries filter `deleted_at IS NULL` by default.
- Restoring a soft-deleted entity is allowed and writes an audit event with `action = 'restore'`.

### TRC-R7 — No cross-business leakage
- Every SELECT and mutation filters on `business_id`. Tests assert this with a "cross-business isolation" matrix.

## 4.4 Trace views — formal spec

### TRC-V1 — Document chain view

**Input:** `document_id`.
**Output:** ordered structure containing:
- The document itself.
- `chain`: ancestors and descendants via `parent_id`, ordered by `issue_date`.
- `goods`: line items joined with their stock movements (if any).
- `audit`: all `audit_event` rows for this document, ordered `occurred_at ASC`.
- `payments`: all payments where `document_id = ?` (with reversal status).

**UX requirement:** every node (parent, child, payment, product) is clickable and navigates to its own trace view. (PRD-F8.4)

### TRC-V2 — Customer timeline view

**Input:** `customer_id`.
**Output:** `v_customer_timeline` rows, ordered `occurred_at DESC`.
**UX requirement:** every row clickable → the entity's trace view.

### TRC-V3 — Product trace view

**Input:** `product_id`.
**Output:**
- All `stock_movement` rows (with reversal status), ordered `occurred_at DESC`.
- All `line_item` rows joined with their parent document, ordered by `document.issue_date DESC`.
- Derived totals: `current_stock`, `all_time_sold_qty`, `all_time_revenue_cents`.
**UX requirement:** every row clickable → the document's trace view.

### TRC-V4 — Universal trace via search

**Input:** free text.
**Behavior:** runs `search_repo::search` (see DB §3.7), groups by entity type, each result clickable → trace view.
**Requirement:** no result set is a dead end.

## 4.5 Traceability test cases (binding for QA)

| ID | Test | Pass condition |
|---|---|---|
| TRC-T1 | Issue a quotation, convert to invoice, post 2 partial payments, auto-create 2 receipts. | The chain view of any one shows all 5 documents in `parent_id` chain; the invoice's `amount_paid_cents` = sum of payments; status = `paid`. |
| TRC-T2 | Post a payment, then reverse it. | Original payment shows `reversed_at`; `document.amount_paid_cents` decreases; status returns to `sent` or `partial`; audit log has two events; original payment row not deleted. |
| TRC-T3 | Attempt to edit an issued invoice. | Repo returns `AppError::Immutable`; no DB change; frontend shows a correction affordance (void or credit note) instead. |
| TRC-T4 | Insert stock `in_purchase` for 50 units, then `out_sale` on an issued invoice for 3 units, reverse the sale. | Product trace shows 3 movements; `stock_qty` ends at 50; the reversed movement is visibly marked reversed; original movement intact. |
| TRC-T5 | From the dashboard, click the "owed to you" number, select a customer, click a document, click a payment, click a receipt. | Each click navigates to a valid trace view; no dead ends; back button returns correctly. |
| TRC-T6 | Write an audit-coverage test that runs every public repo write function and asserts exactly one audit row per successful write and zero per failed write. | Test suite passes. |
| TRC-T7 | Cross-business query: with two businesses seeded, query every repo list function for business A and assert no rows with business B. | Zero leakage. |
| TRC-T8 | Kill the app process during a write transaction (chaos test). | On restart, either the transaction committed fully (with audit) or did not commit at all; no partial state; no audit row without its mutation. |

---

# Part 5 — Tauri Command Contract (API)

## 5.1 Conventions

- **Naming:** `snake_case` commands, `{entity}_{verb}` (e.g. `customer_create`, `document_issue`).
- **Payloads:** every command takes a single object with named fields; no positional args.
- **Return:** `Result<T, AppError>` — TS types generated by `ts-rs`.
- **IDs:** strings (UUIDv7). Timestamps: ISO-8601 UTC strings.
- **Money:** integers, minor units (cents), suffixed `_cents` everywhere in the wire format.
- **Empty results:** return typed empty collections, never `null` unless the semantic is "not found" (which is `AppError::NotFound`).

## 5.2 Domain commands (v0.1)

**Setup & business**
- `setup_complete(payload)` → `Business`
- `business_get()` → `Business`
- `business_update(payload)` → `Business`

**Customers**
- `customer_list(filter)` → `CustomerSummary[]`
- `customer_get(id)` → `Customer`
- `customer_create(payload)` → `Customer`
- `customer_update(id, payload)` → `Customer`
- `customer_soft_delete(id)` → `()`
- `customer_restore(id)` → `Customer`

**Products**
- `product_list(filter)` → `ProductSummary[]`
- `product_get(id)` → `Product`
- `product_create(payload)` → `Product`
- `product_update(id, payload)` → `Product`
- `product_soft_delete(id)` → `()`

**Documents**
- `document_list(filter)` → `DocumentSummary[]`
- `document_get(id)` → `Document` (draft only)
- `document_create(payload)` → `Document` (draft)
- `document_update_draft(id, payload)` → `Document` (rejected if `issued_at` set)
- `document_issue(id)` → `Document` (draft → sent; sets `issued_at`)
- `document_void(id, reason)` → `Document`
- `document_convert_to_invoice(quote_id)` → `Document`
- `document_export_pdf(id)` → `PathBuf` (returns path to generated PDF)

**Payments**
- `payment_post(payload)` → `{ payment, receipt, invoice }`
- `payment_reverse(id, reason)` → `{ original, reversal, invoice }`
- `payment_list(filter)` → `Payment[]`

**Stock**
- `stock_move(payload)` → `StockMovement`
- `stock_reverse(id, reason)` → `{ original, reversal, product }`
- `stock_list(filter)` → `StockMovement[]`

**Trace & search**
- `trace_document(id)` → `DocumentTrace`
- `trace_customer(id)` → `CustomerTrace`
- `trace_product(id)` → `ProductTrace`
- `search(query)` → `SearchResult[]`
- `audit_list(filter)` → `AuditEvent[]`

**Backup**
- `backup_export(passphrase, dest_path)` → `BackupInfo`
- `backup_restore(passphrase, src_path)` → `RestoreResult`
- `backup_status()` → `BackupStatus`

**Settings**
- `settings_get()` → `Settings`
- `settings_update(payload)` → `Settings`

## 5.3 Error codes (frontend maps to i18n)

| `code` | Meaning | UI behavior |
|---|---|---|
| `not_found` | Entity missing | Toast + navigate back |
| `validation` | Field error | Inline form error |
| `immutable` | Tried to edit issued doc | Show correction dialog |
| `conflict` | Duplicate number, etc. | Retry affordance |
| `io` | File system error | Show path, offer retry |
| `crypto` | Wrong passphrase, corrupt archive | Retry prompt |
| `internal` | Unexpected | Toast + "open logs" |

## 5.4 Wire types (excerpt)

```ts
type DocumentSummary = {
  id: string;
  type: 'quotation' | 'invoice' | 'receipt';
  docNo: string;
  issueDate: string;
  customerId: string | null;
  customerName: string;
  totalCents: number;
  amountPaidCents: number;
  status: DocumentStatus;
  parentId: string | null;
};

type DocumentTrace = {
  document: Document;
  chain: DocumentSummary[];
  lineItems: LineItem[];
  stockMovements: StockMovement[];
  payments: Payment[];
  audit: AuditEvent[];
};
```

Frontend types generated via `ts-rs` — no hand-written duplicates (see ARCH §2.4).

---

# Part 6 — UI/UX Specification

## 6.1 UX principles

| ID | Principle | Consequence |
|---|---|---|
| UX-1 | The dashboard answers "how much am I owed?" above all. | Outstanding number is the largest element. |
| UX-2 | Every list view is a doorway to a trace view. | Rows are clickable; row click = navigate to trace, not edit. |
| UX-3 | One screen, one job. | No modals stacked > 1 deep. Sidebar has ≤ 10 items. |
| UX-4 | Corrections are visible, not hidden. | Void and reverse buttons are present, explained, and logged. |
| UX-5 | Empty states teach. | Every list has a meaningful empty state with the next action. |
| UX-6 | Errors explain the next step. | No raw error text. Every error names the fix. |
| UX-7 | Plain language. | "Who owes you" not "Debtors aged report." |

## 6.2 Screen inventory

| ID | Screen | Route | Notes |
|---|---|---|---|
| UX-S1 | First-run setup | `/setup` | 3 steps max |
| UX-S2 | Dashboard | `/` | Hero: outstanding; recent activity |
| UX-S3 | Documents list | `/documents` | Filter by type/status/date |
| UX-S4 | Document create (draft) | `/documents/new` | Type selector at top |
| UX-S5 | Document view (trace) | `/documents/:id` | Chain + goods + audit |
| UX-S6 | Customers list | `/customers` | Balance owed per row |
| UX-S7 | Customer create/edit | `/customers/new`, `/customers/:id/edit` | |
| UX-S8 | Customer timeline (trace) | `/customers/:id` | |
| UX-S9 | Products list | `/products` | Stock qty per row |
| UX-S10 | Product create/edit | `/products/new`, `/products/:id/edit` | |
| UX-S11 | Product trace | `/products/:id` | |
| UX-S12 | Payment new | `/payments/new` | Pre-fills if launched from invoice |
| UX-S13 | Search | `/search` | Reachable from persistent bar |
| UX-S14 | Settings | `/settings` | Business, tax, payment labels, backup |
| UX-S15 | Backup | `/backup` | Export/restore + status |

## 6.3 Key flows

### Flow A — Install to first invoice (< 5 min target)

```
Launch
  → Welcome (Language / Currency / Timezone, OS-defaulted)
  → Business name + (optional) logo
  → "Create your first invoice" CTA (or "Explore with sample data")
  → Invoice draft (empty, one line item row visible)
      Customer quick-add inline ("Cash customer" preselected)
      Product quick-add inline (free-text description allowed)
  → Save → Issue → "Share PDF" / "Send via WhatsApp"
```

Measure each step. Target: Setup ≤ 90 s, invoice ≤ 120 s, share ≤ 30 s.

### Flow B — The trace drill (the demo that sells the idea)

```
Dashboard  [GH₵ 4,250 owed — 2 overdue]
  → click number → Customer list, sorted by owed
  → click customer → Timeline
  → click INV-0045 row → Document chain view
  → click QTN-0012 (parent) → Chain view for the quote
  → click RCP-0031 (child) → Chain view for the receipt
  → click product "Blue dress" → Product trace
  → click "sold on INV-0052" → Chain view for INV-0052
  → ... (never a dead end)
```

Every step reachable with a single click; back button restores prior view.

### Flow C — Correcting an issued invoice

```
Invoice view (issued, partial)
  → "Correct this invoice" menu
      → [Void invoice] (requires reason)
      → [Create credit note] (creates linked reversal document — v1.1)
      → [Adjust payment] (posts a reversal payment)
```

For v0.1: **Void** is available; **Credit note** is v1.1. UI shows both with "coming soon" on credit note.

## 6.4 Dashboard wireframe (as before, refined)

```
┌─────────────────────────────────────────────────────────┐
│ [logo]  Business name              [search 🔍]   [⚙]    │
├─────────────────────────────────────────────────────────┤
│                                                         │
│   OWED TO YOU                                           │
│   GH₵ 4,250        across 7 customers · 2 overdue       │
│   [ See who owes you → ]                                │
│                                                         │
│   ┌──────────────┬──────────────┬──────────────┐        │
│   │  New invoice │  New receipt │  New quote   │        │
│   └──────────────┴──────────────┴──────────────┘        │
│                                                         │
│   Recent                                                │
│   • INV-0042  Akosua Mensah  GH₵ 300  ⏳ 12 days late   │
│   • RCP-0031  Kojo Boateng   GH₵ 400  ✓ paid            │
│   • QTN-0012  Efua Owusu     GH₵ 950  ⏳ pending        │
│                                                         │
│   Today's sales  GH₵ 850   ·   This month  GH₵ 12,400   │
│                                                         │
└─────────────────────────────────────────────────────────┘
```

## 6.5 Component library (essential)

- `Button` (primary / secondary / ghost / destructive)
- `Input`, `MoneyInput` (respects currency exponent), `QuantityInput`
- `Sheet` (bottom sheet, mobile-safety; used for remine, confirm)
- `Dialog` (destructive confirmations only)
- `Toast` (transient, non-blocking)
- `Table` (sortable, filterable, row-click = navigate)
- `TraceChip` (small inline link to another trace view)
- `StatusPill` (draft / sent / partial / paid / void / accepted / rejected / expired)
- `EmptyState` (icon + copy + CTA)

## 6.6 Design tokens (starter)

| Token | Value | Notes |
|---|---|---|
| `--color-bg` | `#ffffff` / `#0f0f10` | Light / dark |
| `--color-fg` | `#0d0d0d` / `#f4f4f5` | |
| `--color-accent` | `#2563eb` | Primary CTA |
| `--color-danger` | `#dc2626` | Destructive |
| `--color-warning` | `#d97706` | Overdue |
| `--color-success` | `#059669` | Paid |
| `--radius-sm` | `6px` | |
| `--radius-md` | `10px` | |
| `--space-1..8` | `4, 8, 12, 16, 24, 32, 48, 64` | |
| `--font-sans` | System stack, locale-aware | |

All spacing via logical properties (`margin-inline-start`, etc.). No `left`/`right`.

## 6.7 Accessibility requirements

- **Keyboard:** every action reachable via keyboard. Tab order matches visual order. Escape closes sheets/dialogs.
- **Focus:** visible focus ring (`outline: 2px solid var(--color-accent)`).
- **Contrast:** WCAG 2.1 AA minimum. Test light + dark.
- **Screen readers:** semantic HTML; ARIA only where needed; every icon-only button has `aria-label`.
- **Reduced motion:** `prefers-reduced-motion` respected (no transitions).
- **Font scaling:** UI remains usable at 200% zoom.

## 6.8 Empty states (examples)

- **No customers yet:** "Add your first customer — or start with 'Cash customer' for walk-in sales. [Add customer] [Use Cash customer]"
- **No documents yet:** "Create your first invoice, receipt, or quotation. [Create invoice] [Create quote]"
- **No results in search:** "Nothing matched '{query}'. Try a customer name, product, or document number."

---

# Part 7 — Internationalization & Localization Specification

## 7.1 Strategy

- **UI strings:** i18next with `locales/en.json` (v0.1), all keys namespaced (`documents.new.title`).
- **RTL:** CSS logical properties only. `dir` attribute set on `<html>` from locale. Test with `ar` and `he`.
- **Numbers / currency / dates:** `Intl.NumberFormat`, `Intl.DateTimeFormat`, always passed business locale + currency.
- **PDF:** generated with locale-aware formatting using the same locale + currency (Rust-side via `icu` or preformatted values from frontend passed in).

## 7.2 Currency & money

- Storage: minor-unit integers; per-business `currency_exponent` (usually 2; JPY = 0, KWD = 3).
- Display: `Intl.NumberFormat(locale, { style: 'currency', currency }).format(amount / 10**exp)`.
- Cross-currency documents (v1.1): `exchange_rate_to_base` on the document; reports aggregate in base currency.

## 7.3 Tax

- User-defined **presets** (label + rate). No hardcoded country taxes.
- Per-line tax rate + label; `document.tax_cents` = sum of `line_total * rate`.
- PDF renders a tax breakdown when > 1 distinct rate is used.
- Country tax presets can be *suggested* during setup (optional v1.1 feature, not enforced).

## 7.4 Dates & time

- All storage UTC. Display in `business.timezone`.
- "Today" / "This week" / "This month" boundaries are business-local.
- Date format: `Intl.DateTimeFormat(locale, { dateStyle: 'medium' })`.
- Relative time ("3 days late") computed in business timezone.

## 7.5 Addresses & phone

- Address fields: `line1`, `line2`, `city`, `state`, `postal_code`, `country` (ISO alpha-2). No per-country validation.
- Phone stored as entered. A `country` hint enables formatting display when possible; not enforced.
- WhatsApp deep links: E.164 normalization at link time only, not at storage.

## 7.6 Locales shipped in v0.1

- `en` only. Framework ready for:
  - `fr`, `es`, `pt`, `ar`, `sw`, `hi`, `id`, `zh-Hans`, `ja`
  - Target: one additional locale by v1.0.

## 7.7 Translation workflow

- Keys in `src/lib/i18n/locales/{locale}.json`.
- Missing key → falls back to `en`; dev-mode logs a warning.
- CI check: every key in `en.json` present in every other locale (fails build on missing keys, not on extra).
- No translation strings in code.

---

# Part 8 — Security, Backup & Data Integrity Specification

## 8.1 Threat model (lightweight STRIDE)

| Threat | Asset | Mitigation |
|---|---|---|
| **Spoofing** — app run on someone else's machine | Business data | OS user isolation; encrypted backup requires passphrase |
| **Tampering** — audit log edited to hide fraud | Audit trail | Audit is append-only (TRC-R5); encrypted backup captures all rows |
| **Repudiation** — user denies a transaction | Transaction history | Immutable issued documents + audit trail |
| **Information disclosure** — backup stolen | Business/customer data | AES-256-GCM/XChaCha20 archive with Argon2id KDF |
| **Denial of service** — corrupt DB | Availability | Pre-migration backup; WAL; restore path |
| **Elevation** — phone companion abused (v1.1) | API | Scoped tokens; LAN-only binding; rate limits |

## 8.2 At-rest encryption

- **DB:** not encrypted at rest in v0.1 (the file lives in OS-protected app data dir). Encryption-at-rest is v1.1 (SQLCipher). Decision is deferred; risk accepted with backup encryption as the mitigation for the common loss case.
- **Backup:** encrypted (see §8.3).
- **Attachments** (logo): not encrypted in v0.1; they are non-sensitive by design (business logo).

## 8.3 Backup encryption

- Cipher: XChaCha20-Poly1305 (via `chacha20poly1305` crate) or `age` format.
- KDF: Argon2id (memory 64 MiB, iterations 3, parallelism 4 — adjust for low-spec hardware).
- Salt: 16 bytes random per backup; stored in archive header.
- User experience: user chooses a passphrase at first backup; the app remembers it (in OS keyring, if available) or asks each time.
- Failure mode: wrong passphrase → clear error; no partial restore; current DB untouched.

## 8.4 Restore safety

Restore MUST be atomic:
1. Decrypt archive to a temp file.
2. Validate manifest: schema version compatibility, business_id check (warn if different).
3. Open temp DB and run integrity check (`PRAGMA integrity_check`).
4. If OK: close the running DB, rename current DB to `.pre-restore-{timestamp}`, move temp DB into place, reopen.
5. If any step fails: original DB remains; error returned; temp file deleted.

Restore never overwrites the only good copy without a backup of the current state.

## 8.5 Crash safety

- **WAL mode** + `synchronous = NORMAL` provides crash durability for committed transactions.
- **Draft autosave:** the draft form saves to a `draft_documents` table (or a JSONB column in `app_settings`) every 2 s while typing; cleared on issue.
- **Startup recovery:** if a stale `-wal` file is present, SQLite recovers automatically. If the app crashed mid-transaction, the transaction is rolled back.
- **Backup reminder:** after 7 days without a backup, show a non-blocking banner on dashboard.

## 8.6 Update channel integrity

- Tauri updater verifies Ed25519 signatures on update manifests and binaries.
- Signing key kept offline; rotation documented in LIC.
- A failed signature check aborts the update with a clear message.

## 8.7 Data portability (a security posture, not a feature)

The app MUST never trap user data:
- Every document/PDF exportable.
- The full DB exportable via backup.
- An additional "Export all data as CSV" (v1.1) is planned but not required for v0.1.

## 8.8 Privacy

- No telemetry in v0.1.
- No network calls in v0.1 except the updater (optional, user-consented).
- No PII leaves the machine.

---

# Part 9 — Licensing & Activation Specification

## 9.1 Tiers

| Tier | Price (proposed) | Features |
|---|---|---|
| **Free** | 0 | Unlimited documents; ≤ 10 customers; ≤ 10 products; single backup |
| **Pro** | one-time (local pricing) | Unlimited everything; all trace views; multiple backups |
| **Pro + Updates** | annual | Pro + 12 months of updates |
| **Business** | per-seat | Multi-user (v1.2); priority support |

Prices localized at checkout; no hardcoded amounts in code.

## 9.2 Activation model

- **Online activation once, then fully offline.**
- Flow:
  1. User purchases → receives a license key by email.
  2. Enters key in app → app calls license server once (HTTPS) to validate → server returns a signed license file (Ed25519).
  3. License file stored encrypted in `app_settings`.
  4. Every subsequent launch validates the signature locally (offline).
- Grace period: 14 days if the license server is unreachable at first activation.
- Expiry: Pro-forever key has no expiry. Pro+Updates has an `updates_until` date in the signed payload; the app continues to run after expiry, just stops offering updates beyond that date.

## 9.3 Anti-piracy posture

- Don't over-engineer. The market is small-business owners who value the product. Frictionless beats uncrackable.
- No hardware fingerprinting (hostile to laptop replacement).
- No phone-home on every launch.
- Revocation list checked on license-server call only (never offline).
- Obfuscation of Rust binary is limited (Tauri ships native code, harder to read than Electron JS).

## 9.4 Update channel

- Static update manifest hosted on a CDN (S3 + CloudFront or equivalent).
- Signed with the same Ed25519 key used for licensing (or a separate key, documented).
- Release notes fetched from a plain-text file alongside the manifest.
- User controls: "Check for updates" (manual) or "auto-check, prompt to install" (default).

## 9.5 License key format

```
APP-XXXX-XXXX-XXXX-XXXX        (human-readable, base32, 20 chars of entropy)
```

Server-side table maps key → tier + optional `updates_until`. Signed license file returned to client is the durable artifact.

---

# Part 10 — Development Roadmap & Milestones

## 10.1 Phases

| Phase | Weeks | Deliverables | Gate |
|---|---|---|---|
| **0 — Validation** | 2 | 5–8 interviews; go/no-go on traceability pain | ≥ 3/6 express debt + trace pain; ≥ 3/6 say yes to a one-time price |
| **1 — Skeleton** | 2 | Tauri + React + SQLite boot; migrations 0001–0002; `business_get/update`; basic router | App opens to empty dashboard |
| **2 — Core documents** | 3 | Customer, product, document create/issue; PDF generation; immutability guard | Can create, issue, and PDF a document |
| **3 — Ledgers & trace** | 3 | Payment + stock ledgers; audit helper + audit-coverage test; trace views (chain, customer, product); universal search | All TRC-T1..T5 pass manually |
| **4 — Backup & polish** | 2 | Encrypted backup/restore; settings; onboarding flow; empty states; accessibility pass | Pass install → first invoice in < 5 min |
| **5 — Private beta** | 4 | Ship to 10–20 users; collect telemetry manually | ≥ 60% retention at week 2 |
| **6 — Public v1.0** | 4 | Licensing, signing, update channel, docs, launch | Paid conversions begin |

Total: ~16–20 weeks to public v1.0 at solo/small-team pace. **The MVP (v0.1) is delivered at the end of Phase 3** for internal use; Phase 4 makes it usable; Phase 5 proves it; Phase 6 monetizes it.

## 10.2 v0.1 Definition of Done

- All PRD-F requirements in scope satisfied.
- All TRC-T test cases pass.
- All DB invariants have at least one test each.
- Backup/restore round-trip verified.
- No P0/P1 bugs open.
- Install → first invoice in < 5 min verified with 3 external testers.

## 10.3 v1.1+ backlog (not in v0.1)

- Google Drive / Dropbox / OneDrive backup providers
- QR phone companion (uses `src-tauri/src/server/`)
- Credit notes / debit notes (formal correction documents)
- Expenses
- Purchase orders
- Full inventory (multi-location, reorder, barcodes)
- Additional locales
- Cloud sync
- Multi-user / roles
- Advanced reports
- CSV / JSON export
- Native macOS / Linux polish
- Telemetry (opt-in)
- SQLCipher at-rest encryption

---

# Part 11 — Testing & QA Strategy

## 11.1 Test pyramid

```
        ▲  E2E (Playwright) — 8 critical paths
       ╱ ╲
      ╱   ╲  Integration (Rust) — commands + repos + DB, against real SQLite
     ╱─────╲
    ╱       ╲  Unit (Rust + TS) — totals, status, immutability, formatting
   ╱─────────╲
```

**Targets:** Unit ≥ 80% line coverage in `core/`; integration ≥ 60% in `repos/`; E2E on 8 flows.

## 11.2 Critical E2E paths (must always pass)

1. First-run setup → create invoice → issue → export PDF.
2. Quote → convert to invoice → post payment → receipt auto-created.
3. Post payment → reverse → invoice status correct.
4. Stock in → invoice sale → stock out → reverse.
5. Trace drill: dashboard → customer → document → product → document.
6. Universal search → click result → correct trace.
7. Backup export → restore to fresh install → data identical.
8. Attempt to edit issued invoice → blocked with correct message.

## 11.3 Invariant tests (from TRC-R, bound to DB-I)

Each invariant has an explicit test. Refer to TRC-T1..T8 as the canonical set. New invariants must ship with a new test.

## 11.4 Property tests (Rust `proptest`)

- Totals: any sequence of line items + discounts + taxes yields `sum(line_totals) - discount + tax == document.total` within integer arithmetic.
- Payments: any sequence of postings + reversals on an invoice leaves `amount_paid >= 0` and `status ∈ allowed states`.
- Stock: any sequence of in/out/reverse movements leaves `stock_qty == Σ non-reversed qty` (trivially true by recompute, but tests the recompute).
- Money round-tripping: `formatCurrency(cents, exp)` parses back to the same cents.

## 11.5 Manual QA checklist (per release)

- [ ] Clean install on Windows 10 (fresh VM) and Windows 11.
- [ ] macOS 12 and 14.
- [ ] First-run setup with OS locale set to `fr-FR` (verify currency/date defaults).
- [ ] Crash recovery: kill during draft, reopen, draft restored.
- [ ] Backup/restore on a different machine.
- [ ] Screen reader smoke test (NVDA on Windows).
- [ ] Keyboard-only navigation through 5 primary screens.
- [ ] RTL pseudo-test (force `dir="rtl"` in dev, verify no layout breaks).
- [ ] 200% zoom, verify no clipping.

## 11.6 Beta program

- 10–20 users, mixed segments.
- Weekly check-in (15 min call) for the first 4 weeks.
- In-app "Send feedback" produces a log bundle (opt-in) the user can email.
- Success metric: 60% retention at week 2.

---

# Part 12 — Glossary

| Term | Definition |
|---|---|
| **Audit event** | One immutable record of a single mutation, with before/after snapshots, actor, and timestamp. |
| **Chain** | The linked sequence of documents via `parent_id`: quotation → invoice → receipt(s). |
| **Convert** | The action of turning a quotation into an invoice; creates a new document with `parent_id`. |
| **Document** | One of `quotation`, `invoice`, `receipt` — the user-facing artifact representing a transaction. |
| **Draft** | A document before `issued_at`; editable and deletable. |
| **Issued** | A document after `issued_at`; immutable (only void/correct allowed). |
| **Ledger** | An append-only table of historical facts: `payment`, `stock_movement`, `audit_event`. |
| **Line item** | One row on a document describing a product/service, quantity, price, discount, tax. |
| **Minor units** | Integer representation of money in the currency's smallest unit (e.g. cents). All money stored this way. |
| **Movement** | A single stock change: in (purchase, return, adjustment, transfer) or out (sale, damage, adjustment, transfer). |
| **Reversal** | An offsetting ledger entry that negates a previous entry without deleting it. |
| **Soft delete** | Setting `deleted_at` instead of removing a row; the row is hidden from default queries. |
| **Trace view** | A screen showing all linked entities and history for a given entity, both directions. |
| **Void** | Cancelling an issued document with a reason; the document stays, marked `void`. |
| **Walk-in customer** | A single auto-created customer record for cash sales without a named customer. |

---

# Part 13 — How to Use This Set

**If you are the developer starting now:**
1. Read GLO → PRD → TRC.
2. Set up the repo per ARCH §2.4.
3. Implement migrations 0001–0004 exactly as in DB §3.3.
4. Implement the audit helper (TRC-R5) **before** any repo functions — it's the keystone.
5. Implement `core::status` and `core::immutability` — the guards that make the product's promise true.
6. Build commands and repos in this order: business → customer → product → document (draft CRUD) → document (issue/void) → payment → stock → trace → search → backup.
7. Write the TRC-T tests **as you go** — they are acceptance criteria, not afterthoughts.

**If you are the product owner:**
1. Use PRD §1.5 (principles) as your veto list when features come up. "Does this deepen the trace?" is the question.
2. Track the metrics in PRD §1.9 weekly.
3. The TRC document is your promise to users — communicate it externally as the differentiator.

**Open decisions to resolve before build starts:**
- ❓ **DB-P6: money as `INTEGER` minor units (recommended) vs `REAL`.** Confirm.
- ❓ **PRD-F4.5: receipts auto-created on payment, or explicit?** Recommended auto.
- ❓ **PRD-F4.6: line discount as percentage (recommended) vs absolute.**
- ❓ **App name.** Needed before code signing / installer work.

---

**This document set is now sufficient to begin Phase 1.** When you're ready, tell me which piece to expand next — my suggestions in priority order: (1) the **audit helper + invariants module** as actual Rust code, (2) the **repo interfaces** as trait/function signatures, or (3) the **onboarding flow** wireframes and copy. Any of the twelve documents above can also be expanded to full implementation detail on request.
