//! Adaptadores locais do InstallApps.
use installapps_core::contracts::*;
use serde::{Serialize, de::DeserializeOwned};
use std::{
    fs::{self, File},
    io::{self, Write as IoWrite},
    os::unix::fs::{OpenOptionsExt, PermissionsExt},
    path::{Path, PathBuf},
    sync::Mutex,
};

pub mod git;
pub mod store;

#[derive(Debug, thiserror::Error)]
enum StorageError {
    #[error("Erro no banco de dados. Confira espaço e permissões.")]
    Database(#[from] rusqlite::Error),
    #[error("Dados locais inválidos. Confira o arquivo.")]
    Json(#[from] serde_json::Error),
    #[error("Falha de arquivo. Confira o caminho e as permissões.")]
    File(#[from] io::Error),
}
fn error(kind: Kind, message: &str) -> Failure {
    Failure {
        kind,
        message: message.into(),
    }
}
fn storage(e: impl Into<StorageError>) -> Failure {
    error(Kind::Storage, &e.into().to_string())
}
fn json<T: Serialize>(v: &T) -> Result<String> {
    serde_json::to_string(v).map_err(storage)
}
fn parse<T: DeserializeOwned>(s: &str) -> Result<T> {
    serde_json::from_str(s).map_err(storage)
}
fn private(dir: &Path) -> Result<()> {
    fs::create_dir_all(dir).map_err(storage)?;
    fs::set_permissions(dir, fs::Permissions::from_mode(0o700)).map_err(storage)
}
pub mod archive;
pub mod ollama;
