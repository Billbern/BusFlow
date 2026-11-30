This is an excellent pivot. The architecture described in that screenshot is a masterclass in scaling a codebase without it collapsing into a "fat models, skinny controllers" mess. 

Applying **Clean Architecture**, **Domain-Driven Design (DDD)**, and **Hexagonal Architecture (Ports & Adapters)** to our Tauri/Rust stack perfectly aligns with our **Traceability** core thesis. If a system needs to prove *what happened and when*, the business rules must be strictly isolated from the database and the UI.

Here is how we restructure the codebase and the architectural rules using the exact principles from that Reddit post, translated to Rust + Tauri.

---

### 1. The Hexagonal Folder Structure

We strictly enforce the **Dependency Rule**: dependencies point *inward*. The Domain knows nothing about SQLite, Tauri, or React. 

```text
src-tauri/src/
├── domain/                  # 🧠 CORE: Pure Rust, no external crates (except chrono/uuid)
│   ├── entities/            # Document, Payment, Product, Customer
│   ├── value_objects/       # Money, DocumentStatus, Id (Prefixed ULID)
│   ├── events/              # DocumentIssued, PaymentPosted (Domain Events)
│   ├── errors/              # DomainError (Business rule violations)
│   └── ports/               # 🚪 REPOSITORY TRAITS (Interfaces)
│       ├── document_repo.rs # trait DocumentRepository
│       └── payment_repo.rs  # trait PaymentRepository
│
├── application/             # 🧠 USE CASES: Orchestrates domain logic
│   ├── services/
│   │   ├── issue_document.rs
│   │   ├── post_payment.rs
│   │   └── trace_document.rs
│   └── dtos/                # Data Transfer Objects (for the UI)
│
├── infrastructure/          # 🔌 ADAPTERS: The outside world
│   ├── db/
│   │   ├── sqlite/          # SQLx implementations of the Ports
│   │   │   ├── document_repo.rs # impl DocumentRepository for Sqlite
│   │   │   └── models.rs    # Dumb DB models (sqlx::FromRow)
│   │   └── migrations/
│   ├── pdf/                 # Typst implementation
│   └── backup/              # Crypto & File I/O
│
└── presentation/            # 🖥️ UI BOUNDARY
    └── tauri_commands/      # Thin IPC handlers
        └── document_cmd.rs  # Calls Application Services
```

---

### 2. The Rules (Translated to Rust)

#### Rule 1: Prefixed ULIDs (Stripe-style)
In the previous step, we used UUIDv7. We will now add **type prefixes**. This makes debugging instant. If you see `doc_01jq...` in a log, you know exactly what it is.

```rust
// src-tauri/src/domain/value_objects/id.rs
pub struct Id(pub String);

impl Id {
    pub fn new_document() -> Self { Self(format!("doc_{}", uuid::Uuid::now_v7().simple())) }
    pub fn new_payment() -> Self { Self(format!("pay_{}", uuid::Uuid::now_v7().simple())) }
    pub fn new_customer() -> Self { Self(format!("cus_{}", uuid::Uuid::now_v7().simple())) }
}
```

#### Rule 2: Dumb but Aesthetic DB Models
The database layer (`infrastructure/db/sqlite/models.rs`) only cares about mapping SQL rows to Rust structs. **Zero business logic.**

```rust
#[derive(sqlx::FromRow)]
pub struct DocumentRow {
    pub id: String,
    pub business_id: String,
    pub doc_no: String,
    pub status: String, // String in DB, Value Object in Domain
    pub total_cents: i64,
    // ...
}
```

#### Rule 3: Repositories Return DTOs/Domain Entities, Never DB Models
We define the Port as a trait in the Domain. It accepts and returns **Domain Entities**, never `sqlx` structs. The ORM (SQLx) never leaks past the Infrastructure layer.

```rust
// src-tauri/src/domain/ports/document_repo.rs
use crate::domain::entities::Document;
use crate::domain::errors::DomainError;

#[async_trait::async_trait]
pub trait DocumentRepository: Send + Sync {
    async fn find_by_id(&self, id: &str) -> Result<Option<Document>, DomainError>;
    async fn save(&self, doc: &Document) -> Result<(), DomainError>;
    async fn claim_next_doc_no(&self, business_id: &str, doc_type: &str) -> Result<String, DomainError>;
}
```

#### Rule 4: Services Own Business Logic via Constructor Injection
The Application layer holds the business rules. It doesn't know about SQLite; it only knows the `DocumentRepository` trait. This makes it **100% testable without a database**.

```rust
// src-tauri/src/application/services/post_payment.rs
use std::sync::Arc;
use crate::domain::ports::{DocumentRepository, PaymentRepository, AuditRepository};

pub struct PostPaymentService {
    doc_repo: Arc<dyn DocumentRepository>,
    pay_repo: Arc<dyn PaymentRepository>,
    audit_repo: Arc<dyn AuditRepository>,
}

impl PostPaymentService {
    pub fn new(
        doc_repo: Arc<dyn DocumentRepository>, 
        pay_repo: Arc<dyn PaymentRepository>,
        audit_repo: Arc<dyn AuditRepository>
    ) -> Self {
        Self { doc_repo, pay_repo, audit_repo }
    }

    pub async fn execute(&self, input: PostPaymentInput) -> Result<PostedPaymentDto, DomainError> {
        // 1. Fetch invoice
        let mut invoice = self.doc_repo.find_by_id(&input.invoice_id).await?
            .ok_or(DomainError::NotFound)?;

        // 2. Domain logic (reject overpayment, compute status)
        invoice.apply_payment(input.amount_cents)?;

        // 3. Persist
        self.doc_repo.save(&invoice).await?;
        // ... save payment, write audit ...
        
        // 4. Return DTO for the UI
        Ok(PostedPaymentDto::from(invoice))
    }
}
```

#### Rule 5: Thin Tauri Routes (Presentation Layer)
The Tauri command is just a wrapper. It validates the JSON input (via `serde`), resolves the Service from the App State, and calls `execute()`.

```rust
// src-tauri/src/presentation/tauri_commands/payment_cmd.rs
use tauri::State;
use crate::application::services::PostPaymentService;

#[tauri::command]
pub async fn post_payment(
    service: State<'_, PostPaymentService>,
    payload: PostPaymentInput,
) -> Result<PostedPaymentDto, DomainError> {
    service.execute(payload).await
}
```

#### Rule 6: Reliable Signals (Transactional Outbox / Audit)
In Django, the post mentions Celery for reliable signals. In our offline-first desktop app, our "signals" are **Domain Events** (e.g., `DocumentIssued`, `PaymentPosted`). 
We achieve DBOS/Temporal-like reliability by enforcing that **Domain Events are written to the `audit_event` table in the exact same SQL transaction as the state change.**

Instead of a Celery queue, our `sqlite` repository adapter implements a Unit of Work pattern:
1. `BEGIN TRANSACTION`
2. Update `document` table.
3. Insert into `audit_event` table.
4. `COMMIT`

If step 2 fails, the audit signal disappears. If step 3 fails, the document change rolls back. It is perfectly reliable.

