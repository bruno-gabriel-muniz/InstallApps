use super::*;
use std::collections::HashSet;

pub(super) fn name(s: &str) -> Result<()> {
    ensure(
        !s.is_empty()
            && s.trim() == s
            && !s.chars().any(char::is_control)
            && s.chars().count() <= 80,
        "Use nome de 1 a 80 caracteres, sem controles nem espaços nas pontas.",
    )
}
pub(super) fn simple(s: &str) -> bool {
    s.len() <= 128
        && s.starts_with(|c: char| c.is_ascii_alphanumeric() || c == '_')
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"_-+.".contains(&b))
}
pub(super) fn text(s: &str, max: usize) -> Result<()> {
    ensure(
        !s.contains('\0') && s.chars().count() <= max,
        format!("Texto inválido ou maior que {max} caracteres."),
    )
}
pub(super) fn bash(s: &str) -> Result<()> {
    ensure(
        !s.trim().is_empty() && !s.contains('\0') && s.len() <= 256 * 1024,
        "Informe Bash não vazio de até 256 KiB, sem NUL.",
    )
}
pub(super) fn draft(d: &Draft) -> Result<()> {
    name(&d.name)?;
    name(&d.author)?;
    text(&d.description, 2000)?;
    bash(&d.bash)?;
    let t = &d.target;
    for list in [&t.arches, &t.distros, &t.requires] {
        ensure(
            list.len() <= 128 && list.iter().all(|s| simple(s)) && unique(list.iter()),
            "Requisitos devem ser nomes simples, únicos, sem caminhos ou opções.",
        )?;
    }
    ensure(
        t.arches
            .iter()
            .chain(&t.distros)
            .all(|s| s == &s.to_ascii_lowercase()),
        "Use minúsculas na arquitetura e distribuição.",
    )
}
pub(super) fn agent(a: &Agent) -> Result<()> {
    name(&a.name)?;
    if let Provider::Ollama { model } = &a.provider {
        ensure(
            !model.is_empty()
                && model.len() <= 200
                && model
                    .bytes()
                    .all(|c| c.is_ascii_alphanumeric() || b"_./:-".contains(&c)),
            "Confira o nome do modelo Ollama.",
        )?;
    }
    Ok(())
}
pub(super) fn unique<T: std::hash::Hash + Eq>(mut items: impl Iterator<Item = T>) -> bool {
    let mut seen = HashSet::new();
    items.all(|i| seen.insert(i))
}

pub(super) fn library(l: &Library) -> Result<()> {
    name(&l.profile.name)?;
    text(&l.settings.preamble, 8000)?;
    ensure(
        (10..=7200).contains(&l.settings.timeout_secs),
        "Use de 10 a 7200 segundos.",
    )?;
    let agents = |a: Option<Id>| a.is_none_or(|id| l.agents.iter().any(|a| a.id == id));
    ensure(agents(l.settings.default_agent), "Agente padrão ausente.")?;
    let mut ids = HashSet::from([Id::nil()]);
    ensure(ids.insert(l.profile.id), "Identificador inválido.")?;
    let mut names = HashSet::new();
    for a in &l.agents {
        agent(a)?;
        ensure(
            ids.insert(a.id) && names.insert(a.name.to_lowercase()),
            "Nome ou ID de agente repetido.",
        )?;
    }
    names.clear();
    let mut scripts = HashSet::new();
    for s in &l.scripts {
        let r = &s.head;
        draft(&r.content)?;
        ensure(
            scripts.insert(s.id)
                && ids.insert(s.id)
                && ids.insert(r.id)
                && s.id == r.script
                && r.sha256 == hash(r.content.bash.as_bytes())
                && agents(s.agent),
            "Confira a versão, o hash e o agente do script.",
        )?;
        ensure(
            names.insert(r.content.name.to_lowercase()),
            "Nome de script já usado.",
        )?;
    }
    names.clear();
    for g in &l.groups {
        name(&g.name)?;
        ensure(
            ids.insert(g.id) && names.insert(g.name.to_lowercase()),
            "Nome ou ID de grupo repetido.",
        )?;
        ensure(
            unique(g.scripts.iter()) && g.scripts.iter().all(|id| scripts.contains(id)),
            "Grupo contém script ausente ou repetido.",
        )?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn boundaries() {
        for s in ["", " a", "a ", "a\nb", &"á".repeat(81)] {
            assert!(name(s).is_err())
        }
        name(&"á".repeat(80)).unwrap();
        for s in ["-f", "x y", "a/b", ""] {
            assert!(!simple(s))
        }
        assert!(simple("g++"));
        bash(&"x".repeat(262144)).unwrap();
        assert!(bash(&"x".repeat(262145)).is_err());
        assert!(bash("x\0").is_err());
    }
}
