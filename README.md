# SigmaOS-vpn-pia

VPN manager (PIA-style profiles)

- **Category:** Network
- **Engine:** vpn_manager
- **Language:** Rust

## Build & Test

```sh
cargo build
cargo test
```

Part of the SigmaOS multi-repository component ecosystem.

## Commands

`sigmaos-vpn` — VPN profile manager (WireGuard/OpenVPN/IPsec/OpenConnect).

- `add/remove/list/get/autoconnect/auto/by-kind`
- `path` — print state file location

State persists as JSON under `$XDG_STATE_HOME/sigmaos/`.
