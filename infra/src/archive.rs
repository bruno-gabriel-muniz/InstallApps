use super::*;
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::io::Read;

pub struct JsonFile;
const LIMIT: u64 = 16 * 1024 * 1024;
fn invalid() -> Failure {
    error(
        Kind::Invalid,
        "Confira formato, versões e limites do arquivo (v1 ou v2, 16 MiB).",
    )
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Document {
    schema_version: u8,
    name: String,
    theme: Theme,
    preamble: String,
    use_preamble: bool,
    default_agent: Option<Id>,
    timeout_secs: u32,
    agents: Vec<Contact>,
    scripts: Vec<Entry>,
    groups: Vec<Collection>,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Contact {
    id: Id,
    name: String,
    model: Option<String>,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Collection {
    id: Id,
    name: String,
    scripts: Vec<Id>,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Entry {
    id: Id,
    agent: Option<Id>,
    head: Id,
    versions: Vec<Version>,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Version {
    id: Id,
    created_utc: i64,
    name: String,
    description: String,
    bash: String,
    author: String,
    sha256: String,
    destination: Destination,
    distros: Vec<String>,
    arches: Vec<String>,
    requires: Vec<String>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "declaration"
    )]
    capabilities: Option<CapabilityDeclaration>,
}

fn declaration<'de, D: serde::Deserializer<'de>>(
    deserializer: D,
) -> std::result::Result<Option<CapabilityDeclaration>, D::Error> {
    CapabilityDeclaration::deserialize(deserializer).map(Some)
}

impl Document {
    fn encode(p: &Portable) -> Self {
        let l = &p.data;
        let s = &l.settings;
        Self {
            schema_version: 2,
            name: l.profile.name.clone(),
            theme: s.theme,
            preamble: s.preamble.clone(),
            use_preamble: s.use_preamble,
            default_agent: s.default_agent,
            timeout_secs: s.timeout_secs,
            agents: l
                .agents
                .iter()
                .map(|a| Contact {
                    id: a.id,
                    name: a.name.clone(),
                    model: match &a.provider {
                        Provider::Manual => None,
                        Provider::Ollama { model } => Some(model.clone()),
                    },
                })
                .collect(),
            groups: l
                .groups
                .iter()
                .map(|g| Collection {
                    id: g.id,
                    name: g.name.clone(),
                    scripts: g.scripts.clone(),
                })
                .collect(),
            scripts: l
                .scripts
                .iter()
                .map(|s| Entry {
                    id: s.id,
                    agent: s.agent,
                    head: s.head.id,
                    versions: p
                        .versions
                        .iter()
                        .filter(|r| r.script == s.id)
                        .map(|r| {
                            let d = &r.content;
                            let t = &d.target;
                            Version {
                                id: r.id,
                                created_utc: r.created_utc,
                                name: d.name.clone(),
                                description: d.description.clone(),
                                bash: d.bash.clone(),
                                author: d.author.clone(),
                                sha256: r.sha256.clone(),
                                destination: t.destination,
                                distros: t.distros.clone(),
                                arches: t.arches.clone(),
                                requires: t.requires.clone(),
                                capabilities: p
                                    .capabilities
                                    .iter()
                                    .find(|d| d.revision == r.id)
                                    .cloned(),
                            }
                        })
                        .collect(),
                })
                .collect(),
        }
    }
    fn decode(self) -> Result<Portable> {
        if !matches!(self.schema_version, 1 | 2)
            || self.agents.len() > 50
            || self.groups.len() > 200
            || self.scripts.len() > 500
            || self.scripts.iter().map(|s| s.versions.len()).sum::<usize>() > 2000
        {
            return Err(invalid());
        }
        let mut versions = vec![];
        let mut scripts = vec![];
        let mut capabilities = vec![];
        for s in self.scripts {
            if s.versions.last().map(|v| v.id) != Some(s.head) {
                return Err(invalid());
            }
            for v in s.versions {
                if let Some(declaration) = v.capabilities {
                    if self.schema_version != 2
                        || declaration.revision.is_nil()
                        || declaration.revision != v.id
                        || declaration.sha256 != v.sha256
                        || declaration.sha256 != format!("{:x}", Sha256::digest(v.bash.as_bytes()))
                    {
                        return Err(invalid());
                    }
                    capabilities.push(declaration);
                }
                versions.push(Revision {
                    id: v.id,
                    created_utc: v.created_utc,
                    script: s.id,
                    sha256: v.sha256,
                    commit: String::new(),
                    content: Draft {
                        name: v.name,
                        description: v.description,
                        bash: v.bash,
                        author: v.author,
                        target: Target {
                            destination: v.destination,
                            distros: v.distros,
                            arches: v.arches,
                            requires: v.requires,
                        },
                    },
                })
            }
            scripts.push(Script {
                id: s.id,
                agent: s.agent,
                head: versions.last().unwrap().clone(),
            })
        }
        Ok(Portable {
            versions,
            capabilities,
            data: Library {
                profile: Profile {
                    id: Id::new_v4(),
                    name: self.name,
                },
                settings: Settings {
                    theme: self.theme,
                    preamble: self.preamble,
                    use_preamble: self.use_preamble,
                    default_agent: self.default_agent,
                    timeout_secs: self.timeout_secs,
                },
                agents: self
                    .agents
                    .into_iter()
                    .map(|a| Agent {
                        id: a.id,
                        name: a.name,
                        provider: a
                            .model
                            .map_or(Provider::Manual, |model| Provider::Ollama { model }),
                    })
                    .collect(),
                groups: self
                    .groups
                    .into_iter()
                    .map(|g| Group {
                        id: g.id,
                        name: g.name,
                        scripts: g.scripts,
                    })
                    .collect(),
                scripts,
            },
        })
    }
}
impl Archive for JsonFile {
    fn read(&self, path: &Path) -> Result<(Portable, String)> {
        if !path.symlink_metadata().map_err(storage)?.is_file() {
            return Err(invalid());
        }
        let file = File::options()
            .read(true)
            .custom_flags(nix::libc::O_NOFOLLOW | nix::libc::O_NONBLOCK)
            .open(path)
            .map_err(storage)?;
        if !file.metadata().map_err(storage)?.is_file() {
            return Err(invalid());
        }
        let mut bytes = vec![];
        file.take(LIMIT + 1)
            .read_to_end(&mut bytes)
            .map_err(storage)?;
        if bytes.len() as u64 > LIMIT {
            return Err(invalid());
        }
        let doc: Document = serde_json::from_slice(&bytes).map_err(|_| invalid())?;
        Ok((doc.decode()?, format!("{:x}", Sha256::digest(&bytes))))
    }
    fn write(&self, path: &Path, p: &Portable) -> Result<PathBuf> {
        if !path.to_string_lossy().ends_with(".installapps.json") {
            return Err(error(Kind::Invalid, "Use o final .installapps.json"));
        }
        let bytes = serde_json::to_vec_pretty(&Document::encode(p)).map_err(storage)?;
        if bytes.len() as u64 > LIMIT {
            return Err(invalid());
        }
        let mut f =
            tempfile::NamedTempFile::new_in(path.parent().ok_or_else(invalid)?).map_err(storage)?;
        f.write_all(&bytes).map_err(storage)?;
        f.as_file().sync_all().map_err(storage)?;
        f.persist_noclobber(path).map_err(|_| {
            error(
                Kind::Conflict,
                "Escolha outro nome ou pasta. Arquivo existente ou sem permissão.",
            )
        })?;
        Ok(path.into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;
    use serde_json::{Value, json};
    #[test]
    fn example_and_collision() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("a.installapps.json");
        let (p, _) = JsonFile
            .read(Path::new("../docs/example.installapps.json"))
            .unwrap();
        JsonFile.write(&path, &p).unwrap();
        assert!(JsonFile.write(&path, &p).is_err());
        let link = dir.path().join("link");
        std::os::unix::fs::symlink(&path, &link).unwrap();
        assert!(JsonFile.read(&link).is_err());
    }
    #[test]
    fn accepts_only_a_bound_declaration_in_schema_two() {
        let f = tempfile::NamedTempFile::new().unwrap();
        let read = |doc: &Value| {
            fs::write(f.path(), doc.to_string()).unwrap();
            JsonFile.read(f.path()).map(|(p, _)| p)
        };
        let mut doc: Value =
            serde_json::from_str(include_str!("../../docs/example.installapps.json")).unwrap();
        let revision = Id::new_v4();
        let bash = "printf '%s\\n' 'ação'\r\n";
        let sha256 = format!("{:x}", Sha256::digest(bash.as_bytes()));
        doc["scripts"] = json!([{
            "id": Id::new_v4(), "agent": null, "head": revision,
            "versions": [{
                "id": revision, "created_utc": 1, "name": "Exemplo",
                "description": "", "bash": bash, "author": "Manual", "sha256": sha256,
                "destination": "Direct", "distros": [], "arches": [], "requires": []
            }]
        }]);
        assert!(read(&doc).unwrap().capabilities.is_empty());
        let declaration = json!({
            "revision": revision, "sha256": sha256, "capabilities": {
                "FlagsV1": { "check": true, "uninstall": false }
            }
        });
        let version = "/scripts/0/versions/0";
        doc.pointer_mut(version).unwrap()["capabilities"] = declaration.clone();
        assert_eq!(read(&doc).unwrap_err().kind, Kind::Invalid);
        doc.pointer_mut(version).unwrap()["capabilities"] = Value::Null;
        assert_eq!(read(&doc).unwrap_err().kind, Kind::Invalid);
        doc["schema_version"] = json!(2);
        doc.pointer_mut(version).unwrap()["capabilities"] = declaration.clone();
        let portable = read(&doc).unwrap();
        assert_eq!(portable.versions[0].content.bash, bash);
        assert_eq!(
            serde_json::to_value(&portable.capabilities[0]).unwrap(),
            declaration
        );
        for (pointer, field, invalid) in [
            (version.into(), "capabilities", Value::Null),
            (version.into(), "bash", json!("true\n")),
            (version.into(), "locally_confirmed", json!(true)),
            (
                format!("{version}/capabilities"),
                "revision",
                json!(Id::new_v4()),
            ),
            (format!("{version}/capabilities"), "sha256", json!("0")),
            (
                format!("{version}/capabilities"),
                "locally_confirmed",
                json!(true),
            ),
            (
                format!("{version}/capabilities/capabilities/FlagsV1"),
                "locally_confirmed",
                json!(true),
            ),
        ] {
            let mut bad = doc.clone();
            bad.pointer_mut(&pointer).unwrap()[field] = invalid;
            assert_eq!(read(&bad).unwrap_err().kind, Kind::Invalid, "{bad}");
        }
    }
    proptest! {
    #[test]
    fn malformed_bytes_are_read_only(bytes in prop::collection::vec(any::<u8>(),0..512)){
    let f=tempfile::NamedTempFile::new().unwrap();
    fs::write(f.path(),&bytes).unwrap();
    let _=JsonFile.read(f.path());
    prop_assert_eq!(fs::read(f.path()).unwrap(),bytes);
    }
    }
}
