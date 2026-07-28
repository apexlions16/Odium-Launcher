use std::fs::{self, File, OpenOptions};
use std::io::{self, Read};
use std::path::{Component, Path, PathBuf};

use cap_fs_ext::{DirExt, FollowSymlinks, OpenOptionsFollowExt};
use cap_std::{
    ambient_authority,
    fs::{Dir, OpenOptions as CapabilityOpenOptions},
};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use thiserror::Error;

mod platform;
mod vdf;

const MAX_MANIFEST_BYTES: u64 = 4 * 1024 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum GameStore {
    Steam,
    Epic,
    Gog,
    Manual,
}

impl GameStore {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Steam => "steam",
            Self::Epic => "epic",
            Self::Gog => "gog",
            Self::Manual => "manual",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StoreIdentity {
    Steam {
        app_id: String,
    },
    Epic {
        app_name: String,
        catalog_item_id: String,
        namespace: String,
    },
    Gog {
        product_id: String,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileProbe {
    pub relative_path: String,
    pub expected_size: Option<u64>,
    pub sha256: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VersionSignature {
    pub id: String,
    pub files: Vec<FileProbe>,
    pub accepted_build_ids: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SupportedGame {
    pub project_id: String,
    pub display_name: String,
    pub identities: Vec<StoreIdentity>,
    pub executable_candidates: Vec<String>,
    pub required_files: Vec<String>,
    pub signatures: Vec<VersionSignature>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DetectionIssue {
    pub store: GameStore,
    pub support_code: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanReport {
    pub installations: Vec<DetectedGame>,
    pub issues: Vec<DetectionIssue>,
}

pub trait GameStoreProvider: Send + Sync {
    fn store(&self) -> GameStore;
    fn is_available(&self) -> bool;

    /// Returns verified library roots known to this provider.
    ///
    /// # Errors
    ///
    /// Returns [`DetectionError`] when store metadata is unsafe or unreadable.
    fn library_folders(&self) -> Result<Vec<PathBuf>, DetectionError>;
    fn scan(&self, games: &[SupportedGame]) -> ScanReport;
}

#[derive(Default)]
pub struct DetectionEngine {
    providers: Vec<Box<dyn GameStoreProvider>>,
}

impl DetectionEngine {
    #[must_use]
    pub fn new(providers: Vec<Box<dyn GameStoreProvider>>) -> Self {
        Self { providers }
    }

    #[must_use]
    pub fn scan(&self, games: &[SupportedGame]) -> ScanReport {
        let mut report = ScanReport::default();
        for provider in &self.providers {
            if !provider.is_available() {
                continue;
            }
            let provider_report = provider.scan(games);
            report.installations.extend(provider_report.installations);
            report.issues.extend(provider_report.issues);
        }
        report.installations.sort_by(|left, right| {
            (
                &left.project_id,
                left.store,
                &left.store_game_id,
                &left.install_path,
            )
                .cmp(&(
                    &right.project_id,
                    right.store,
                    &right.store_game_id,
                    &right.install_path,
                ))
        });
        report.installations.dedup_by(|left, right| {
            left.project_id == right.project_id
                && left.store == right.store
                && left.store_game_id == right.store_game_id
                && left.install_path == right.install_path
        });
        report
    }
}

#[must_use]
pub fn scan_system(games: &[SupportedGame]) -> ScanReport {
    let mut providers: Vec<Box<dyn GameStoreProvider>> = platform::steam_install_roots()
        .into_iter()
        .map(|root| Box::new(SteamProvider::from_install_root(root)) as Box<dyn GameStoreProvider>)
        .collect();
    if let Some(manifests) = platform::epic_manifest_directory() {
        providers.push(Box::new(EpicProvider::from_manifest_directory(manifests)));
    }
    providers.push(Box::new(GogProvider::from_registry_entries(
        platform::gog_registry_entries(games),
    )));
    DetectionEngine::new(providers).scan(games)
}

#[must_use]
pub fn builtin_supported_games() -> Vec<SupportedGame> {
    vec![SupportedGame {
        project_id: "miside".to_owned(),
        display_name: "MiSide".to_owned(),
        identities: vec![StoreIdentity::Steam {
            app_id: "2527500".to_owned(),
        }],
        executable_candidates: vec!["MiSideFull.exe".to_owned()],
        required_files: vec!["MiSideFull_Data".to_owned()],
        signatures: vec![VersionSignature {
            id: "miside-steam-19029065".to_owned(),
            files: vec![
                FileProbe {
                    relative_path: "MiSideFull.exe".to_owned(),
                    expected_size: Some(884_240),
                    sha256: Some(
                        "562723c950c2be95ecbdc516530aee56b97837e2ac6610b8b5bce394e23022c0"
                            .to_owned(),
                    ),
                },
                FileProbe {
                    relative_path: "MiSideFull_Data/globalgamemanagers".to_owned(),
                    expected_size: Some(798_116),
                    sha256: Some(
                        "fab2e0f629a00af7a46d11a9db4e1c0a0c6c08bd41745e1e1b32b3a9a1928ef0"
                            .to_owned(),
                    ),
                },
            ],
            accepted_build_ids: vec!["19029065".to_owned()],
        }],
    }]
}

pub struct SteamProvider {
    install_root: PathBuf,
}

pub struct EpicProvider {
    manifest_directory: PathBuf,
}

impl EpicProvider {
    #[must_use]
    pub fn from_manifest_directory(manifest_directory: PathBuf) -> Self {
        Self { manifest_directory }
    }
}

impl GameStoreProvider for EpicProvider {
    fn store(&self) -> GameStore {
        GameStore::Epic
    }

    fn is_available(&self) -> bool {
        self.manifest_directory.is_dir()
    }

    fn library_folders(&self) -> Result<Vec<PathBuf>, DetectionError> {
        epic_library_folders(&self.manifest_directory)
    }

    fn scan(&self, games: &[SupportedGame]) -> ScanReport {
        scan_epic(self, games)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GogRegistryEntry {
    pub product_id: String,
    pub install_path: PathBuf,
    pub executable: Option<String>,
}

pub struct GogProvider {
    entries: Vec<GogRegistryEntry>,
}

impl GogProvider {
    #[must_use]
    pub fn from_registry_entries(entries: Vec<GogRegistryEntry>) -> Self {
        Self { entries }
    }
}

impl GameStoreProvider for GogProvider {
    fn store(&self) -> GameStore {
        GameStore::Gog
    }

    fn is_available(&self) -> bool {
        !self.entries.is_empty()
    }

    fn library_folders(&self) -> Result<Vec<PathBuf>, DetectionError> {
        Ok(self
            .entries
            .iter()
            .filter_map(|entry| entry.install_path.canonicalize().ok())
            .collect())
    }

    fn scan(&self, games: &[SupportedGame]) -> ScanReport {
        let mut report = ScanReport::default();
        for entry in &self.entries {
            for game in games {
                let matches = game.identities.iter().any(|identity| {
                    matches!(
                        identity,
                        StoreIdentity::Gog { product_id } if product_id == &entry.product_id
                    )
                });
                if !matches {
                    continue;
                }
                match detect_gog_installation(game, entry) {
                    Ok(installation) => report.installations.push(installation),
                    Err(error) => report.issues.push(issue(GameStore::Gog, &error)),
                }
            }
        }
        report
    }
}

impl SteamProvider {
    #[must_use]
    pub fn from_install_root(install_root: PathBuf) -> Self {
        Self { install_root }
    }
}

impl GameStoreProvider for SteamProvider {
    fn store(&self) -> GameStore {
        GameStore::Steam
    }

    fn is_available(&self) -> bool {
        self.install_root.is_dir()
    }

    fn library_folders(&self) -> Result<Vec<PathBuf>, DetectionError> {
        steam_library_folders(&self.install_root)
    }

    fn scan(&self, games: &[SupportedGame]) -> ScanReport {
        scan_steam(self, games)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", content = "value", rename_all = "kebab-case")]
pub enum LaunchTarget {
    Uri(String),
    Executable(PathBuf),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DetectedGame {
    pub project_id: String,
    pub display_name: String,
    pub store: GameStore,
    pub store_game_id: String,
    pub install_path: PathBuf,
    pub executable_path: PathBuf,
    pub launch_target: LaunchTarget,
    pub build_id: Option<String>,
    pub signature_id: String,
}

#[derive(Debug, Error)]
pub enum DetectionError {
    #[error("game detection could not read local installation data")]
    Io(#[source] io::Error),
    #[error("trusted game definition is invalid")]
    InvalidDefinition,
    #[error("expected game executable was not found")]
    MissingExecutable,
    #[error("required game file was not found")]
    MissingRequiredFile,
    #[error("selected game folder could not be verified")]
    VerificationFailed,
    #[error("store manifest exceeds the safe read limit")]
    ManifestTooLarge,
    #[error("store manifest is malformed")]
    MalformedManifest,
}

impl DetectionError {
    #[must_use]
    pub const fn support_code(&self) -> &'static str {
        match self {
            Self::ManifestTooLarge => "ODIUM-GAME-016",
            Self::MalformedManifest => "ODIUM-GAME-017",
            _ => "ODIUM-GAME-005",
        }
    }
}

/// Validates a user-selected game folder against a trusted game definition.
///
/// # Errors
///
/// Returns [`DetectionError`] when the folder does not prove the presence of
/// the supported game.
pub fn validate_manual_path(
    game: &SupportedGame,
    candidate: &Path,
) -> Result<DetectedGame, DetectionError> {
    validate_detected_path(
        game,
        candidate,
        GameStore::Manual,
        format!("manual:{}", game.project_id),
        None,
        None,
    )
}

fn validate_detected_path(
    game: &SupportedGame,
    candidate: &Path,
    store: GameStore,
    store_game_id: String,
    launch_uri: Option<String>,
    build_id: Option<String>,
) -> Result<DetectedGame, DetectionError> {
    let root = candidate.canonicalize().map_err(DetectionError::Io)?;
    if !root.is_dir() || game.signatures.is_empty() {
        return Err(DetectionError::InvalidDefinition);
    }

    let executable_path = game
        .executable_candidates
        .iter()
        .find_map(|relative| {
            open_verified_file(&root, relative)
                .ok()
                .map(|(path, _)| path)
        })
        .ok_or(DetectionError::MissingExecutable)?;

    for required in &game.required_files {
        resolve_existing_path(&root, required).map_err(|_| DetectionError::MissingRequiredFile)?;
    }

    let signature = game
        .signatures
        .iter()
        .filter(|signature| signature.files.len() >= 2)
        .filter(|signature| {
            signature.accepted_build_ids.is_empty()
                || store == GameStore::Manual
                || build_id
                    .as_ref()
                    .is_some_and(|build_id| signature.accepted_build_ids.contains(build_id))
        })
        .find(|signature| signature_matches(&root, signature).unwrap_or(false))
        .ok_or(DetectionError::VerificationFailed)?;

    Ok(DetectedGame {
        project_id: game.project_id.clone(),
        display_name: game.display_name.clone(),
        store,
        store_game_id,
        install_path: root,
        executable_path: executable_path.clone(),
        launch_target: launch_uri.map_or_else(
            || LaunchTarget::Executable(executable_path),
            LaunchTarget::Uri,
        ),
        build_id,
        signature_id: signature.id.clone(),
    })
}

fn steam_library_folders(install_root: &Path) -> Result<Vec<PathBuf>, DetectionError> {
    let root = install_root.canonicalize().map_err(DetectionError::Io)?;
    let mut libraries = std::collections::BTreeSet::from([root]);
    let manifest_path = install_root.join("steamapps").join("libraryfolders.vdf");
    if !manifest_path.exists() {
        return Ok(libraries.into_iter().collect());
    }

    let manifest = vdf::parse(&read_limited_text(&manifest_path)?)?;
    let folders =
        vdf::object(&manifest, "libraryfolders").ok_or(DetectionError::MalformedManifest)?;
    for value in folders.values() {
        let path = match value {
            vdf::VdfValue::String(path) => Some(path.as_str()),
            vdf::VdfValue::Object(folder) => vdf::string(folder, "path"),
        };
        if let Some(path) = path
            && let Ok(canonical) = Path::new(path).canonicalize()
            && canonical.is_dir()
        {
            libraries.insert(canonical);
        }
    }
    Ok(libraries.into_iter().collect())
}

fn scan_steam(provider: &SteamProvider, games: &[SupportedGame]) -> ScanReport {
    let libraries = match provider.library_folders() {
        Ok(libraries) => libraries,
        Err(error) => {
            return ScanReport {
                installations: vec![],
                issues: vec![issue(GameStore::Steam, &error)],
            };
        }
    };
    let mut report = ScanReport::default();
    for game in games {
        for identity in &game.identities {
            let StoreIdentity::Steam { app_id } = identity else {
                continue;
            };
            for library in &libraries {
                let manifest_path = library
                    .join("steamapps")
                    .join(format!("appmanifest_{app_id}.acf"));
                if !manifest_path.is_file() {
                    continue;
                }
                match detect_steam_installation(game, app_id, library, &manifest_path) {
                    Ok(installation) => report.installations.push(installation),
                    Err(error) => report.issues.push(issue(GameStore::Steam, &error)),
                }
            }
        }
    }
    report
}

fn detect_steam_installation(
    game: &SupportedGame,
    app_id: &str,
    library: &Path,
    manifest_path: &Path,
) -> Result<DetectedGame, DetectionError> {
    let manifest = vdf::parse(&read_limited_text(manifest_path)?)?;
    let app_state = vdf::object(&manifest, "AppState").ok_or(DetectionError::MalformedManifest)?;
    if vdf::string(app_state, "appid") != Some(app_id) {
        return Err(DetectionError::MalformedManifest);
    }
    let state_flags = vdf::string(app_state, "StateFlags")
        .and_then(|value| value.parse::<u64>().ok())
        .ok_or(DetectionError::MalformedManifest)?;
    if state_flags & 4 == 0 {
        return Err(DetectionError::VerificationFailed);
    }
    let install_directory =
        vdf::string(app_state, "installdir").ok_or(DetectionError::MalformedManifest)?;
    let common = library.join("steamapps").join("common");
    let install_path = resolve_existing_path(
        &common.canonicalize().map_err(DetectionError::Io)?,
        install_directory,
    )?;
    let build_id = vdf::string(app_state, "buildid").map(ToOwned::to_owned);

    validate_detected_path(
        game,
        &install_path,
        GameStore::Steam,
        app_id.to_owned(),
        Some(format!("steam://rungameid/{app_id}")),
        build_id,
    )
}

fn read_limited_text(path: &Path) -> Result<String, DetectionError> {
    let mut file = open_path_without_links(path)?;
    if file.metadata().map_err(DetectionError::Io)?.len() > MAX_MANIFEST_BYTES {
        return Err(DetectionError::ManifestTooLarge);
    }
    let mut payload = Vec::new();
    file.by_ref()
        .take(MAX_MANIFEST_BYTES + 1)
        .read_to_end(&mut payload)
        .map_err(DetectionError::Io)?;
    if payload.len() as u64 > MAX_MANIFEST_BYTES {
        return Err(DetectionError::ManifestTooLarge);
    }
    String::from_utf8(payload).map_err(|_| DetectionError::MalformedManifest)
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "PascalCase")]
struct EpicManifest {
    app_name: String,
    catalog_item_id: String,
    catalog_namespace: String,
    install_location: PathBuf,
    launch_executable: String,
    app_version_string: String,
    #[serde(rename = "bIsIncompleteInstall", default)]
    incomplete_install: bool,
}

fn read_epic_manifests(
    directory: &Path,
) -> Result<(Vec<EpicManifest>, Vec<DetectionIssue>), DetectionError> {
    if !directory.is_dir() {
        return Ok((vec![], vec![]));
    }
    let mut manifests = Vec::new();
    let mut issues = Vec::new();
    for entry in fs::read_dir(directory).map_err(DetectionError::Io)? {
        let entry = match entry {
            Ok(entry) => entry,
            Err(error) => {
                issues.push(issue(GameStore::Epic, &DetectionError::Io(error)));
                continue;
            }
        };
        if entry.path().extension().and_then(|value| value.to_str()) != Some("item") {
            continue;
        }
        match read_limited_text(&entry.path()).and_then(|payload| {
            serde_json::from_str(&payload).map_err(|_| DetectionError::MalformedManifest)
        }) {
            Ok(manifest) => manifests.push(manifest),
            Err(error) => issues.push(issue(GameStore::Epic, &error)),
        }
    }
    Ok((manifests, issues))
}

fn epic_library_folders(directory: &Path) -> Result<Vec<PathBuf>, DetectionError> {
    let mut folders = std::collections::BTreeSet::new();
    for manifest in read_epic_manifests(directory)?.0 {
        if manifest.incomplete_install {
            continue;
        }
        if let Ok(path) = manifest.install_location.canonicalize() {
            folders.insert(path);
        }
    }
    Ok(folders.into_iter().collect())
}

fn scan_epic(provider: &EpicProvider, games: &[SupportedGame]) -> ScanReport {
    let (manifests, issues) = match read_epic_manifests(&provider.manifest_directory) {
        Ok(result) => result,
        Err(error) => {
            return ScanReport {
                installations: vec![],
                issues: vec![issue(GameStore::Epic, &error)],
            };
        }
    };
    let mut report = ScanReport {
        installations: vec![],
        issues,
    };
    for manifest in manifests {
        if manifest.incomplete_install {
            continue;
        }
        for game in games {
            let matches = game.identities.iter().any(|identity| {
                matches!(
                    identity,
                    StoreIdentity::Epic {
                        app_name,
                        catalog_item_id,
                        namespace,
                    } if app_name == &manifest.app_name
                        && catalog_item_id == &manifest.catalog_item_id
                        && namespace == &manifest.catalog_namespace
                )
            });
            if !matches {
                continue;
            }
            match detect_epic_installation(game, &manifest) {
                Ok(installation) => report.installations.push(installation),
                Err(error) => report.issues.push(issue(GameStore::Epic, &error)),
            }
        }
    }
    report
}

fn detect_epic_installation(
    game: &SupportedGame,
    manifest: &EpicManifest,
) -> Result<DetectedGame, DetectionError> {
    if !safe_store_identifier(&manifest.app_name)
        || !safe_store_identifier(&manifest.catalog_item_id)
        || !safe_store_identifier(&manifest.catalog_namespace)
    {
        return Err(DetectionError::MalformedManifest);
    }
    let root = manifest
        .install_location
        .canonicalize()
        .map_err(DetectionError::Io)?;
    let launch_executable = resolve_existing_path(&root, &manifest.launch_executable)?;
    if !launch_executable.is_file() {
        return Err(DetectionError::MissingExecutable);
    }
    let launch_uri = format!(
        "com.epicgames.launcher://apps/{}%3A{}%3A{}?action=launch&silent=true",
        manifest.catalog_namespace, manifest.catalog_item_id, manifest.app_name
    );
    validate_detected_path(
        game,
        &root,
        GameStore::Epic,
        manifest.catalog_item_id.clone(),
        Some(launch_uri),
        Some(manifest.app_version_string.clone()),
    )
}

fn safe_store_identifier(value: &str) -> bool {
    !value.is_empty()
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.'))
}

fn detect_gog_installation(
    game: &SupportedGame,
    entry: &GogRegistryEntry,
) -> Result<DetectedGame, DetectionError> {
    if !safe_store_identifier(&entry.product_id) {
        return Err(DetectionError::MalformedManifest);
    }
    let root = entry
        .install_path
        .canonicalize()
        .map_err(DetectionError::Io)?;
    if let Some(executable) = &entry.executable {
        let executable =
            parse_gog_executable(executable).ok_or(DetectionError::MalformedManifest)?;
        let executable_path = Path::new(executable);
        let resolved = if executable_path.is_absolute() {
            executable_path.canonicalize().map_err(DetectionError::Io)?
        } else {
            resolve_existing_path(&root, executable)?
        };
        if !resolved.starts_with(&root) || !resolved.is_file() {
            return Err(DetectionError::MissingExecutable);
        }
    }
    validate_detected_path(
        game,
        &root,
        GameStore::Gog,
        entry.product_id.clone(),
        Some(format!("goggalaxy://launch/{}", entry.product_id)),
        None,
    )
}

fn parse_gog_executable(value: &str) -> Option<&str> {
    let value = value.trim();
    let path = value
        .rsplit_once(',')
        .filter(|(_, icon_index)| icon_index.trim().parse::<i32>().is_ok())
        .map_or(value, |(path, _)| path)
        .trim()
        .trim_matches('"')
        .trim();
    (!path.is_empty()).then_some(path)
}

fn issue(store: GameStore, error: &DetectionError) -> DetectionIssue {
    DetectionIssue {
        store,
        support_code: error.support_code().to_owned(),
    }
}

fn resolve_existing_path(root: &Path, relative: &str) -> Result<PathBuf, DetectionError> {
    let relative = Path::new(relative);
    if relative.as_os_str().is_empty()
        || relative
            .components()
            .any(|component| !matches!(component, Component::Normal(_)))
    {
        return Err(DetectionError::InvalidDefinition);
    }

    reject_link_components(root, relative)?;
    let resolved = root
        .join(relative)
        .canonicalize()
        .map_err(DetectionError::Io)?;
    if !resolved.starts_with(root) {
        return Err(DetectionError::InvalidDefinition);
    }
    Ok(resolved)
}

fn signature_matches(root: &Path, signature: &VersionSignature) -> Result<bool, DetectionError> {
    for probe in &signature.files {
        let (_path, mut file) = open_verified_file(root, &probe.relative_path)?;
        let metadata = file.metadata().map_err(DetectionError::Io)?;
        if !metadata.is_file() {
            return Ok(false);
        }
        if probe
            .expected_size
            .is_some_and(|expected| metadata.len() != expected)
        {
            return Ok(false);
        }
        if let Some(expected_hash) = &probe.sha256 {
            if expected_hash.len() != 64
                || !expected_hash.bytes().all(|byte| byte.is_ascii_hexdigit())
            {
                return Err(DetectionError::InvalidDefinition);
            }
            if !hash_file(&mut file)?.eq_ignore_ascii_case(expected_hash) {
                return Ok(false);
            }
        }
    }
    Ok(true)
}

fn hash_file(file: &mut File) -> Result<String, DetectionError> {
    let mut buffer = vec![0_u8; 64 * 1024];
    let mut hasher = Sha256::new();
    loop {
        let count = file.read(&mut buffer).map_err(DetectionError::Io)?;
        if count == 0 {
            break;
        }
        hasher.update(&buffer[..count]);
    }
    Ok(format!("{:x}", hasher.finalize()))
}

fn open_verified_file(root: &Path, relative: &str) -> Result<(PathBuf, File), DetectionError> {
    let path = resolve_existing_path(root, relative)?;
    let components = Path::new(relative)
        .components()
        .map(|component| match component {
            Component::Normal(name) => Ok(name),
            _ => Err(DetectionError::InvalidDefinition),
        })
        .collect::<Result<Vec<_>, _>>()?;
    let (file_name, parents) = components
        .split_last()
        .ok_or(DetectionError::InvalidDefinition)?;
    let mut directory =
        Dir::open_ambient_dir(root, ambient_authority()).map_err(DetectionError::Io)?;
    for parent in parents {
        directory = directory
            .open_dir_nofollow(parent)
            .map_err(DetectionError::Io)?;
    }
    let mut options = CapabilityOpenOptions::new();
    options.read(true).follow(FollowSymlinks::No);
    let file = directory
        .open_with(file_name, &options)
        .map_err(DetectionError::Io)?;
    if !file.metadata().map_err(DetectionError::Io)?.is_file() {
        return Err(DetectionError::MissingExecutable);
    }
    Ok((path, file.into_std()))
}

fn open_path_without_links(path: &Path) -> Result<File, DetectionError> {
    if path
        .symlink_metadata()
        .map_err(DetectionError::Io)?
        .file_type()
        .is_symlink()
    {
        return Err(DetectionError::InvalidDefinition);
    }
    OpenOptions::new()
        .read(true)
        .open(path)
        .map_err(DetectionError::Io)
}

fn reject_link_components(root: &Path, relative: &Path) -> Result<(), DetectionError> {
    let mut current = root.to_path_buf();
    for component in relative.components() {
        let Component::Normal(component) = component else {
            return Err(DetectionError::InvalidDefinition);
        };
        current.push(component);
        let metadata = current.symlink_metadata().map_err(DetectionError::Io)?;
        if metadata.file_type().is_symlink() {
            return Err(DetectionError::InvalidDefinition);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::{FileProbe, GameStore, SupportedGame, VersionSignature, validate_manual_path};

    #[test]
    fn gog_display_icon_removes_the_icon_index_after_unquoting() {
        assert_eq!(
            super::parse_gog_executable(r#""C:\Games\Fixture\Game.exe",0"#),
            Some(r"C:\Games\Fixture\Game.exe")
        );
    }

    #[test]
    fn manual_folder_is_accepted_only_when_executable_base_file_and_signature_match() {
        let directory = tempfile::tempdir().expect("temporary directory");
        fs::write(directory.path().join("MiSideFull.exe"), b"executable").expect("write exe");
        fs::create_dir(directory.path().join("Data")).expect("create data directory");
        fs::write(
            directory.path().join("Data").join("sharedassets0.assets"),
            b"abc",
        )
        .expect("write signature file");
        let game = SupportedGame {
            project_id: "miside".to_owned(),
            display_name: "MiSide".to_owned(),
            identities: vec![],
            executable_candidates: vec!["MiSideFull.exe".to_owned()],
            required_files: vec!["Data".to_owned()],
            signatures: vec![VersionSignature {
                id: "miside-fixture-v1".to_owned(),
                files: vec![
                    FileProbe {
                        relative_path: "MiSideFull.exe".to_owned(),
                        expected_size: Some(10),
                        sha256: None,
                    },
                    FileProbe {
                        relative_path: "Data/sharedassets0.assets".to_owned(),
                        expected_size: Some(3),
                        sha256: Some(
                            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
                                .to_owned(),
                        ),
                    },
                ],
                accepted_build_ids: vec![],
            }],
        };

        let detected = validate_manual_path(&game, directory.path()).expect("valid game folder");

        assert_eq!(detected.project_id, "miside");
        assert_eq!(detected.store, GameStore::Manual);
        assert_eq!(detected.signature_id, "miside-fixture-v1");
        assert_eq!(
            detected.executable_path,
            directory
                .path()
                .join("MiSideFull.exe")
                .canonicalize()
                .unwrap()
        );
    }

    #[test]
    fn steam_provider_discovers_secondary_library_manifest_and_verified_installation() {
        use super::{GameStoreProvider, SteamProvider, StoreIdentity};

        let directory = tempfile::tempdir().expect("temporary directory");
        let steam_root = directory.path().join("Steam");
        let library_root = directory.path().join("SecondaryLibrary");
        fs::create_dir_all(steam_root.join("steamapps")).expect("create Steam directory");
        fs::create_dir_all(
            library_root
                .join("steamapps")
                .join("common")
                .join("MiSide")
                .join("Data"),
        )
        .expect("create game directory");
        fs::write(
            library_root
                .join("steamapps")
                .join("common")
                .join("MiSide")
                .join("MiSideFull.exe"),
            b"executable",
        )
        .expect("write executable");
        fs::write(
            library_root
                .join("steamapps")
                .join("common")
                .join("MiSide")
                .join("Data")
                .join("sharedassets0.assets"),
            b"assets",
        )
        .expect("write signature");
        let escaped_library = library_root.to_string_lossy().replace('\\', r"\\");
        fs::write(
            steam_root.join("steamapps").join("libraryfolders.vdf"),
            format!(
                r#""libraryfolders"
{{
  "0" {{ "path" "{}" }}
  "1" {{ "path" "{escaped_library}" }}
}}"#,
                steam_root.to_string_lossy().replace('\\', r"\\")
            ),
        )
        .expect("write libraryfolders");
        fs::write(
            library_root
                .join("steamapps")
                .join("appmanifest_2527500.acf"),
            r#""AppState"
{
  "appid" "2527500"
  "installdir" "MiSide"
  "StateFlags" "4"
  "buildid" "16021524"
}"#,
        )
        .expect("write appmanifest");
        let game = SupportedGame {
            project_id: "miside".to_owned(),
            display_name: "MiSide".to_owned(),
            identities: vec![StoreIdentity::Steam {
                app_id: "2527500".to_owned(),
            }],
            executable_candidates: vec!["MiSideFull.exe".to_owned()],
            required_files: vec!["Data".to_owned()],
            signatures: vec![VersionSignature {
                id: "fixture-v1".to_owned(),
                files: vec![
                    FileProbe {
                        relative_path: "MiSideFull.exe".to_owned(),
                        expected_size: Some(10),
                        sha256: None,
                    },
                    FileProbe {
                        relative_path: "Data/sharedassets0.assets".to_owned(),
                        expected_size: Some(6),
                        sha256: None,
                    },
                ],
                accepted_build_ids: vec!["16021524".to_owned()],
            }],
        };

        let report = SteamProvider::from_install_root(steam_root).scan(std::slice::from_ref(&game));

        assert!(report.issues.is_empty());
        assert_eq!(report.installations.len(), 1);
        assert_eq!(report.installations[0].store, GameStore::Steam);
        assert_eq!(report.installations[0].store_game_id, "2527500");
        assert_eq!(
            report.installations[0].build_id.as_deref(),
            Some("16021524")
        );
    }

    #[test]
    fn epic_provider_matches_catalog_identity_and_rejects_incomplete_metadata() {
        use super::{EpicProvider, GameStoreProvider, StoreIdentity};

        let directory = tempfile::tempdir().expect("temporary directory");
        let manifests = directory.path().join("Manifests");
        let install = directory.path().join("EpicGame");
        fs::create_dir_all(&manifests).expect("create manifest directory");
        fs::create_dir_all(install.join("Data")).expect("create game data");
        fs::write(install.join("Game.exe"), b"executable").expect("write executable");
        fs::write(install.join("Data").join("core.pak"), b"assets").expect("write signature");
        fs::write(
            manifests.join("game.item"),
            serde_json::json!({
                "AppName": "OdiumFixture",
                "CatalogItemId": "catalog-fixture",
                "CatalogNamespace": "namespace-fixture",
                "InstallLocation": install,
                "LaunchExecutable": "Game.exe",
                "AppVersionString": "1.8.4",
                "bIsIncompleteInstall": false
            })
            .to_string(),
        )
        .expect("write Epic manifest");
        fs::write(manifests.join("malformed.item"), "{not-json")
            .expect("write malformed Epic manifest");
        fs::write(
            manifests.join("incomplete.item"),
            serde_json::json!({
                "AppName": "OdiumFixture",
                "CatalogItemId": "catalog-fixture",
                "CatalogNamespace": "namespace-fixture",
                "InstallLocation": install,
                "LaunchExecutable": "Game.exe",
                "AppVersionString": "1.8.4",
                "bIsIncompleteInstall": true
            })
            .to_string(),
        )
        .expect("write incomplete Epic manifest");
        let game = SupportedGame {
            project_id: "fixture".to_owned(),
            display_name: "Fixture".to_owned(),
            identities: vec![StoreIdentity::Epic {
                app_name: "OdiumFixture".to_owned(),
                catalog_item_id: "catalog-fixture".to_owned(),
                namespace: "namespace-fixture".to_owned(),
            }],
            executable_candidates: vec!["Game.exe".to_owned()],
            required_files: vec!["Data".to_owned()],
            signatures: vec![VersionSignature {
                id: "fixture-v1".to_owned(),
                files: vec![
                    FileProbe {
                        relative_path: "Game.exe".to_owned(),
                        expected_size: Some(10),
                        sha256: None,
                    },
                    FileProbe {
                        relative_path: "Data/core.pak".to_owned(),
                        expected_size: Some(6),
                        sha256: None,
                    },
                ],
                accepted_build_ids: vec!["1.8.4".to_owned()],
            }],
        };

        let report = EpicProvider::from_manifest_directory(manifests).scan(&[game]);

        assert_eq!(report.issues.len(), 1);
        assert_eq!(report.issues[0].support_code, "ODIUM-GAME-017");
        assert_eq!(report.installations.len(), 1);
        assert_eq!(report.installations[0].store, GameStore::Epic);
        assert_eq!(report.installations[0].build_id.as_deref(), Some("1.8.4"));
    }

    #[test]
    fn gog_provider_requires_product_identity_and_verified_executable() {
        use super::{GameStoreProvider, GogProvider, GogRegistryEntry, StoreIdentity};

        let directory = tempfile::tempdir().expect("temporary directory");
        fs::create_dir(directory.path().join("Data")).expect("create game data");
        fs::write(directory.path().join("Game.exe"), b"executable").expect("write executable");
        fs::write(directory.path().join("Data").join("core.pak"), b"assets")
            .expect("write signature");
        let provider = GogProvider::from_registry_entries(vec![GogRegistryEntry {
            product_id: "1207659000".to_owned(),
            install_path: directory.path().to_path_buf(),
            executable: Some("Game.exe".to_owned()),
        }]);
        let game = SupportedGame {
            project_id: "fixture".to_owned(),
            display_name: "Fixture".to_owned(),
            identities: vec![StoreIdentity::Gog {
                product_id: "1207659000".to_owned(),
            }],
            executable_candidates: vec!["Game.exe".to_owned()],
            required_files: vec!["Data".to_owned()],
            signatures: vec![VersionSignature {
                id: "fixture-v1".to_owned(),
                files: vec![
                    FileProbe {
                        relative_path: "Game.exe".to_owned(),
                        expected_size: Some(10),
                        sha256: None,
                    },
                    FileProbe {
                        relative_path: "Data/core.pak".to_owned(),
                        expected_size: Some(6),
                        sha256: None,
                    },
                ],
                accepted_build_ids: vec![],
            }],
        };

        let report = provider.scan(&[game]);

        assert!(report.issues.is_empty());
        assert_eq!(report.installations.len(), 1);
        assert_eq!(report.installations[0].store, GameStore::Gog);
        assert_eq!(report.installations[0].store_game_id, "1207659000");
    }
}
