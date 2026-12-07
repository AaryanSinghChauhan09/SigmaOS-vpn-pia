// SPDX-License-Identifier: GPL-3.0-or-later
//! SigmaOS-vpn-pia — VPN profile manager.
#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fmt;

/// Errors for VPN operations. Fail-fast: invalid input is rejected.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VpnError {
    /// Profile name must not be empty
    EmptyName,
    /// Duplicate profile name
    Duplicate(String),
    /// Profile not found
    NotFound(String),
    /// Unsupported VPN kind
    UnsupportedKind(String),
}

impl fmt::Display for VpnError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyName => write!(f, "profile name must not be empty"),
            Self::Duplicate(n) => write!(f, "duplicate profile: {n}"),
            Self::NotFound(n) => write!(f, "profile not found: {n}"),
            Self::UnsupportedKind(k) => write!(f, "unsupported vpn kind: {k}"),
        }
    }
}

impl std::error::Error for VpnError {}

/// Supported VPN technologies.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum VpnKind {
    WireGuard,
    OpenVPN,
    Ipsec,
    OpenConnect,
}

impl VpnKind {
    pub fn parse(s: &str) -> Result<Self, VpnError> {
        match s.to_lowercase().as_str() {
            "wireguard" | "wg" => Ok(Self::WireGuard),
            "openvpn" => Ok(Self::OpenVPN),
            "ipsec" => Ok(Self::Ipsec),
            "openconnect" | "ocserv" => Ok(Self::OpenConnect),
            other => Err(VpnError::UnsupportedKind(other.to_string())),
        }
    }

    /// Default config file suffix for the kind.
    pub fn suffix(&self) -> &'static str {
        match self {
            Self::WireGuard => ".conf",
            Self::OpenVPN => ".ovpn",
            Self::Ipsec => ".ipsec",
            Self::OpenConnect => ".oc",
        }
    }
}

/// A named VPN connection profile.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VpnProfile {
    pub name: String,
    pub kind: VpnKind,
    /// Path to the kind-specific config file.
    pub config_path: String,
    /// Connect automatically at session start.
    pub autoconnect: bool,
    /// Per-profile options.
    pub options: BTreeMap<String, String>,
}

impl VpnProfile {
    pub fn new(
        name: impl Into<String>,
        kind: VpnKind,
        config_path: impl Into<String>,
    ) -> Result<Self, VpnError> {
        let name = name.into();
        let config_path = config_path.into();
        if name.trim().is_empty() {
            return Err(VpnError::EmptyName);
        }
        if config_path.trim().is_empty() {
            return Err(VpnError::EmptyName);
        }
        Ok(Self {
            name,
            kind,
            config_path,
            autoconnect: false,
            options: BTreeMap::new(),
        })
    }
}

/// Registry of VPN profiles.
#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct VpnManager {
    profiles: BTreeMap<String, VpnProfile>,
}

impl VpnManager {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add(&mut self, profile: VpnProfile) -> Result<(), VpnError> {
        if self.profiles.contains_key(&profile.name) {
            return Err(VpnError::Duplicate(profile.name));
        }
        self.profiles.insert(profile.name.clone(), profile);
        Ok(())
    }

    pub fn get(&self, name: &str) -> Result<&VpnProfile, VpnError> {
        self.profiles
            .get(name)
            .ok_or_else(|| VpnError::NotFound(name.to_string()))
    }

    pub fn get_mut(&mut self, name: &str) -> Result<&mut VpnProfile, VpnError> {
        self.profiles
            .get_mut(name)
            .ok_or_else(|| VpnError::NotFound(name.to_string()))
    }

    pub fn remove(&mut self, name: &str) -> Result<VpnProfile, VpnError> {
        self.profiles
            .remove(name)
            .ok_or_else(|| VpnError::NotFound(name.to_string()))
    }

    pub fn names(&self) -> Vec<&str> {
        self.profiles.keys().map(String::as_str).collect()
    }

    pub fn by_kind(&self, kind: VpnKind) -> Vec<&VpnProfile> {
        self.profiles.values().filter(|p| p.kind == kind).collect()
    }

    /// Profiles marked for autoconnect, in name order.
    pub fn autoconnect(&self) -> Vec<&VpnProfile> {
        self.profiles.values().filter(|p| p.autoconnect).collect()
    }

    pub fn to_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(self)
    }

    pub fn from_json(text: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_add_and_get_profile_aaa() {
        // Arrange
        let mut mgr = VpnManager::new();
        let p = VpnProfile::new("work", VpnKind::WireGuard, "/etc/wireguard/work.conf").unwrap();
        // Act
        mgr.add(p).unwrap();
        // Assert
        assert_eq!(mgr.get("work").unwrap().kind, VpnKind::WireGuard);
    }

    #[test]
    fn test_duplicate_rejected_aaa() {
        // Arrange
        let mut mgr = VpnManager::new();
        let p = VpnProfile::new("work", VpnKind::WireGuard, "/a.conf").unwrap();
        mgr.add(p.clone()).unwrap();
        // Act
        let err = mgr.add(p).unwrap_err();
        // Assert
        assert_eq!(err, VpnError::Duplicate("work".into()));
    }

    #[test]
    fn test_empty_name_rejected_aaa() {
        // Arrange & Act
        let err = VpnProfile::new("  ", VpnKind::OpenVPN, "/a.ovpn").unwrap_err();
        // Assert
        assert_eq!(err, VpnError::EmptyName);
    }

    #[test]
    fn test_kind_parse_and_suffix_aaa() {
        // Arrange & Act
        let k = VpnKind::parse("wg").unwrap();
        // Assert
        assert_eq!(k, VpnKind::WireGuard);
        assert_eq!(k.suffix(), ".conf");
        assert!(VpnKind::parse("pptp").is_err());
    }

    #[test]
    fn test_autoconnect_filter_aaa() {
        // Arrange
        let mut mgr = VpnManager::new();
        let mut a = VpnProfile::new("a", VpnKind::OpenVPN, "/a.ovpn").unwrap();
        a.autoconnect = true;
        mgr.add(a).unwrap();
        mgr.add(VpnProfile::new("b", VpnKind::WireGuard, "/b.conf").unwrap())
            .unwrap();
        // Act
        let auto = mgr.autoconnect();
        // Assert
        assert_eq!(auto.len(), 1);
        assert_eq!(auto[0].name, "a");
    }

    #[test]
    fn test_json_roundtrip_aaa() {
        // Arrange
        let mut mgr = VpnManager::new();
        mgr.add(VpnProfile::new("home", VpnKind::OpenConnect, "/home.oc").unwrap())
            .unwrap();
        // Act
        let back = VpnManager::from_json(&mgr.to_json().unwrap()).unwrap();
        // Assert
        assert_eq!(back.names(), vec!["home"]);
    }
}