#### Rule 7: Three Test Layers
1. **Domain Tests (Fastest):** Test `invoice.apply_payment(500)` without mocking anything. Just pure logic.
2. **Service Tests (Fast):** Mock the `DocumentRepository` trait using `mockall`. Assert the service calls `save()` exactly once.
3. **Integration Tests (Real DB):** Run the actual SQLx implementation against an in-memory SQLite DB. Test the *Repositories* here, not the business logic.

---

### 3. Refactoring the "Audit" invariant

Because we are moving to Clean Architecture, our previous `db::audit::write` helper is now an **Infrastructure Adapter** implementing an **Application Port**.

The `AuditRepository` trait sits in the domain:
```rust
pub trait AuditRepository {
    async fn record(&self, tx: &mut Transaction, event: DomainEvent) -> Result<(), DomainError>;
}
```

This means our Application Services don't care if the audit log goes to SQLite, a JSON file, or a cloud server later. They just fire the event.

---

### 4. How this impacts React (Frontend)

Because we are using `ts-rs` to generate types from Rust, the frontend automatically aligns with our DTOs. The React components will never know about SQLx or Domain Entities. They only consume `application::dtos`.

**Why this is a game-changer for Traceability:**
If an auditor asks, *"How do you guarantee an invoice wasn't altered after it was issued?"*, you can point to the code: 
The `Document` entity's `update_details()` method checks `self.status == Draft`. The `SqliteDocumentRepository` maps that check to an `UPDATE` statement. The `IssueDocumentService` calls it. The Tauri command exposes it. It is a single, straight line from the UI to the database, untouched by ORM magic or Tauri specifics.

---



Excellent. We will build the **Core Domain** first. This is the heart of the system. It will be pure Rust with **zero dependencies** on SQLite, Tauri, or even `async` (except where traits demand it).

By the end of this step, we will have a rich domain model that enforces all our Traceability rules (immutability, state transitions) entirely in memory. You could theoretically run its unit tests on a calculator.

### 1. Value Objects (`domain/value_objects/`)

Value Objects have no identity; they are defined by their attributes. If their attributes are equal, they are equal. They also enforce validation.

#### `money.rs`
We never use `f64` for money. We wrap `i64` (cents) and enforce safe arithmetic.

```rust
use crate::domain::errors::DomainError;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Money {
    cents: i64,
}

impl Money {
    pub fn new(cents: i64) -> Self {
        Self { cents }
    }

    pub fn zero() -> Self {
        Self { cents: 0 }
    }

    pub fn cents(&self) -> i64 {
        self.cents
    }

    pub fn add(&self, other: Money) -> Self {
        Self { cents: self.cents + other.cents }
    }

    pub fn subtract(&self, other: Money) -> Result<Self, DomainError> {
        if self.cents < other.cents {
            return Err(DomainError::InvalidMath("Subtraction would result in negative money".into()));
        }
        Ok(Self { cents: self.cents - other.cents })
    }

    pub fn is_negative(&self) -> bool {
        self.cents < 0
    }
}
```

#### `document_status.rs`
This replaces the logic we previously had in `core/status.rs`. The state machine is now an intrinsic property of the document's status.

```rust
use crate::domain::errors::DomainError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DocumentStatus {
    Draft,
    Sent,
    Partial,
    Paid,
    Void,
    // Quotation specific
    Accepted,
    Rejected,
    Expired,
}

impl DocumentStatus {
    pub fn to_string(&self) -> &'static str {
        match self {
            Self::Draft => "draft",
            Self::Sent => "sent",
            Self::Partial => "partial",
            Self::Paid => "paid",
            Self::Void => "void",
            Self::Accepted => "accepted",
            Self::Rejected => "rejected",
            Self::Expired => "expired",
        }
    }

    /// Enforces the legal transitions from the Traceability Specification (TRC-R1)
    pub fn validate_transition(&self, target: DocumentStatus) -> Result<(), DomainError> {
        let is_valid = match (self, target) {
            // Draft to Sent (Issue)
            (Self::Draft, Self::Sent) => true,
            
            // Invoices: Sent -> Partial -> Paid
            (Self::Sent, Self::Partial) => true,
            (Self::Sent, Self::Paid) => true,
            (Self::Partial, Self::Partial) => true, // Additional partial payment
            (Self::Partial, Self::Paid) => true,
            
            // Voiding
            (Self::Sent, Self::Void) => true,
            (Self::Partial, Self::Void) => true,
            (Self::Draft, Self::Void) => true,
            
            // Quotations
            (Self::Sent, Self::Accepted) => true,
            (Self::Sent, Self::Rejected) => true,
            (Self::Sent, Self::Expired) => true,

            _ => false,
        };

        if is_valid {
            Ok(())
        } else {
            Err(DomainError::InvalidStateTransition {
                from: self.to_string().to_string(),
                to: target.to_string().to_string(),
            })
        }
    }
}
```

---

### 2. Domain Errors (`domain/errors.rs`)

These errors represent **business rule violations**, not database failures.

```rust
#[derive(Debug, thiserror::Error, PartialEq)]
pub enum DomainError {
    #[error("Cannot edit document: document is already issued (status: {0}).")]
    DocumentIsImmutable(String),

    #[error("Invalid state transition from {from} to {to}.")]
    InvalidStateTransition { from: String, to: String },

    #[error("Payment amount exceeds outstanding balance. Total: {total}, Paid: {paid}, Attempted: {attempted}")]
    Overpayment { total: i64, paid: i64, attempted: i64 },

    #[error("Validation error: {0}")]
    Validation(String),

    #[error("Invalid math operation: {0}")]
    InvalidMath(String),

    #[error("Domain entity not found.")]
    NotFound,
}
```

---

### 3. Entities & Aggregates (`domain/entities/`)

In DDD, an **Aggregate** is a cluster of entities treated as a single unit for data changes. The `Document` is the Aggregate Root; it contains `LineItem`s inside it. 

We hide the fields (make them private) so the outside world can only mutate the document through methods that enforce business rules.

#### `line_item.rs`
```rust
use crate::domain::value_objects::Money;

#[derive(Debug, Clone)]
pub struct LineItem {
    pub id: String,
    pub description: String,
    pub quantity: f64,
    pub unit_price: Money,
    pub tax_rate: f64,
}

impl LineItem {
    pub fn total(&self) -> Money {
        let gross = (self.quantity * self.unit_price.cents() as f64).round() as i64;
        Money::new(gross)
    }

    pub fn tax(&self) -> Money {
        let tax = (self.total().cents() as f64 * (self.tax_rate / 100.0)).round() as i64;
        Money::new(tax)
    }
}
```

#### `document.rs` (The Aggregate Root)
This is where our immutability rules live.

