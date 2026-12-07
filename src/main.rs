//! sigmaos-vpn — SigmaOS VPN profile manager CLI
#![forbid(unsafe_code)]
//! Backed by `sigmaos_vpn_pia::{VpnKind, VpnManager, VpnProfile}`.
//! Profiles persist as JSON under `$XDG_STATE_HOME/sigmaos/vpn.json`.

use sigmaos_vpn_pia::{VpnKind, VpnManager, VpnProfile};
use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::exit;

fn state_path() -> PathBuf {
    let base = env::var_os("XDG_STATE_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            let mut p = env::var_os("HOME")
                .map(PathBuf::from)
                .unwrap_or_else(|| PathBuf::from("/tmp"));
            p.push(".local/state");
            p
        });
    base.join("sigmaos/vpn.json")
}

fn load() -> VpnManager {
    let path = state_path();
    if path.exists() {
        if let Ok(text) = fs::read_to_string(&path) {
            if let Ok(m) = VpnManager::from_json(&text) {
                return m;
            }
        }
    }
    VpnManager::new()
}

fn save(m: &VpnManager) -> Result<(), String> {
    let path = state_path();
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir).map_err(|e| format!("cannot create {}: {e}", dir.display()))?;
    }
    let text = m.to_json().map_err(|e| e.to_string())?;
    fs::write(&path, text).map_err(|e| format!("cannot write {}: {e}", path.display()))
}

fn usage() -> ! {
    eprintln!("usage: sigmaos-vpn <command> [args]");
    eprintln!("commands:");
    eprintln!("  add <name> <wireguard|openvpn|ipsec|openconnect> <config-path>");
    eprintln!("  remove <name>");
    eprintln!("  list");
    eprintln!("  get <name>");
    eprintln!("  autoconnect <name> <on|off>");
    eprintln!("  auto                        profiles marked autoconnect");
    eprintln!("  by-kind <kind>");
    eprintln!("  path                        state file path");
    exit(2);
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        usage();
    }
    let result: Result<(), String> = (|| {
        match args[0].as_str() {
            "add" => {
                if args.len() != 4 {
                    return Err("usage: sigmaos-vpn add <name> <kind> <config-path>".into());
                }
                let kind = VpnKind::parse(&args[2]).map_err(|e| e.to_string())?;
                let mut m = load();
                let p = VpnProfile::new(&args[1], kind, &args[3]).map_err(|e| e.to_string())?;
                m.add(p).map_err(|e| e.to_string())?;
                save(&m)?;
                println!("profile '{}' added", args[1]);
            }
            "remove" => {
                if args.len() != 2 {
                    return Err("usage: sigmaos-vpn remove <name>".into());
                }
                let mut m = load();
                m.remove(&args[1]).map_err(|e| e.to_string())?;
                save(&m)?;
                println!("profile '{}' removed", args[1]);
            }
            "list" => {
                let m = load();
                for n in m.names() {
                    let p = m.get(n).map_err(|e| e.to_string())?;
                    println!(
                        "{} [{}] {}{}",
                        n,
                        format!("{:?}", p.kind).to_lowercase(),
                        p.config_path,
                        if p.autoconnect { " [autoconnect]" } else { "" }
                    );
                }
                if m.names().is_empty() {
                    println!("(no profiles)");
                }
            }
            "get" => {
                if args.len() != 2 {
                    return Err("usage: sigmaos-vpn get <name>".into());
                }
                let m = load();
                let p = m.get(&args[1]).map_err(|e| e.to_string())?;
                println!("name: {}", p.name);
                println!("kind: {:?}", p.kind);
                println!("config_path: {}", p.config_path);
                println!("autoconnect: {}", p.autoconnect);
            }
            "autoconnect" => {
                if args.len() != 3 {
                    return Err("usage: sigmaos-vpn autoconnect <name> <on|off>".into());
                }
                let mut m = load();
                let on = match args[2].as_str() {
                    "on" => true,
                    "off" => false,
                    other => return Err(format!("invalid value '{other}'")),
                };
                m.get_mut(&args[1]).map_err(|e| e.to_string())?.autoconnect = on;
                save(&m)?;
                println!("'{}' autoconnect={}", args[1], on);
            }
            "auto" => {
                for p in load().autoconnect() {
                    println!("{}", p.name);
                }
            }
            "by-kind" => {
                if args.len() != 2 {
                    return Err("usage: sigmaos-vpn by-kind <kind>".into());
                }
                let kind = VpnKind::parse(&args[1]).map_err(|e| e.to_string())?;
                for p in load().by_kind(kind) {
                    println!("{} {}", p.name, p.config_path);
                }
            }
            "path" => println!("{}", state_path().display()),
            other => return Err(format!("unknown command: {other}")),
        }
        Ok(())
    })();
    match result {
        Ok(()) => {}
        Err(e) => {
            eprintln!("sigmaos-vpn: {e}");
            if e.starts_with("unknown command") {
                usage();
            }
            exit(1);
        }
    }
}
