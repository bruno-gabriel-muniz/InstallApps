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

mod git;
mod store;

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
mod archive;
mod creator;
mod flatpak;
mod oci;
mod ollama;
mod process;
mod system;

/// Abre armazenamento privado e compõe todas as portas de produção.
pub fn connect(dir: &Path) -> Result<impl InstallApps + use<>> {
    let db = store::Db::open(dir)?;
    tracing::info!("Catálogo aberto");
    Ok(installapps_core::service(
        db,
        git::Git(dir.into()),
        system::Linux::default(),
        ollama::Ollama::default(),
        process::Bash(system::Linux::default()),
        archive::JsonFile,
        creator::Creator::default(),
    ))
}
/// Raiz de dados XDG desta instalação.
pub fn directory() -> Result<PathBuf> {
    directories::BaseDirs::new()
        .map(|d| d.data_dir().join("installapps"))
        .ok_or_else(|| error(Kind::Storage, "Defina um diretório de dados."))
}
