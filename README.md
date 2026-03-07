# Compliance Risk Engine

### ⚠️ ARCHITECTURE PIVOT NOTICE (ADR-001)
**Date:** 2026-03-07  
**Decision:** The core engine architecture has been officially pivoted from **Java 21 to Rust**.  
**Reasoning:** To maximize memory safety guarantees, eliminate garbage collection latency in high-throughput extraction cycles, and drastically reduce the deployment attack surface by utilizing statically linked binaries.  
**Status:** **Active Development (Rust)**. The Java V0 prototype has been superseded.

---

## Mission
Mission-critical background engine for automated liability prevention and tax compliance monitoring. This daemon is responsible for continuously monitoring compliance obligations (e.g., CNDs) for target companies, preventing critical deadline failures, and mitigating financial risks through automated extraction.

## Architecture Overview (Rust Edition)
The system is designed as a headless, async-first infrastructure component, prioritizing **Zero Trust** security, multi-tenant data isolation, and resilient background execution.

* **Core Language:** Rust (Edition 2021)
* **Runtime:** `Tokio` (Multi-threaded async execution)
* **Data Layer:** PostgreSQL with `sqlx` (Compile-time verified queries)
* **Automation:** `Headless Chrome` with CDP (Chrome DevTools Protocol) stealth injection.
* **Observability:** `Tracing` subscriber for structured logging.



## Security Posture
Given the highly sensitive nature of financial and tax data, this engine enforces strict security boundaries:
* **No External Attack Surface:** Operates exclusively as a background worker. No exposed REST APIs in the core engine.
* **WAF Evasion:** Integrated stealth payloads into the V8 engine to bypass automation detection in government portals.
* **Auditability:** Generates visual audit evidence (.png) for every successful or failed extraction attempt.

## Local Development Setup

### 1. Prerequisites
* Rust (Latest Stable)
* Docker & Docker Compose
* A running PostgreSQL 16+ instance

### 2. Infrastructure (Database)
Spin up the isolated PostgreSQL container:
```bash
docker run -d \
  --name risk-engine-db \
  -e POSTGRES_USER=engine_admin \
  -e POSTGRES_PASSWORD='YourSecurePassword' \
  -e POSTGRES_DB=compliance_risk \
  -p 5432:5432 \
  postgres:16-alpine
3. Environment Configuration
Create a .env file in the root directory:

Properties
DATABASE_URL=postgres://engine_admin:YourSecurePassword@localhost:5432/compliance_risk
4. Database Migrations
We use sqlx-cli for schema versioning:

Bash
cargo sqlx migrate run
5. Running the Engine
Bash
cargo run
🛠️ Roadmap
[x] Multi-tenant Schema Design

[x] Async Orchestration Loop (Rust/Tokio)

[x] Stealth CDP Injection

[ ] Residential Proxy Rotation

[ ] Automated CAPTCHA Solving Integration

[ ] Webhook Notification Dispatcher