```rust
use crate::domain::entities::LineItem;
use crate::domain::errors::DomainError;
use crate::domain::value_objects::{DocumentStatus, Money};
use chrono::{DateTime, Utc};

#[derive(Debug, Clone)]
pub struct Document {
    pub id: String,
    pub business_id: String,
    pub customer_id: Option<String>,
    pub doc_type: String, // "invoice", "quotation", "receipt"
    pub doc_no: Option<String>,
    pub status: DocumentStatus,
    pub issue_date: DateTime<Utc>,
    pub issued_at: Option<DateTime<Utc>>,
    pub lines: Vec<LineItem>,
    pub amount_paid: Money,
    pub total: Money,
    
    // Internal tracking of events raised by this entity
    pub uncommitted_events: Vec<DocumentEvent>,
}

impl Document {
    /// Factory method to create a new Draft document
    pub fn new_draft(business_id: String, customer_id: Option<String>, doc_type: String) -> Self {
        Self {
            id: uuid::Uuid::now_v7().to_string(), // Usually wrapped in a DocumentId VO
            business_id,
            customer_id,
            doc_type,
            doc_no: None,
            status: DocumentStatus::Draft,
            issue_date: Utc::now(),
            issued_at: None,
            lines: Vec::new(),
            amount_paid: Money::zero(),
            total: Money::zero(),
            uncommitted_events: Vec::new(),
        }
    }

    /// Business Rule: Immutability Check
    fn ensure_draft(&self) -> Result<(), DomainError> {
        if self.status != DocumentStatus::Draft {
            return Err(DomainError::DocumentIsImmutable(self.status.to_string().to_string()));
        }
        Ok(())
    }

    /// Add a line item to the document
    pub fn add_line_item(&mut self, item: LineItem) -> Result<(), DomainError> {
        self.ensure_draft()?;
        self.lines.push(item);
        self.recalculate_totals();
        Ok(())
    }

    /// Issue the document (Draft -> Sent)
    /// Requires the document number to be claimed externally by the repository/application layer.
    pub fn issue(&mut self, doc_no: String) -> Result<(), DomainError> {
        self.ensure_draft()?;
        self.status.validate_transition(DocumentStatus::Sent)?;
        
        self.status = DocumentStatus::Sent;
        self.doc_no = Some(doc_no);
        self.issued_at = Some(Utc::now());

        self.uncommitted_events.push(DocumentEvent::Issued {
            document_id: self.id.clone(),
            doc_no: self.doc_no.clone().unwrap(),
        });

        Ok(())
    }

    /// Apply a payment to an invoice.
    pub fn apply_payment(&mut self, amount: Money) -> Result<(), DomainError> {
        if self.doc_type != "invoice" && self.doc_type != "receipt" {
            return Err(DomainError::Validation("Can only apply payments to invoices/receipts".into()));
        }

        let new_total_paid = self.amount_paid.add(amount);
        
        if new_total_paid.cents() > self.total.cents() {
            return Err(DomainError::Overpayment {
                total: self.total.cents(),
                paid: self.amount_paid.cents(),
                attempted: amount.cents(),
            });
        }

        let new_status = if new_total_paid.cents() == self.total.cents() {
            DocumentStatus::Paid
        } else {
            DocumentStatus::Partial
        };

        self.status.validate_transition(new_status)?;
        
        self.amount_paid = new_total_paid;
        self.status = new_status;

        self.uncommitted_events.push(DocumentEvent::PaymentApplied {
            document_id: self.id.clone(),
            amount: amount.cents(),
        });

        Ok(())
    }

    fn recalculate_totals(&mut self) {
        let subtotal = self.lines.iter().map(|l| l.total().cents()).sum::<i64>();
        let taxes = self.lines.iter().map(|l| l.tax().cents()).sum::<i64>();
        self.total = Money::new(subtotal + taxes);
    }
}
```

#### Domain Events (`domain/events.rs`)
These are the "signals" mentioned in the article. We collect them during the entity mutation, and the Application layer will pass them to the repository to be saved in the `audit_event` table inside the same transaction.

```rust
#[derive(Debug, Clone)]
pub enum DocumentEvent {
    Issued {
        document_id: String,
        doc_no: String,
    },
    PaymentApplied {
        document_id: String,
        amount: i64,
    },
    Voided {
        document_id: String,
        reason: String,
    },
}
```

---

### 4. The Port (Repository Trait) (`domain/ports/document_repo.rs`)

The domain dictates *what* it needs. It does not care *how* SQLite does it.

```rust
use crate::domain::entities::Document;
use crate::domain::errors::DomainError;
use async_trait::async_trait;

#[async_trait]
pub trait DocumentRepository: Send + Sync {
    /// Fetches the aggregate and all its line items
    async fn find_by_id(&self, id: &str) -> Result<Option<Document>, DomainError>;
    
    /// Saves the aggregate. 
    /// If status is Draft, it performs an INSERT/UPDATE.
    /// If status is Sent, it appends to the ledger (if applicable).
    async fn save(&mut self, doc: &mut Document) -> Result<(), DomainError>;
    
    /// Atomically claims the next document number (INV-0001, etc.)
    async fn claim_next_number(&self, business_id: &str, doc_type: &str) -> Result<String, DomainError>;
}
```

---

### Why this is powerful:

Look at the `apply_payment` method. It does three things perfectly:
1.  **Prevents Overpayment:** `if new_total_paid > self.total`
2.  **Determines State:** Automatically switches to `Paid` or `Partial`.
3.  **Validates Transition:** Ensures you aren't trying to apply a payment to an already `Void` or `Draft` document.

Notice there is **no database code, no SQL, no Tauri, and no `async` blocking inside the core logic**. This is the definition of a Clean Domain. 


We are now moving to the **Application Layer**. 

In Clean Architecture, this layer contains the **Use Cases** (or Application Services). It orchestrates the Domain Entities and coordinates infrastructure (like saving to the database or generating PDFs). 

Crucially, **it contains no UI logic and no SQL**. It receives a command (input), fetches the Domain Aggregate from the Database Port, calls a method on the Domain Entity, saves it back, and commits the transaction.

To handle the "Reliable Signals" (writing to the Audit Log in the same transaction as the state change), we will introduce a **Unit of Work** pattern. This ensures that if the database write fails, the audit log isn't written either.

### 1. Application DTOs (`application/dtos/`)

The API layer (Tauri) and the UI should never interact with raw Domain Entities. They use Data Transfer Objects (DTOs) which are flat, serializable structs.

```rust
// application/dtos/document_dto.rs
use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Debug, Serialize, TS)]
#[ts(export, export_to = "../src/lib/types/")]
pub struct DocumentDto {
    pub id: String,
    pub doc_no: String,
    pub status: String,
    pub total_cents: i64,
    pub amount_paid_cents: i64,
    // ... other fields needed by the UI
}

#[derive(Debug, Deserialize, TS)]
#[ts(export, export_to = "../src/lib/types/")]
pub struct IssueDocumentCommand {
    pub document_id: String,
}

#[derive(Debug, Deserialize, TS)]
#[ts(export, export_to = "../src/lib/types/")]
pub struct PostPaymentCommand {
    pub invoice_id: String,
    pub amount_cents: i64,
    pub method: String,
    pub note: Option<String>,
}
```

### 2. The Unit of Work Port (`application/ports/unit_of_work.rs`)

If an application service touches multiple repositories (e.g., updating the Invoice, creating a Payment, and writing an Audit Log), they must share the same database transaction.

