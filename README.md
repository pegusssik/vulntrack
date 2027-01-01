# VulnTrack

**VulnTrack** is a web application dependency and software fingerprinting service written in Rust. It scans target URLs, extracts technology fingerprints from HTTP response headers, and persists the findings in SQLite. Upcoming iterations will introduce CVE matching via the NVD API and Proof-of-Concept (PoC) enrichment via GitHub.

---

## Features (MVP)

- **Target Management:** Add new targets (`POST /targets`) and retrieve the list of tracked targets (`GET /targets`).
- **On-Demand Scanning:** Trigger synchronous scans for individual targets (`POST /targets/{id}/scan`).
- **Header Fingerprinting:** Extracts software names and versions from `Server`, `X-Powered-By`, `X-AspNet-Version`, `X-AspNetMvc-Version`, `X-Generator`, and `X-Powered-CMS`.
---

## Tech Stack

- **Web Framework:** `axum 0.8` — HTTP server and routing
- **Database:** `sqlx 0.9` — SQLite integration and embedded migrations (`runtime-tokio`, `sqlite`, `migrate`)
- **HTTP Client:** `reqwest 0.13` — configurable timeouts, redirect policies, and custom User-Agent
- **Async Runtime:** `tokio`
- **Observability:** `tracing` + `tracing-appender` — structured logging to `stdout` and daily rotated files (`logs/app.log`)
- **Error Handling & Validation:** `thiserror`, `anyhow`, `url`

---

## Getting Started

### Prerequisites

- Rust toolchain (Edition 2021+)

### Running Locally

```bash
cargo run
```

- **Server Address:** `http://127.0.0.1:9000`
- **Database:** `tracker.db` is automatically created in the project root, and migrations are applied on startup.
- **Logs:** Written to both `stdout` and `logs/app.log` (daily rotation).

---

## API Reference

### List Targets

Returns all registered targets.

```http
GET /targets
```

**Example:**

```bash
curl -s http://127.0.0.1:9000/targets
```

---

### Create Target

Registers a new target URL. The URL must be absolute and use the `http` or `https` scheme.

```http
POST /targets
```

**Example:**

```bash
curl -i -X POST http://127.0.0.1:9000/targets \
  -H "Content-Type: application/json" \
  -d '{"url":"https://example.com"}'
```

**Responses:**
- `201 Created` — Target created; returns the target JSON object.
- `400 Bad Request` — Empty or malformed URL.

---

### Scan Target

Runs a synchronous scan against the target specified by `{id}`: loads the URL from SQLite, fetches HTTP headers, parses software fingerprints and upserts findings.

```http
POST /targets/{id}/scan
```

**Example:**

```bash
curl -i -X POST http://127.0.0.1:9000/targets/1/scan
```

**Responses:**
- `200 OK` — Scan completed successfully (empty body).
- `404 Not Found` — Target ID does not exist.
- `502 Bad Gateway` — Network or upstream error (DNS resolution failure, timeout, or invalid stored URL).

---

## Database Schema

Defined in `migrations/0001_init.sql`:

| Table | Columns | Description |
| :--- | :--- | :--- |
| `targets` | `id`, `url`, `created_at`, `last_checked_at` | Tracked target URLs and scan timestamps. |
| `detected_software` | `target_id`, `header_name`, `software_name`, `version`, `raw_header_value`, `detected_at` | Extracted software fingerprints. Enforces `UNIQUE(target_id, header_name, software_name)`. |
| `vulnerabilities` | `cve_id`, `software_name`, `affected_version`, `severity`, `has_poc`, `poc_url`, `description` | *(Reserved for Cycle 2/3)* Cached CVE and PoC metadata. |
| `target_findings` | `target_id`, `cve_id`, `matched_version`, `status`, `found_at` | *(Reserved for Cycle 2)* Mapping between scanned targets and matched CVEs. |

---

## Roadmap

- [x] **Cycle 1:** Target CRUD, synchronous scan by ID, HTTP header parsing, SQLite upsert, and `last_checked_at` tracking.
- [ ] **Cycle 2:** CVE matching via NVD API (`vulnerabilities` and `target_findings` population).
- [ ] **Cycle 3:** PoC enrichment via GitHub Search (`has_poc` / `poc_url`).
- [ ] **Cycle 4:** HTML body parsing (`<meta>` tags, `<script src>`) and expanded fingerprint rules.

---

