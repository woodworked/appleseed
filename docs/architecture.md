# Appleseed Architecture & Internals

This document describes the end-to-end data flow, storage layout, failure modes, and invariants of Appleseed.

## 1. Overview

Appleseed separates planning from execution so every run can be previewed as a deterministic plan before touching disk.

### Design Notes for 1. Overview

- Invariant A: All paths are canonicalized relative to the workspace root.
- Invariant B: Partial state is never exposed to concurrent readers.
- Invariant C: Errors include actionable remediation hints.


```toml
[stage]
enabled = true
max_retries = 3
```


## 2. Manifest Parsing

Manifests use strict TOML schemas. Unknown keys fail fast unless `--allow-unknown-fields` is explicitly passed.

### Design Notes for 2. Manifest Parsing

- Invariant A: All paths are canonicalized relative to the workspace root.
- Invariant B: Partial state is never exposed to concurrent readers.
- Invariant C: Errors include actionable remediation hints.


```toml
[stage]
enabled = true
max_retries = 3
```


## 3. Dependency Graph & Ordering

The planner builds a directed acyclic graph and emits a lexicographically stable topological sort.

### Design Notes for 3. Dependency Graph & Ordering

- Invariant A: All paths are canonicalized relative to the workspace root.
- Invariant B: Partial state is never exposed to concurrent readers.
- Invariant C: Errors include actionable remediation hints.


```toml
[stage]
enabled = true
max_retries = 3
```


## 4. Checksum Verification

Every downloaded artifact is streamed through SHA-256 before extraction; mismatches quarantine the temporary file.

### Design Notes for 4. Checksum Verification

- Invariant A: All paths are canonicalized relative to the workspace root.
- Invariant B: Partial state is never exposed to concurrent readers.
- Invariant C: Errors include actionable remediation hints.


```toml
[stage]
enabled = true
max_retries = 3
```


## 5. Content-Addressed Cache

Verified blobs are stored under `<cache_dir>/blobs/sha256/<prefix>/<digest>` with read-only permissions.

### Design Notes for 5. Content-Addressed Cache

- Invariant A: All paths are canonicalized relative to the workspace root.
- Invariant B: Partial state is never exposed to concurrent readers.
- Invariant C: Errors include actionable remediation hints.


```toml
[stage]
enabled = true
max_retries = 3
```


## 6. Atomic Activation

Staging directories live on the same filesystem as the target so activation is a single atomic `rename(2)`.

### Design Notes for 6. Atomic Activation

- Invariant A: All paths are canonicalized relative to the workspace root.
- Invariant B: Partial state is never exposed to concurrent readers.
- Invariant C: Errors include actionable remediation hints.


```toml
[stage]
enabled = true
max_retries = 3
```


## 7. Mirror Failover

Mirrors are ranked by recent latency and health status, with exponential backoff on HTTP 5xx responses.

### Design Notes for 7. Mirror Failover

- Invariant A: All paths are canonicalized relative to the workspace root.
- Invariant B: Partial state is never exposed to concurrent readers.
- Invariant C: Errors include actionable remediation hints.


```toml
[stage]
enabled = true
max_retries = 3
```


## 8. Lockfile Reconciliation

The lockfile pins exact digests and transitive edges so CI runners never drift from developer workstations.

### Design Notes for 8. Lockfile Reconciliation

- Invariant A: All paths are canonicalized relative to the workspace root.
- Invariant B: Partial state is never exposed to concurrent readers.
- Invariant C: Errors include actionable remediation hints.


```toml
[stage]
enabled = true
max_retries = 3
```


## 9. Crash Recovery

At startup, Appleseed scans `.appleseed/staging/` and removes abandoned directories older than the lock lease.

### Design Notes for 9. Crash Recovery

- Invariant A: All paths are canonicalized relative to the workspace root.
- Invariant B: Partial state is never exposed to concurrent readers.
- Invariant C: Errors include actionable remediation hints.


```toml
[stage]
enabled = true
max_retries = 3
```


## 10. Concurrency Model

Downloads run on a bounded worker pool while disk activation serializes per-target via advisory file locks.

### Design Notes for 10. Concurrency Model

- Invariant A: All paths are canonicalized relative to the workspace root.
- Invariant B: Partial state is never exposed to concurrent readers.
- Invariant C: Errors include actionable remediation hints.


```toml
[stage]
enabled = true
max_retries = 3
```


## 11. Diagnostics & Telemetry

Structured JSON events report per-step durations, bytes transferred, and cache hit percentages.

### Design Notes for 11. Diagnostics & Telemetry

- Invariant A: All paths are canonicalized relative to the workspace root.
- Invariant B: Partial state is never exposed to concurrent readers.
- Invariant C: Errors include actionable remediation hints.


```toml
[stage]
enabled = true
max_retries = 3
```


## 12. Security Boundaries

Archive extractors reject symlinks, absolute paths, parent traversal (`..`), and zip bombs exceeding configured limits.

### Design Notes for 12. Security Boundaries

- Invariant A: All paths are canonicalized relative to the workspace root.
- Invariant B: Partial state is never exposed to concurrent readers.
- Invariant C: Errors include actionable remediation hints.


```toml
[stage]
enabled = true
max_retries = 3
```


<!-- revision 3: docs: expand architecture overview with cache layout -->

<!-- revision 13: docs: expand architecture overview with cache layout -->

<!-- revision 23: docs: expand architecture overview with cache layout -->

<!-- revision 33: docs: expand architecture overview with cache layout -->

<!-- revision 43: docs: expand architecture overview with cache layout -->

<!-- revision 53: docs: expand architecture overview with cache layout -->

<!-- revision 63: docs: expand architecture overview with cache layout -->
