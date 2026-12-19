use super::*;
use Field::{SiteArch, SiteManagers, SiteOs, SiteTools, SiteVersion};

pub(super) fn field(f: Field) -> bool {
    matches!(
        f,
        SiteOs | SiteVersion | SiteArch | SiteManagers | SiteTools
    )
}
fn tools(values: &[ToolStatus]) -> Result<String> {
    use ToolAvailability::*;
    ensure(
        values
            .iter()
            .map(|v| v.name.as_str())
            .eq(SITE_TOOLS.iter().copied()),
        "Lista de ferramentas inconsistente.",
    )?;
    let list = |state| {
        let names = values
            .iter()
            .filter(|v| v.availability == state)
            .map(|v| v.name.as_str())
            .collect::<Vec<_>>();
        if names.is_empty() {
            "-".to_string()
        } else {
            names.join(",")
        }
    };
    Ok(format!(
        "presentes={} | ausentes={} | desconhecidos={}",
        list(Available),
        list(Missing),
        list(Unknown)
    ))
}
fn canonical(value: &str) -> bool {
    let mut states = vec![];
    for (part, state) in value.split(" | ").zip([
        ToolAvailability::Available,
        ToolAvailability::Missing,
        ToolAvailability::Unknown,
    ]) {
        let Some((_, list)) = part.split_once('=') else {
            return false;
        };
        if list != "-" {
            states.extend(list.split(',').map(|name| ToolStatus {
                name: name.into(),
                availability: state,
            }))
        }
    }
    states.sort_by_key(|v| SITE_TOOLS.iter().position(|&t| t == v.name));
    tools(&states).is_ok_and(|v| v == value)
}
pub(super) fn validate(f: &Fact) -> Result<()> {
    let s = &f.value;
    let ok = match f.field {
        SiteOs | SiteVersion | SiteArch => {
            s.len() <= 64
                && validation::simple(s)
                && s != "desconhecida"
                && !(s.len() == 64 && s.bytes().all(|b| b.is_ascii_hexdigit()))
        }
        SiteManagers => {
            s == "-"
                || (validation::unique(s.split(','))
                    && s.split(',').all(|m| {
                        matches!(
                            m,
                            "apt"
                                | "dnf"
                                | "pacman"
                                | "zypper"
                                | "apk"
                                | "rpm-ostree"
                                | "brew"
                                | "snap"
                                | "flatpak"
                        )
                    }))
        }
        SiteTools => canonical(s),
        _ => true,
    };
    ensure(
        ok,
        "Dado do ambiente de instalação inválido ou indisponível.",
    )
}
impl Service {
    pub(super) fn site_facts(
        &self,
        id: Id,
        site: &ExecutionSite,
        fields: &[Field],
    ) -> Result<Vec<Fact>> {
        ensure(
            fields.iter().copied().all(field) && validation::unique(fields.iter()),
            "Escolha categorias distintas do ambiente de instalação.",
        )?;
        let generation = self.open(id)?.generation;
        let verify = || {
            let d = if site.selected_box.is_some() {
                Destination::Distrobox
            } else {
                Destination::Direct
            };
            ensure(
                self.resolve(id, d, site.selected_box.as_ref())? == *site
                    && self.open(id)?.generation == generation,
                "O destino mudou. Verifique novamente.",
            )
        };
        verify()?;
        let host = &site.system;
        let mut facts = vec![];
        for &field in fields {
            let value = match field {
                SiteOs => host.distro.clone(),
                SiteVersion => host.version.clone(),
                SiteArch => host.arch.clone(),
                SiteManagers if host.managers.is_empty() => "-".into(),
                SiteManagers => host.managers.join(","),
                SiteTools => tools(&self.env.tools(site)?)?,
                _ => unreachable!(),
            };
            facts.push(Fact {
                field,
                value,
                detected_utc: Some((self.now)()),
            });
        }
        prompt::facts(&facts, false)?;
        verify()?;
        Ok(facts)
    }
}