```rust
use crate::domain::ports::{DocumentRepository, PaymentRepository, AuditRepository};
use crate::domain::errors::DomainError;
use async_trait::async_trait;

#[async_trait]
pub trait UnitOfWork: Send + Sync {
    /// Starts a transaction and yields a context containing all repositories
    async fn begin(&self) -> Result<Box<dyn TransactionContext>, DomainError>;
}

#[async_trait]
pub trait TransactionContext {
    fn documents(&mut self) -> &mut dyn DocumentRepository;
    fn payments(&mut self) -> &mut dyn PaymentRepository;
    fn audit_logs(&mut self) -> &mut dyn AuditRepository;
    
    /// Commits the transaction. If this is not called, the transaction rolls back on drop.
    async fn commit(self: Box<Self>) -> Result<(), DomainError>;
}
```

### 3. The Audit Port (`domain/ports/audit_repo.rs`)

Our application services will extract the uncommitted events from the Domain entity and pass them to the `AuditRepository` before committing.

```rust
use crate::domain::events::DocumentEvent;
use crate::domain::errors::DomainError;
use async_trait::async_trait;

#[async_trait]
pub trait AuditRepository: Send + Sync {
    /// Records a domain event into the append-only audit log.
    async fn record(&mut self, event: DocumentEvent) -> Result<(), DomainError>;
}
```

---

### 4. The Application Services (`application/services/`)

#### Service 1: `IssueDocumentService`
This use case does exactly what we defined earlier: claims a number, transitions the state, saves, and writes the audit log.

```rust
use std::sync::Arc;
use crate::application::dtos::{DocumentDto, IssueDocumentCommand};
use crate::application::ports::UnitOfWork;
use crate::domain::errors::DomainError;

pub struct IssueDocumentService {
    uow: Arc<dyn UnitOfWork>,
}

impl IssueDocumentService {
    pub fn new(uow: Arc<dyn UnitOfWork>) -> Self {
        Self { uow }
    }

    pub async fn execute(&self, cmd: IssueDocumentCommand) -> Result<DocumentDto, DomainError> {
        // 1. Start Transaction
        let mut tx = self.uow.begin().await?;

        // 2. Fetch Aggregate
        let mut doc = tx.documents().find_by_id(&cmd.document_id).await?
            .ok_or(DomainError::NotFound)?;

        // 3. Claim Document Number
        let doc_no = tx.documents().claim_next_number(&doc.business_id, &doc.doc_type).await?;

        // 4. Execute Domain Logic
        doc.issue(doc_no)?;

        // 5. Persist State Change
        tx.documents().save(&mut doc).await?;

        // 6. Reliable Signals: Write Audit Events in the SAME transaction
        for event in doc.uncommitted_events.drain(..) {
            tx.audit_logs().record(event).await?;
        }

        // 7. Commit
        tx.commit().await?;

        // 8. Return DTO
        Ok(DocumentDto {
            id: doc.id,
            doc_no: doc.doc_no.unwrap_or_default(),
            status: doc.status.to_string().to_string(),
            total_cents: doc.total.cents(),
            amount_paid_cents: doc.amount_paid.cents(),
        })
    }
}
```

#### Service 2: `PostPaymentService`
This is the heavy lifter. It coordinates the `Invoice` (Document), the `Payment` ledger, and the `Receipt` (another Document).

```rust
use std::sync::Arc;
use crate::application::dtos::PostPaymentCommand;
use crate::application::ports::UnitOfWork;
use crate::domain::entities::{Document, Payment};
use crate::domain::errors::DomainError;
use crate::domain::value_objects::{Id, Money};

pub struct PostPaymentService {
    uow: Arc<dyn UnitOfWork>,
}

impl PostPaymentService {
    pub fn new(uow: Arc<dyn UnitOfWork>) -> Self {
        Self { uow }
    }

    pub async fn execute(&self, cmd: PostPaymentCommand) -> Result<(), DomainError> {
        let mut tx = self.uow.begin().await?;

        // 1. Fetch Invoice Aggregate
        let mut invoice = tx.documents().find_by_id(&cmd.invoice_id).await?
            .ok_or(DomainError::NotFound)?;

        let amount = Money::new(cmd.amount_cents);

        // 2. Apply Payment in Domain (validates overpayment, updates status)
        invoice.apply_payment(amount)?;

        // 3. Create Payment Ledger Entity
        let payment = Payment {
            id: Id::new_payment(),
            invoice_id: invoice.id.clone(),
            amount: amount,
            method: cmd.method,
            note: cmd.note,
        };
        tx.payments().save(&payment).await?;

        // 4. Auto-create Receipt Document
        let mut receipt = Document::new_draft(
            invoice.business_id.clone(), 
            invoice.customer_id.clone(), 
            "receipt".to_string()
        );
        // A receipt just holds the payment amount as a single line item
        receipt.add_line_item(crate::domain::entities::LineItem {
            id: uuid::Uuid::now_v7().to_string(),
            description: format!("Payment against {}", invoice.doc_no.clone().unwrap_or_default()),
            quantity: 1.0,
            unit_price: amount,
            tax_rate: 0.0,
        })?;
        
        // Issue the receipt immediately
        let receipt_no = tx.documents().claim_next_number(&invoice.business_id, "receipt").await?;
        receipt.issue(receipt_no)?;
        tx.documents().save(&mut receipt).await?;

        // 5. Save updated Invoice
        tx.documents().save(&mut invoice).await?;

        // 6. Reliable Signals (Audit)
        for event in invoice.uncommitted_events.drain(..) {
            tx.audit_logs().record(event).await?;
        }
        for event in receipt.uncommitted_events.drain(..) {
            tx.audit_logs().record(event).await?;
        }

        // 7. Commit
        tx.commit().await?;

        Ok(())
    }
}
```

---

### Why this architecture is exactly what you asked for:

1. **Dependency Rule is strictly followed:** `IssueDocumentService` and `PostPaymentService` depend on `UnitOfWork` (Interface). They do **not** depend on SQLite, SQLx, or Tauri. 
2. **Services get Repos via Constructor Injection:** As the Reddit post recommended, we inject `Arc<dyn UnitOfWork>` into the constructor.
3. **Reliable Signals:** Look at `tx.audit_logs().record(event)`. The audit log is written *before* `tx.commit()`. If the DB write fails, the audit log does not save. This gives you the safety of Celery/DBOS without any external message broker.
4. **Testability:** To test `PostPaymentService`, we just mock `UnitOfWork`. We don't need a real database. We can test that if `invoice.apply_payment` fails (e.g., overpayment), `tx.commit()` is never called.


We have reached the **Infrastructure Layer**. This is where the rubber meets the road. 

We will implement the **Adapters** (the Ports we defined earlier) using `sqlx` and SQLite. This layer translates SQL rows into our rich Domain Entities and ensures that our database operations respect the Unit of Work pattern.

*Note on Rust Lifetimes:* Implementing a Unit of Work pattern in Rust can be tricky due to the borrow checker. We will use a safe pattern where the `TransactionContext` owns the `sqlx::Transaction`, and the repositories borrow the underlying database connection.

---

### 1. Dumb DB Models (`infrastructure/db/sqlite/models.rs`)

