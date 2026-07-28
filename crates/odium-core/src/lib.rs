use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum OperationKind {
    DetectGame,
    DownloadPackage,
    VerifyPackage,
    InstallPackage,
    RepairInstallation,
    RemovePackage,
}

#[derive(Debug, Error)]
pub enum OdiumError {
    #[error("ağ işlemi başarısız oldu")]
    Network,
    #[error("manifest doğrulanamadı")]
    Manifest,
    #[error("dosya bütünlüğü doğrulanamadı")]
    Integrity,
    #[error("oyun kurulumu doğrulanamadı")]
    GameInstallation,
    #[error("dosya işlemi güvenlik politikası tarafından reddedildi")]
    SecurityBoundary,
}

impl OdiumError {
    #[must_use]
    pub const fn support_code(&self) -> &'static str {
        match self {
            Self::Network => "ODIUM-NET-001",
            Self::Manifest => "ODIUM-MANIFEST-002",
            Self::Integrity => "ODIUM-HASH-003",
            Self::GameInstallation => "ODIUM-GAME-005",
            Self::SecurityBoundary => "ODIUM-INSTALL-007",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::OdiumError;

    #[test]
    fn error_exposes_stable_support_code() {
        assert_eq!(
            OdiumError::SecurityBoundary.support_code(),
            "ODIUM-INSTALL-007"
        );
    }
}
