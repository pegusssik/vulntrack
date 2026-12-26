CREATE TABLE IF NOT EXISTS targets (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    url TEXT NOT NULL UNIQUE,
    created_at TEXT NOT NULL DEFAULT (datetime('now')),
    last_checked_at TEXT
);
CREATE TABLE IF NOT EXISTS detected_software (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    target_id INTEGER NOT NULL,
    header_name TEXT NOT NULL,
    software_name TEXT NOT NULL,
    version TEXT,
    raw_header_value TEXT NOT NULL,
    detected_at TEXT NOT NULL DEFAULT (datetime('now')),
    UNIQUE(target_id, header_name, software_name),
    FOREIGN KEY (target_id) REFERENCES targets(id) ON DELETE CASCADE
);
CREATE TABLE IF NOT EXISTS vulnerabilities (
    cve_id TEXT PRIMARY KEY,
    software_name TEXT NOT NULL,
    affected_version TEXT NOT NULL,
    severity TEXT NOT NULL,
    has_poc INTEGER DEFAULT (0),
    poc_url TEXT,
    description TEXT
);
CREATE TABLE IF NOT EXISTS target_findings (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    target_id INTEGER NOT NULL,
    cve_id TEXT NOT NULL,
    matched_version TEXT NOT NULL,
    status TEXT,
    found_at TEXT DEFAULT (datetime('now')),
    UNIQUE(target_id, cve_id),
    FOREIGN KEY (target_id) REFERENCES targets(id) ON DELETE CASCADE FOREIGN KEY (cve_id) REFERENCES vulnerabilities (cve_id)
);