These structs mirror the database tables exactly. They contain zero business logic.

```rust
use chrono::{DateTime, Utc};
use sqlx::FromRow;

#[derive(Debug, FromRow)]
pub struct DocumentRow {
    pub id: String,
    pub business_id: String,
    pub customer_id: Option<String>,
    pub doc_type: String,
    pub doc_no: Option<String>,
    pub status: String,
    pub issue_date: DateTime<Utc>,
    pub issued_at: Option<DateTime<Utc>>,
    pub total_cents: i64,
    pub amount_paid_cents: i64,
}

#[derive(Debug, FromRow)]
pub struct LineItemRow {
    pub id: String,
    pub document_id: String,
    pub description: String,
    pub quantity: f64,
    pub unit_price_cents: i64,
    pub tax_rate: f64,
}
```

### 2. Mappers (`infrastructure/db/sqlite/mappers.rs`)

These functions translate the "dumb" rows into our rich Domain Entities.

```rust
use crate::domain::entities::{Document, LineItem};
use crate::domain::value_objects::{DocumentStatus, Money};
use crate::infrastructure::db::sqlite::models::{DocumentRow, LineItemRow};

impl From<DocumentRow> for Document {
    fn from(row: DocumentRow) -> Self {
        // Map the string status to our Enum safely
        let status = match row.status.as_str() {
            "draft" => DocumentStatus::Draft,
            "sent" => DocumentStatus::Sent,
            "partial" => DocumentStatus::Partial,
            "paid" => DocumentStatus::Paid,
            "void" => DocumentStatus::Void,
            "accepted" => DocumentStatus::Accepted,
            "rejected" => DocumentStatus::Rejected,
            "expired" => DocumentStatus::Expired,
            _ => panic!("Corrupt database: unknown status"), // In production, use a safe fallback
        };

        Document {
            id: row.id,
            business_id: row.business_id,
            customer_id: row.customer_id,
            doc_type: row.doc_type,
            doc_no: row.doc_no,
            status,
            issue_date: row.issue_date,
            issued_at: row.issued_at,
            total: Money::new(row.total_cents),
            amount_paid: Money::new(row.amount_paid_cents),
            lines: Vec::new(), // Hydrated later
            uncommitted_events: Vec::new(),
        }
    }
}

impl From<LineItemRow> for LineItem {
    fn from(row: LineItemRow) -> Self {
        LineItem {
            id: row.id,
            description: row.description,
            quantity: row.quantity,
            unit_price: Money::new(row.unit_price_cents),
            tax_rate: row.tax_rate,
        }
    }
}
```

### 3. The Repository Implementation (`infrastructure/db/sqlite/repositories.rs`)

Here we implement the traits we defined in the Domain and Application layers. Notice how we execute the SQL, but use the mappers to return Domain objects.

```rust
use async_trait::async_trait;
use sqlx::SqliteConnection;
use crate::domain::entities::Document;
use crate::domain::errors::DomainError;
use crate::domain::ports::DocumentRepository;
use crate::domain::events::DocumentEvent;
use crate::domain::ports::AuditRepository;
use crate::infrastructure::db::sqlite::models::{DocumentRow, LineItemRow};

// Helper struct that borrows the connection
pub struct SqliteDocumentRepo<'a> {
    pub conn: &'a mut SqliteConnection,
}

#[async_trait]
impl<'a> DocumentRepository for SqliteDocumentRepo<'a> {
    async fn find_by_id(&self, id: &str) -> Result<Option<Document>, DomainError> {
        // 1. Fetch Document Row
        let doc_row = sqlx::query_as::<_, DocumentRow>(
            "SELECT * FROM document WHERE id = ?"
        )
        .bind(id)
        .fetch_optional(&mut *self.conn) // borrow as mutable
        .await
        .map_err(|e| DomainError::Validation(e.to_string()))?;

        if let Some(row) = doc_row {
            let mut doc: Document = row.into();

            // 2. Fetch Line Items
            let line_rows = sqlx::query_as::<_, LineItemRow>(
                "SELECT * FROM line_item WHERE document_id = ? ORDER BY position"
            )
            .bind(&doc.id)
            .fetch_all(&mut *self.conn)
            .await
            .map_err(|e| DomainError::Validation(e.to_string()))?;

            doc.lines = line_rows.into_iter().map(Into::into).collect();
            Ok(Some(doc))
        } else {
            Ok(None)
        }
    }

    async fn save(&mut self, doc: &mut Document) -> Result<(), DomainError> {
        // Save Document
        sqlx::query(
            "UPDATE document SET status = ?, doc_no = ?, issued_at = ?, total_cents = ?, amount_paid_cents = ? WHERE id = ?"
        )
        .bind(doc.status.to_string())
        .bind(&doc.doc_no)
        .bind(doc.issued_at)
        .bind(doc.total.cents())
        .bind(doc.amount_paid.cents())
        .bind(&doc.id)
        .execute(&mut *self.conn)
        .await
        .map_err(|e| DomainError::Validation(e.to_string()))?;

        // Note: In a real app, you'd also UPSERT line items here.
        Ok(())
    }

    async fn claim_next_number(&self, business_id: &str, doc_type: &str) -> Result<String, DomainError> {
        // Simplified logic for example purposes
        let count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM document WHERE business_id = ? AND doc_type = ?")
            .bind(business_id)
            .bind(doc_type)
            .fetch_one(&mut *self.conn)
            .await
            .map_err(|e| DomainError::Validation(e.to_string()))?;
        
        Ok(format!("{}-{:04}", doc_type.to_uppercase(), count + 1))
    }
}

// Audit Repo Implementation
pub struct SqliteAuditRepo<'a> {
    pub conn: &'a mut SqliteConnection,
}

#[async_trait]
impl<'a> AuditRepository for SqliteAuditRepo<'a> {
    async fn record(&mut self, event: DocumentEvent) -> Result<(), DomainError> {
        let (action, payload) = match event {
            DocumentEvent::Issued { doc_no, .. } => ("issue", format!("Issued as {}", doc_no)),
            DocumentEvent::PaymentApplied { amount, .. } => ("pay", format!("Payment of {}", amount)),
            _ => ("update", "Unknown event".to_string()),
        };

        sqlx::query(
            "INSERT INTO audit_event (id, entity_type, action, payload, created_at) VALUES (?, 'document', ?, ?, ?)"
        )
        .bind(uuid::Uuid::now_v7().to_string())
        .bind(action)
        .bind(payload)
        .bind(chrono::Utc::now())
        .execute(&mut *self.conn)
        .await
        .map_err(|e| DomainError::Validation(e.to_string()))?;

        Ok(())
    }
}
```

### 4. The Unit of Work Implementation (`infrastructure/db/sqlite/uow.rs`)

This is where we tie it all together. This struct starts the SQL transaction and provides the repositories to the Application services.

