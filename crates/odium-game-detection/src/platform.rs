use std::collections::BTreeSet;
use std::path::PathBuf;

use crate::{GogRegistryEntry, StoreIdentity, SupportedGame};

#[cfg(windows)]
use winreg::RegKey;
#[cfg(windows)]
use winreg::enums::{
    HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_READ, KEY_WOW64_32KEY, KEY_WOW64_64KEY,
};

#[cfg(windows)]
pub(crate) fn steam_install_roots() -> Vec<PathBuf> {
    let mut roots = BTreeSet::new();
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    read_steam_key(&hkcu, "Software\\Valve\\Steam", KEY_READ, &mut roots);

    let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
    for view in [KEY_WOW64_32KEY, KEY_WOW64_64KEY] {
        read_steam_key(&hklm, "Software\\Valve\\Steam", KEY_READ | view, &mut roots);
    }
    roots.into_iter().collect()
}

#[cfg(not(windows))]
pub(crate) fn steam_install_roots() -> Vec<PathBuf> {
    vec![]
}

#[cfg(windows)]
fn read_steam_key(root: &RegKey, key_path: &str, flags: u32, roots: &mut BTreeSet<PathBuf>) {
    let Ok(key) = root.open_subkey_with_flags(key_path, flags) else {
        return;
    };
    for value_name in ["SteamPath", "InstallPath"] {
        if let Ok(value) = key.get_value::<String, _>(value_name) {
            roots.insert(PathBuf::from(value.replace('/', "\\")));
        }
    }
}

pub(crate) fn epic_manifest_directory() -> Option<PathBuf> {
    std::env::var_os("PROGRAMDATA").map(|root| {
        PathBuf::from(root)
            .join("Epic")
            .join("EpicGamesLauncher")
            .join("Data")
            .join("Manifests")
    })
}

#[cfg(windows)]
pub(crate) fn gog_registry_entries(games: &[SupportedGame]) -> Vec<GogRegistryEntry> {
    let product_ids = games
        .iter()
        .flat_map(|game| &game.identities)
        .filter_map(|identity| match identity {
            StoreIdentity::Gog { product_id } => Some(product_id.as_str()),
            _ => None,
        })
        .collect::<BTreeSet<_>>();
    let mut entries = Vec::new();
    for product_id in product_ids {
        discover_gog_game_key(product_id, &mut entries);
        discover_gog_uninstall_key(product_id, &mut entries);
    }
    entries.sort_by(|left, right| {
        (&left.product_id, &left.install_path).cmp(&(&right.product_id, &right.install_path))
    });
    entries.dedup_by(|left, right| {
        left.product_id == right.product_id && left.install_path == right.install_path
    });
    entries
}

#[cfg(not(windows))]
pub(crate) fn gog_registry_entries(_games: &[SupportedGame]) -> Vec<GogRegistryEntry> {
    vec![]
}

#[cfg(windows)]
fn discover_gog_game_key(product_id: &str, entries: &mut Vec<GogRegistryEntry>) {
    for hive in [HKEY_LOCAL_MACHINE, HKEY_CURRENT_USER] {
        let root = RegKey::predef(hive);
        for view in [KEY_WOW64_32KEY, KEY_WOW64_64KEY] {
            let key_path = format!("Software\\GOG.com\\Games\\{product_id}");
            let Ok(key) = root.open_subkey_with_flags(key_path, KEY_READ | view) else {
                continue;
            };
            let Ok(path) = key.get_value::<String, _>("path") else {
                continue;
            };
            let executable = key
                .get_value::<String, _>("exe")
                .ok()
                .or_else(|| key.get_value::<String, _>("EXE").ok());
            entries.push(GogRegistryEntry {
                product_id: product_id.to_owned(),
                install_path: PathBuf::from(path),
                executable,
            });
        }
    }
}

#[cfg(windows)]
fn discover_gog_uninstall_key(product_id: &str, entries: &mut Vec<GogRegistryEntry>) {
    for hive in [HKEY_LOCAL_MACHINE, HKEY_CURRENT_USER] {
        let root = RegKey::predef(hive);
        for view in [KEY_WOW64_32KEY, KEY_WOW64_64KEY] {
            let Ok(uninstall) = root.open_subkey_with_flags(
                "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall",
                KEY_READ | view,
            ) else {
                continue;
            };
            for key_name in uninstall.enum_keys().filter_map(Result::ok) {
                if !key_name.contains(product_id) {
                    continue;
                }
                let Ok(key) = uninstall.open_subkey_with_flags(&key_name, KEY_READ | view) else {
                    continue;
                };
                let Ok(path) = key.get_value::<String, _>("InstallLocation") else {
                    continue;
                };
                let executable = key.get_value::<String, _>("DisplayIcon").ok();
                entries.push(GogRegistryEntry {
                    product_id: product_id.to_owned(),
                    install_path: PathBuf::from(path),
                    executable,
                });
            }
        }
    }
}
