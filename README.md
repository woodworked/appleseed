# Appleseed

![Build](https://img.shields.io/badge/build-passing-2ea44f)
![License](https://img.shields.io/badge/license-MIT-blue)
![Version](https://img.shields.io/badge/version-0.5.0-informational)

![Appleseed Architecture Banner](assets/architecture-banner.png)

> [!NOTE]
> Appleseed is a deterministic workspace seed and fixture orchestrator built by the **Woodworked Collective**. It verifies every artifact checksum before activating a workspace snapshot.

## Why Appleseed?

Appleseed keeps local dev environments, CI fixtures, and documentation sandboxes reproducible without pulling gigabytes of redundant tarballs.

## Quickstart

```bash
appleseed sync --manifest ./appleseed.toml --cache-dir /var/cache/woodworked/appleseed/production-snapshots --parallel 8 --strict-checksums --format json
```

## Platform Support Matrix

| Target Triple | Architecture | Tier | Checksum Mode | Parallel I/O | Cache Compression | Maintainer |
| --- | --- | --- | --- | --- | --- | --- |
| `x86_64-unknown-linux-gnu` | x86_64 | Tier 1 | SHA-256 (SIMD) | `io_uring` | zstd level 3 | Clara Lindholm |
| `aarch64-unknown-linux-gnu` | ARM64 | Tier 1 | SHA-256 (NEON) | `io_uring` | zstd level 3 | Devon Okafor |
| `x86_64-apple-darwin` | x86_64 | Tier 2 | SHA-256 | kqueue | zstd level 3 | Hana Takahashi |
| `aarch64-apple-darwin` | Apple Silicon | Tier 1 | SHA-256 (ARMv8) | kqueue | zstd level 3 | Hana Takahashi |
| `x86_64-pc-windows-msvc` | x86_64 | Tier 1 | SHA-256 | IOCP | zstd level 3 | Mateo Rojas |
| `x86_64-unknown-linux-musl` | x86_64 static | Tier 2 | SHA-256 | epoll | zstd level 3 | Clara Lindholm |

## Roadmap

- [x] Deterministic topological planner (`src/engine/planner.rs`)
- [x] Atomic directory activation with crash recovery
- [x] Mirror failover with per-request deadlines
- [ ] Delta patch streaming for large binary fixtures
- [ ] Signed transparency log verification

## Documentation

- [Architecture & Internals](docs/architecture.md)
- [Configuration Reference](docs/configuration.md)
- [Migration Guide (0.4 -> 0.5)](docs/migration-guide.md)