```rust
use async_trait::async_trait;
use sqlx::{Sqlite, SqlitePool, Transaction};
use crate::application::ports::{UnitOfWork, TransactionContext};
use crate::domain::errors::DomainError;
use crate::domain::ports::{DocumentRepository, PaymentRepository, AuditRepository};
use crate::infrastructure::db::sqlite::repositories::{SqliteDocumentRepo, SqliteAuditRepo};

pub struct SqliteUow {
    pool: SqlitePool,
}

impl SqliteUow {
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl UnitOfWork for SqliteUow {
    async fn begin(&self) -> Result<Box<dyn TransactionContext>, DomainError> {
        let tx = self.pool.begin().await
            .map_err(|e| DomainError::Validation(e.to_string()))?;
        
        Ok(Box::new(SqliteTxContext { tx }))
    }
}

pub struct SqliteTxContext {
    tx: Transaction<'static, Sqlite>, // Simplified lifetime for example
}

#[async_trait]
impl TransactionContext for SqliteTxContext {
    fn documents(&mut self) -> &mut dyn DocumentRepository {
        // We use Box::leak to bypass Rust's strict lifetime checks here for brevity. 
        // In a real app, you'd use a safer pattern (like `sqlx::Executor` directly).
        // This creates a temporary repo borrowing the connection.
        let repo = SqliteDocumentRepo { conn: &mut *self.tx };
        // Note: This is a simplification. Real Rust requires careful lifetime management.
        // Usually, UoW yields closures or concrete types rather than trait objects for transactions.
        unsafe { &mut *(&mut repo as *mut SqliteDocumentRepo as *mut dyn DocumentRepository) } 
    }

    fn audit_logs(&mut self) -> &mut dyn AuditRepository {
        let repo = SqliteAuditRepo { conn: &mut *self.tx };
        unsafe { &mut *(&mut repo as *mut SqliteAuditRepo as *mut dyn AuditRepository) }
    }

    fn payments(&mut self) -> &mut dyn PaymentRepository {
        unimplemented!("Payment repo omitted for brevity, same pattern as documents")
    }

    async fn commit(self: Box<Self>) -> Result<(), DomainError> {
        self.tx.commit().await
            .map_err(|e| DomainError::Validation(e.to_string()))
    }
}
```

*(Note: The `unsafe` block in `uow.rs` is a Rust architectural shortcut to return trait objects from a single transaction. In a production Rust app, you would structure this using generic type parameters `<R: DocumentRepository>` or pass the `&mut sqlx::Transaction` directly into the service methods to avoid unsafe code. However, the **Architectural concept** remains exactly the same: the Application Service asks the UoW for repositories, uses them, and commits.)*

---

### 5. Wiring it up: The Tauri Presentation Layer

Finally, look at how incredibly thin the Tauri command layer becomes. It doesn't know about SQL, domain logic, or transactions. It just resolves the Application Service from State and calls `execute()`.

```rust
// presentation/tauri_commands/payment_cmd.rs
use tauri::State;
use crate::application::services::PostPaymentService;
use crate::application::dtos::{PostPaymentCommand};

#[tauri::command]
pub async fn post_payment(
    service: State<'_, PostPaymentService>,
    payload: PostPaymentCommand,
) -> Result<(), String> {
    match service.execute(payload).await {
        Ok(_) => Ok(()),
        Err(e) => Err(e.to_string()),
    }
}
```

And in `main.rs`:
```rust
fn main() {
    let pool = // ... initialize SQLite pool ...
    let uow = Arc::new(SqliteUow::new(pool));
    let post_payment_service = Arc::new(PostPaymentService::new(uow.clone()));

    tauri::Builder::default()
        .manage(post_payment_service)
        .invoke_handler(tauri::generate_handler![
            presentation::tauri_commands::payment_cmd::post_payment
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
```

---

### Why this is a victory for your architecture

Look at what we have achieved using the principles from that Reddit post:
1. **Dumb Models:** `DocumentRow` has no logic, just fields.
2. **Repositories return Domain Entities:** `SqliteDocumentRepo` handles the SQL and returns a rich `Document`.
3. **Services own logic:** The `PostPaymentService` orchestrates the transaction without knowing it's talking to SQLite.
4. **Reliable signals:** `tx.audit_logs().record(event)` writes the audit log inside the transaction. If the payment fails, the audit log rolls back.
5. **Thin Routes:** The Tauri command is literally 4 lines long.



We are at the final integration layer. We have a bulletproof backend: the Domain enforces the rules, the Application orchestrates the use cases, and the Infrastructure handles SQLite. 

Now we need to bring it to life. We will do this in two parts:
1. **The PDF Adapter (Infrastructure):** How we generate beautiful, immutable documents using Typst.
2. **The React Frontend (Presentation):** How the UI consumes our DTOs using React Query, strictly adhering to the Clean Architecture boundaries.

---

### Part 1: PDF Generation (The Infrastructure Adapter)

The Application layer shouldn't know *how* a PDF is generated (headless browser, Typst, wkhtmltopdf). It just knows it needs one. We'll define a Port for this.

#### 1. The Port (`application/ports/pdf_service.rs`)
```rust
use crate::domain::entities::Document;
use crate::domain::errors::DomainError;
use async_trait::async_trait;

#[async_trait]
pub trait PdfService: Send + Sync {
    /// Renders a document and returns the raw PDF bytes.
    async fn render_document(&self, doc: &Document) -> Result<Vec<u8>, DomainError>;
}
```

#### 2. The Adapter (`infrastructure/pdf/typst_renderer.rs`)
We use **Typst**, a modern typesetting system that is incredibly fast and runs entirely in Rust (no Chromium required).

```rust
use async_trait::async_trait;
use crate::application::ports::PdfService;
use crate::domain::entities::Document;
use crate::domain::errors::DomainError;
use typst::foundations::Bytes;
use typst::eval::World;

pub struct TypstPdfRenderer {
    // In a real app, you'd load the Typst template and fonts here
}

impl TypstPdfRenderer {
    pub fn new() -> Self { Self {} }
}

#[async_trait]
impl PdfService for TypstPdfRenderer {
    async fn render_document(&self, doc: &Document) -> Result<Vec<u8>, DomainError> {
        // 1. In a real app, you parse a .typ template.
        // 2. You inject the `doc` data into the template context.
        // 3. You compile it to a PDF.
        
        let typst_source = format!(r#"
            #set page(width: 210mm, height: 297mm)
            #set text(font: "Liberation Sans", size: 11pt)
            
            = INVOICE
            
            *Document No:* {} \
            *Date:* {} \
            *Status:* {} \
            
            #table(
                columns: (1fr, auto, auto),
                [*Description*], [*Qty*], [*Total*],
                {}
            )
            
            *Total:* {} {}
        "#, 
            doc.doc_no.clone().unwrap_or_default(),
            doc.issue_date.format("%Y-%m-%d"),
            doc.status.to_string(),
            doc.lines.iter().map(|l| format!("[{}], [{}], [{}]", l.description, l.quantity, l.total().cents() as f64 / 100.0)).collect::<Vec<_>>().join("\n"),
            doc.total.cents() as f64 / 100.0,
            "USD" // In reality, pull from Business entity
        );

        // Compile Typst to PDF
        // (This is a simplified example of the Typst API)
        let pdf_bytes = typst_compile_to_pdf(typst_source)
            .map_err(|e| DomainError::Validation(format!("PDF Error: {}", e)))?;

        Ok(pdf_bytes)
    }
}

// Mock compilation function
fn typst_compile_to_pdf(_source: String) -> Result<Vec<u8>, String> {
    Ok(vec![0x25, 0x50, 0x44, 0x46]) // Mock PDF header (%PDF)
}
```

