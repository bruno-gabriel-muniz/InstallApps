// Referência para infra/src/oci.rs. Validação pura, anterior ao transporte.
use super::*;
use sha2::{Digest, Sha256};
use serde_json::Value;

const ALLOWED: &[&str] = &[
    "docker.io/library/ubuntu:24.04",
    "docker.io/library/ubuntu:22.04",
    "quay.io/toolbx/ubuntu-toolbox:24.04",
    "quay.io/toolbx-images/debian-toolbox:13",
    "quay.io/toolbx-images/debian-toolbox:12",
];
const LIMIT: usize = 4 * 1024 * 1024;

pub(super) fn platform(reference: &str, arch: &str) -> Result<&'static str> {
    if !ALLOWED.contains(&reference) {
        return Err(error(Kind::Invalid, "Imagem fora do seletor."));
    }
    match arch {
        "x86_64" => Ok("amd64"),
        "aarch64" => Ok("arm64"),
        _ => Err(error(Kind::Incompatible, "Arquitetura sem mapeamento.")),
    }
}
fn invalid() -> Failure { error(Kind::Invalid, "Documento OCI inválido.") }

pub(super) fn checked_json(bytes: &[u8], descriptor: &Value) -> Result<Value> {
    if bytes.is_empty() || bytes.len() > LIMIT
        || descriptor["size"].as_u64() != Some(bytes.len() as u64) {
        return Err(invalid());
    }
    let digest = format!("sha256:{:x}", Sha256::digest(bytes));
    if descriptor["digest"].as_str() != Some(digest.as_str()) { return Err(invalid()); }
    serde_json::from_slice(bytes).map_err(|_| invalid())
}

pub(super) fn choose<'a>(index: &'a Value, arch: &str) -> Result<&'a Value> {
    let mut candidates = index["manifests"].as_array().ok_or_else(invalid)?.iter().filter(|d| {
        let p = &d["platform"];
        p["os"] == "linux" && p["architecture"] == arch
            && (p.get("variant").is_none() || (arch == "arm64" && p["variant"] == "v8"))
    });
    let incompatible = || error(Kind::Incompatible, "Plataforma ausente ou ambígua.");
    let one = candidates.next().ok_or_else(incompatible)?;
    if candidates.next().is_some() { return Err(incompatible()); }
    Ok(one)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn rejects_ambiguous_platform_and_changed_bytes() {
        let d = json!({"platform":{"os":"linux","architecture":"amd64"}});
        assert!(choose(&json!({"manifests":[d,d]}), "amd64").is_err());
        let bytes = b"{}";
        let desc = json!({"size":2,"digest":format!("sha256:{:x}",Sha256::digest(bytes))});
        assert!(checked_json(bytes,&desc).is_ok());
        assert!(checked_json(b"[]",&desc).is_err());
        assert!(platform("docker.io/library/ubuntu:latest","x86_64").is_err());
    }
}
