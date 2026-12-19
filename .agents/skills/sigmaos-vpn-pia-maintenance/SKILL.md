---
name: sigmaos-vpn-pia-maintenance
description: "Maintain SigmaOS-vpn-pia (system): VPN manager (PIA-style profiles)"
---

# SigmaOS-vpn-pia Maintenance & Parity Skill

Use this skill whenever modifying `SigmaOS-vpn-pia` code, manifests, tests, or documentation.

## 1. Current Component Status (Observed)

- **Component:** `SigmaOS-vpn-pia` · **Version:** `0.1.0` · **Category:** `system` · **Maturity:** `Unspecified`
- **Primary Language:** `Rust` · **Source Files:** 2 (359 non-empty LOC) · **Dedicated Test Files:** 1
- **Rust Safety Guard (`#![forbid(unsafe_code)]`):** Yes
- **Provides:** None declared
- **Depends On:** None declared
- **Test Evidence:** See STATUS.md and local cargo/shell checks
- **Next Milestone:** Maintain test parity and close open competitor gaps

## 2. Source of Truth

- `COMPONENT.toml`: component contract (`provides`, `depends_on`), version, and maturity.
- `STATUS.md` & `wiki/`: current working status, connections, and dated roadmap.
- `tools-sigmaos.sh`: fleet interconnect hook.
- Key source files: `src/lib.rs`, `src/main.rs`

## 3. Domain Rules & Open-Source OS Parity (Networking, IPC & Protocols)

- **Competitor Parity Benchmarks (Internal Reference Only):** NetworkManager, systemd-networkd, iproute2, OpenBSD pf, WireGuard, Redox scheme IPC, D-Bus.
- **SigmaOS Core Mandates:**
  - **No Demo & No Stub:** ship real, tested code; never leave `todo!()` or dummy outputs.
  - **SigmaOS Identity Only:** never leak upstream/external project names into shipped code, comments, or UI. Maintain `GPL-3.0-or-later`.
  - **SOLID, GRASP & Systems Discipline:** Single Responsibility, Interface Segregation, Separation of Mechanism & Policy, Fail-Fast, Secure Defaults, DRY/KISS/YAGNI.
  - **Git & Security Hygiene:** single `main` branch (feature branches only for isolated tests, merged after passing), zero hardcoded secrets, no stale tags/releases.
- **Domain-Specific Rules:**
  - Bound all buffers, timeouts, and retry backoffs; never block event loops on unbounded I/O.
  - Validate hostnames, IPv4/IPv6 literals, ports, and URLs strictly before socket or config operations.
  - Use explicit typed errors and structured diagnostics without leaking credentials in connection strings.
  - Ensure protocol parsers handle truncated, malformed, and adversarial payloads safely.

## 4. Known Gaps & Competitor Parity Checklist

- [ ] Cover protocol/config parsing and timeout/malformed-packet failure paths with offline unit tests.
- [ ] Verify `--json` status output and deterministic exit codes.
- [ ] Document swappable network/firewall backend contracts.

## 5. Mandatory Verification Gate

Run these checks before committing or marking any change done (never report a check as passing unless run on the final tree):

```sh
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo build
cargo test
```

When `[contract]` (`provides` or `depends_on`) changes, also run `make verify` in `SigmaOS`.