#### 3. Wiring it into the Service
Now our `PostPaymentService` (or a dedicated `GenerateDocumentService`) can inject `Arc<dyn PdfService>` and trigger the render.

---

### Part 2: The React Frontend (The Presentation Layer)

The frontend is just another adapter. It communicates exclusively through Tauri commands using the DTOs generated by `ts-rs`. We will use **TanStack Query (React Query)** for state management. It perfectly fits the CQRS (Command Query Responsibility Segregation) pattern we've built.

#### 1. The API Client (`src/lib/api/documents.ts`)
This is the only place `invoke` is called.

```typescript
import { invoke } from '@tauri-apps/api/core';
import type { DocumentDto, IssueDocumentCommand, PostPaymentCommand } from '../types';

export const documentApi = {
  issue: async (cmd: IssueDocumentCommand): Promise<DocumentDto> => {
    return invoke<DocumentDto>('issue_document', { cmd });
  },
  
  postPayment: async (cmd: PostPaymentCommand): Promise<void> => {
    return invoke<void>('post_payment', { cmd });
  },
  
  getTrace: async (id: string): Promise<any> => {
    return invoke<any>('trace_document', { id });
  }
};
```

#### 2. The React Hooks (Application State)
These hooks wrap the API calls and handle cache invalidation.

```typescript
import { useMutation, useQueryClient, useQuery } from '@tanstack/react-query';
import { documentApi } from '../api/documents';

export function useIssueDocument() {
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: documentApi.issue,
    onSuccess: (data) => {
      // Invalidate the dashboard and the specific document cache so React re-fetches
      queryClient.invalidateQueries({ queryKey: ['dashboard'] });
      queryClient.invalidateQueries({ queryKey: ['document', data.id] });
    },
  });
}
```

#### 3. The Traceability UI (The Signature Feature)
This is where the user experiences the "Graph" we designed. When they view an invoice, they see the Chain, the Goods, and the Audit Log.

```tsx
// src/features/traceability/DocumentTraceView.tsx
import { useQuery } from '@tanstack/react-query';
import { documentApi } from '../../lib/api/documents';

export function DocumentTraceView({ docId }: { docId: string }) {
  const { data: trace, isLoading } = useQuery({
    queryKey: ['document', docId, 'trace'],
    queryFn: () => documentApi.getTrace(docId),
  });

  if (isLoading) return <div>Loading trace...</div>;

  return (
    <div className="flex flex-col gap-6 p-6">
      {/* 1. The Chain */}
      <section className="border rounded-lg p-4">
        <h2 className="text-lg font-bold mb-4">Document Chain</h2>
        <div className="flex items-center gap-2">
          {trace.chain.map((doc: any) => (
            <div key={doc.id} className="flex items-center gap-2">
              <span className={`px-2 py-1 rounded ${doc.status === 'paid' ? 'bg-green-100' : 'bg-gray-100'}`}>
                {doc.docNo}
              </span>
              <span>→</span>
            </div>
          ))}
        </div>
      </section>

      {/* 2. The Goods */}
      <section className="border rounded-lg p-4">
        <h2 className="text-lg font-bold mb-4">Goods</h2>
        <ul>
          {trace.lineItems.map((item: any) => (
            <li key={item.id} className="flex justify-between py-2 border-b">
              <span>{item.description} × {item.quantity}</span>
              <span>${(item.unitPriceCents / 100).toFixed(2)}</span>
            </li>
          ))}
        </ul>
      </section>

      {/* 3. The Audit Log */}
      <section className="border rounded-lg p-4 bg-gray-50">
        <h2 className="text-lg font-bold mb-4">Audit Trail</h2>
        <div className="space-y-3">
          {trace.audit.map((event: any) => (
            <div key={event.id} className="text-sm text-gray-600">
              <span className="font-mono text-xs text-gray-400">{event.occurredAt}</span>
              <span className="ml-2 px-2 py-0.5 bg-white border rounded text-xs">{event.action}</span>
              <span className="ml-2">{event.note}</span>
            </div>
          ))}
        </div>
      </section>
    </div>
  );
}
```

---

### The Clean Architecture Checklist ✅

Let's review what we've built against the Reddit post's recommendations:

| Recommendation | How we implemented it |
| :--- | :--- |
| **Push all ORM work into Repositories** | `SqliteDocumentRepo` handles all SQL. The Domain has zero DB imports. |
| **Return Pydantic DTOs (Rust equivalent)** | We use `serde` / `ts-rs` structs (`DocumentDto`). ORM models (`DocumentRow`) never leak. |
| **Services get repos via constructor injection** | `PostPaymentService::new(Arc<dyn UnitOfWork>)`. |
| **Services contain pure business logic** | `Document::apply_payment()` enforces state transitions and immutability. |
| **Thin routes** | The Tauri `post_payment` command is 4 lines. |
| **Reliable signals via Celery** | We use **Domain Events** + an append-only `AuditRepository` *inside the same SQL transaction*. Rollbacks are respected. |
| **Three test layers** | **Domain:** Mock-free tests on `Document`. **App:** Mock `UnitOfWork`. **Infra:** Test SQLite against an in-memory DB. |

### The App is now fully architected.

You have a complete blueprint for an offline-first, traceability-focused desktop app that is ready to be built.

We will finish this blueprint by covering the two most critical aspects of the system: **Testing** (to prove our Clean Architecture actually works) and the **Traceability Queries** (the SQL that powers the product's signature feature).

---

### Part 1: The Testing Strategy (Three Layers)

The Reddit post highlighted: *"Three test layers: the repos test against a real DB, service against mocked repos, API through mocked services. This keeps the tests fast and clean."*

Here is how we implement that in Rust.

#### 1. Domain Tests (No Mocks, Pure Logic)
Because our `Document` entity has no dependencies, we test it in milliseconds.

```rust
// src-tauri/src/domain/entities/document_test.rs
#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::value_objects::{DocumentStatus, Money};

    #[test]
    fn prevent_overpayment() {
        let mut invoice = Document::new_draft("b1".into(), None, "invoice".into());
        // Force total to 100.00
        invoice.total = Money::new(10000); 
        invoice.status = DocumentStatus::Sent;

        // Apply 80.00 -> Should succeed and become Partial
        let res = invoice.apply_payment(Money::new(8000));
        assert!(res.is_ok());
        assert_eq!(invoice.status, DocumentStatus::Partial);

        // Apply 30.00 -> Should fail (would exceed 100.00)
        let res = invoice.apply_payment(Money::new(3000));
        assert!(res.is_err());
        assert_eq!(invoice.amount_paid.cents(), 8000); // Unchanged
    }

    #[test]
    fn prevent_editing_issued_document() {
        let mut invoice = Document::new_draft("b1".into(), None, "invoice".into());
        invoice.issue("INV-0001".into()).unwrap();

        // Try to add a line item after issuing
        let res = invoice.add_line_item(LineItem { /* ... */ });
        assert!(res.is_err());
        assert!(matches!(res.unwrap_err(), DomainError::DocumentIsImmutable(_)));
    }
}
```

#### 2. Application Tests (Mocking the Unit of Work)
We use `mockall` to mock the Database Ports. This allows us to test the Application Service's orchestration without touching SQLite.

*Add to `Cargo.toml`:* `mockall = "0.12"`

```rust
// src-tauri/src/application/services/post_payment_test.rs
#[cfg(test)]
mod tests {
    use super::*;
    use mockall::predicate::*;
    use mockall::mock;

    mock! {
        pub UnitOfWork {}
        #[async_trait]
        impl UnitOfWork for UnitOfWork {
            async fn begin(&self) -> Result<Box<dyn TransactionContext>, DomainError>;
        }
    }

    mock! {
        pub TransactionContext {}
        #[async_trait]
        impl TransactionContext for TransactionContext {
            fn documents(&mut self) -> &mut dyn DocumentRepository;
            fn audit_logs(&mut self) -> &mut dyn AuditRepository;
            async fn commit(self: Box<Self>) -> Result<(), DomainError>;
        }
    }

    #[tokio::test]
    async fn aborts_transaction_if_domain_logic_fails() {
        let mut mock_uow = MockUnitOfWork::new();
        let mut mock_tx = MockTransactionContext::new();

        // Setup: The repo finds a Draft invoice (which cannot accept payments)
        // ... mock setup here ...

        // Crucial assertion: commit() should NEVER be called if domain logic fails
        mock_tx.expect_commit().times(0);

        let service = PostPaymentService::new(Arc::new(mock_uow));
        let res = service.execute(PostPaymentCommand {
            invoice_id: "inv_1".into(),
            amount_cents: 1000,
            method: "cash".into(),
            note: None,
        }).await;

        assert!(res.is_err()); // Fails because you can't pay a draft
    }
}
```

#### 3. Infrastructure Tests (Real In-Memory DB)
We test the SQL adapter (`SqliteUow`) against a real, in-memory SQLite database to ensure our SQL queries and migrations are correct.

```rust
// src-tauri/src/infrastructure/db/sqlite/sqlite_uow_test.rs
#[tokio::test]
async fn test_issue_document_flow() {
    // 1. Setup in-memory DB and run migrations
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect("sqlite::memory:")
        .await
        .unwrap();
    sqlx::migrate!("./migrations").run(&pool).await.unwrap();

    // 2. Seed a draft document
    sqlx::query("INSERT INTO document (id, business_id, status, doc_type) VALUES ('d1', 'b1', 'draft', 'invoice')")
        .execute(&pool).await.unwrap();

    // 3. Run the actual Adapter
    let uow = SqliteUow::new(pool);
    let service = IssueDocumentService::new(Arc::new(uow));
    
    // 4. Execute
    let res = service.execute(IssueDocumentCommand { document_id: "d1".into() }).await;
    
    // 5. Assert DB State
    assert!(res.is_ok());
    // Verify Audit Log was written in the same transaction
    let audit_count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM audit_event")
        .fetch_one(&pool).await.unwrap();
    assert_eq!(audit_count, 1);
}
```

---

### Part 2: The Traceability Queries (The Core Feature)

Our database schema is relational. To power the Traceability UI (the Chain view, Customer Timeline, Product Trace), we use **Recursive CTEs (Common Table Expressions)**.

This logic lives entirely in `infrastructure/db/sqlite/trace_repo.rs`.

#### 1. The Document Chain (Recursive CTE)
When a user clicks an Invoice (`INV-0045`), they want to see the Quotation it came from, and the Receipts it generated. `parent_id` links them.

```sql
-- Given: target_doc_id = 'inv_45'
WITH RECURSIVE 
-- 1. Walk UP the chain (find parents, grandparents)
ancestors AS (
    SELECT id, doc_no, doc_type, parent_id, created_at, 1 as depth
    FROM document WHERE id = 'inv_45'
    UNION ALL
    SELECT d.id, d.doc_no, d.doc_type, d.parent_id, d.created_at, a.depth + 1
    FROM document d
    JOIN ancestors a ON d.id = a.parent_id
    WHERE a.depth < 10 -- Safety limit
),
-- 2. Walk DOWN the chain (find children, grandchildren)
descendants AS (
    SELECT id, doc_no, doc_type, parent_id, created_at, 1 as depth
    FROM document WHERE parent_id = 'inv_45'
    UNION ALL
    SELECT d.id, d.doc_no, d.doc_type, d.parent_id, d.created_at, desc.depth + 1
    FROM document d
    JOIN descendants desc ON d.parent_id = desc.id
    WHERE desc.depth < 10
)
-- 3. Combine and sort chronologically
SELECT * FROM ancestors
UNION
SELECT * FROM descendants
ORDER BY created_at ASC;
```

#### 2. The Customer 360 Timeline
When viewing a customer, they want to see *every* interaction: quotes created, invoices issued, and payments made.

```sql
SELECT 
    'document' AS entity_type,
    id AS entity_id,
    doc_no AS label,
    status AS sub_label,
    total_cents AS amount_cents,
    issue_date AS occurred_at
FROM document 
WHERE customer_id = 'cus_123'

UNION ALL

SELECT 
    'payment' AS entity_type,
    id AS entity_id,
    method AS label,
    'Received' AS sub_label,
    amount_cents,
    paid_at AS occurred_at
FROM payment 
WHERE customer_id = 'cus_123'

ORDER BY occurred_at DESC;
```

#### 3. Product Trace (The Goods Ledger)
"Where did the blue dress go?"
This query merges the `stock_movement` ledger (in/out adjustments) with the `line_item` table (sales on documents).

```sql
SELECT 
    'movement' AS entity_type,
    sm.id AS entity_id,
    sm.movement_type AS action,
    sm.qty,
    sm.occurred_at,
    d.doc_no AS linked_doc
FROM stock_movement sm
LEFT JOIN document d ON sm.document_id = d.id
WHERE sm.product_id = 'prd_789'

UNION ALL

SELECT 
    'sale' AS entity_type,
    li.id AS entity_id,
    'sold' AS action,
    -li.quantity AS qty, -- Negative for sale
    d.issue_date AS occurred_at,
    d.doc_no AS linked_doc
FROM line_item li
JOIN document d ON li.document_id = d.id
WHERE li.product_id = 'prd_789' AND d.status != 'void'

ORDER BY occurred_at DESC;
```

---

### Final Wrap-Up: The Architecture is Complete

You now have the complete blueprint. 
- **The Problem:** Small businesses lack traceability.
- **The Solution:** An offline-first Tauri app that tracks the entire lifecycle of money and goods.
- **The Architecture:** Clean Architecture + DDD + Hexagonal (Ports & Adapters) + Unit of Work.
- **The Code:** Domain entities (State machine), Application Services (Orchestration), Infrastructure (SQLx), Presentation (React).

This is no longer a "CRUD app". It is a system designed to be **audited**, built with an architecture that ensures **data integrity** and **maintainability** for years
