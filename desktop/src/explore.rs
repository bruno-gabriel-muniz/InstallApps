//! Busca exclusivamente nos dados já abertos pela fachada. Uma consulta
//! livre é uma intenção de escrita, nunca um pacote ou um vínculo inferido.
use super::*;

pub(super) fn normalize(text: &str) -> String {
    use glib::Unichar;
    glib::normalize(glib::casefold(text.trim()), glib::NormalizeMode::Default)
        .chars()
        .filter(|c| c.combining_class() == 0)
        .collect()
}

struct Index {
    name: String,
    id: String,
    description: String,
}
impl Index {
    fn rank(&self, query: &str) -> Option<u8> {
        if self.name == query || self.id == query {
            Some(0)
        } else if self.name.starts_with(query) || self.id.starts_with(query) {
            Some(1)
        } else if self.name.contains(query) {
            Some(2)
        } else if query.split_whitespace().all(|word| {
            self.name.contains(word) || self.description.contains(word) || self.id.contains(word)
        }) {
            Some(3)
        } else {
            None
        }
    }
}

fn draft_name(name: &str) -> bool {
    !name.is_empty() && name.chars().count() <= 80 && !name.chars().any(char::is_control)
}

pub(super) fn show(u: &Ui) {
    let page = u.page("Explorar aplicativos", "");
    let search = search_field(&page, "Buscar aplicativos");
    search.set_margin_top(12);
    let filters = row();
    filters.set_margin_top(5);
    page.append(&filters);
    let filter = |title: &str, options: &[&str]| {
        let field = gtk::DropDown::from_strings(options);
        describe(&field, title);
        filters.append(&field);
        field
    };
    let source = filter(
        "Origem",
        &["Todas as fontes", "Biblioteca", "Pesquisa livre"],
    );
    let available = filter(
        "Disponibilidade",
        &["Disponibilidade", "Versão salva", "Novo rascunho"],
    );
    let list = col();
    list.set_margin_top(20);
    page.append(&list);
    let heading = label(&list, "Na sua biblioteca");
    heading.add_css_class("brand");
    let mut entries = vec![];
    for script in &u.data().scripts {
        let d = &script.head.content;
        let (item, side) = u.result(
            &list,
            &d.name,
            &format!("Script local · {}", target(d.target.destination)),
        );
        methods(u, &side, Some(script), &search);
        let index = Index {
            name: normalize(&d.name),
            id: script.id.to_string(),
            description: normalize(&d.description),
        };
        entries.push((index, item));
    }
    let empty = label(&list, "Nenhum script encontrado com esses filtros.");
    let (new, side) = u.result(
        &list,
        "Criar a partir da pesquisa",
        "Escolha entre escrita manual e pedido à IA.",
    );
    methods(u, &side, None, &search);
    let flatpak = if u.data().host.managers.iter().any(|m| m == "flatpak") {
        "Flatpak detectado. O catálogo de pacotes está indisponível nesta versão."
    } else {
        "Flatpak não detectado neste ambiente. O catálogo de pacotes está indisponível nesta versão."
    };
    label(
        &page,
        &format!("{flatpak} A busca na biblioteca funciona sem rede."),
    )
    .add_css_class("muted");
    let (field, origin, availability) = (
        search.downgrade(),
        source.downgrade(),
        available.downgrade(),
    );
    let ui = u.clone();
    navigate(&search, &list);
    let update = Rc::new(move || {
        let (Some(search), Some(source), Some(available)) =
            (field.upgrade(), origin.upgrade(), availability.upgrade())
        else {
            return;
        };
        ui.clear_selection();
        let query = normalize(&search.text());
        let library = source.selected() != 2 && available.selected() != 2;
        let mut matches = vec![];
        for (index, button) in &entries {
            let rank = index.rank(&query).filter(|_| library);
            button.set_visible(rank.is_some());
            if let Some(rank) = rank {
                matches.push((rank, &index.name, button));
            }
        }
        matches.sort_by_key(|(rank, name, _)| (*rank, *name));
        for (_, _, button) in matches.iter().rev() {
            list.reorder_child_after(*button, Some(&heading));
        }
        let valid = draft_name(search.text().trim());
        let free = source.selected() != 1
            && available.selected() != 1
            && valid
            && !query.is_empty()
            && matches.first().is_none_or(|m| m.0 != 0);
        new.set_visible(free);
        side.identify(search.text().trim());
        heading.set_visible(!matches.is_empty());
        empty.set_visible(matches.is_empty() && (library || !free));
        empty.set_text(if !valid && !query.is_empty() {
            "Use um nome de até 80 caracteres sem controles para criar um rascunho."
        } else if !library && query.is_empty() {
            "Digite um nome para começar um rascunho."
        } else {
            "Nenhum script encontrado com esses filtros."
        });
    });
    update();
    let refresh = update.clone();
    source.connect_selected_notify(move |_| refresh());
    let refresh = update.clone();
    available.connect_selected_notify(move |_| refresh());
    search.connect_changed(move |_| update());
    search.grab_focus();
}

pub(super) fn search_field(page: &Panel, name: &str) -> Entry {
    let field = Entry::builder()
        .placeholder_text(name)
        .primary_icon_name("system-search-symbolic")
        .build();
    field.set_widget_name("search");
    field.add_css_class("catalog-search");
    describe(&field, name);
    field.set_tooltip_text(Some(
        "↑ ↓ Navegar pelos resultados · Enter Ver detalhes · Esc Limpar pesquisa",
    ));
    page.append(&field);
    field
}

/// A ordem dos botões é a da lista já filtrada e ordenada. O foco nativo
/// conserva a rolagem e o disparador quando o usuário volta dos detalhes.
pub(super) fn navigate(search: &Entry, list: &Panel) {
    let results = list.downgrade();
    let field = search.downgrade();
    let handler = move |_: &gtk::EventControllerKey, key, _: u32, state: gtk::gdk::ModifierType| {
        use gtk::gdk::Key;
        if !state.is_empty() || !matches!(key, Key::Down | Key::Up | Key::Return | Key::KP_Enter) {
            return glib::Propagation::Proceed;
        }
        let (Some(list), Some(field)) = (results.upgrade(), field.upgrade()) else {
            return glib::Propagation::Proceed;
        };
        let mut node = list.first_child();
        let mut buttons = vec![];
        while let Some(w) = node {
            node = w.next_sibling();
            if w.is_visible()
                && let Ok(button) = w.downcast::<Button>()
            {
                buttons.push(button);
            }
        }
        let selected = buttons.iter().position(|b| b.has_focus());
        match key {
            Key::Down => {
                if let Some(button) = buttons.get(selected.map_or(0, |i| i + 1)) {
                    button.grab_focus();
                }
            }
            Key::Up => {
                if let Some(i) = selected.filter(|i| *i > 0) {
                    buttons[i - 1].grab_focus();
                } else {
                    field.grab_focus();
                }
            }
            _ => {
                if let Some(button) = buttons.get(selected.unwrap_or_default()) {
                    button.emit_clicked()
                }
            }
        }
        glib::Propagation::Stop
    };
    for widget in [search.upcast_ref::<gtk::Widget>(), list.upcast_ref()] {
        let keys = gtk::EventControllerKey::new();
        keys.connect_key_pressed(handler.clone());
        keys.set_propagation_phase(gtk::PropagationPhase::Capture);
        widget.add_controller(keys);
    }
}

fn methods(u: &Ui, side: &workspace::Page, script: Option<&Script>, search: &Entry) {
    let data = u.data();
    side.set_margin_top(24);
    side.actions().set_margin_start(12);
    side.actions().set_margin_end(12);
    let info = col();
    info.set_spacing(17);
    info.set_margin_bottom(16);
    side.append(&info);
    if let Some(s) = script {
        let d = &s.head.content;
        if !d.description.is_empty() {
            label(&info, &d.description);
        }
        let version = data.revisions.get(&s.head.id).map_or_else(
            || s.head.commit.chars().take(10).collect::<String>(),
            |(_, number, _)| {
                format!(
                    "{number} · {}",
                    s.head.commit.chars().take(10).collect::<String>()
                )
            },
        );
        for (key, value) in [
            ("Fonte", format!("Biblioteca · {}", data.profile.name)),
            ("ID do script", s.id.to_string()),
            ("Autoria", d.author.clone()),
            ("Versão Git", version),
        ] {
            attribute(&info, key, &value);
        }
    } else {
        label(&info, "Pesquisa livre · Nenhum pacote foi identificado.");
    }
    let destination = attribute(&info, "Destino", "");
    heading(side, "Como deseja instalar?");
    let method = |title: &str, text: &str| {
        let button = gtk::CheckButton::new();
        describe(&button, title);
        let body = col();
        body.set_spacing(4);
        let name = label(&body, title);
        name.add_css_class("brand");
        label(&body, text).add_css_class("muted");
        button.set_child(Some(&body));
        button.update_relation(&[gtk::accessible::Relation::LabelledBy(&[name.upcast_ref()])]);
        button.add_css_class("method");
        button.set_tooltip_text(Some("↑ ↓ Alternar métodos · Esc Fechar detalhes"));
        side.append(&button);
        button
    };
    let saved = script.map(|s| {
        method(
            "Script da biblioteca",
            &format!("Revisar a versão salva de {}.", s.head.content.name),
        )
    });
    let ask = method(
        "Pedir à IA",
        "Revisar o pedido antes de compartilhar dados.",
    );
    let manual = method(
        "Escrever um script",
        "Abrir o editor Bash com o nome preenchido.",
    );
    manual.set_group(Some(&ask));
    if let Some(saved) = &saved {
        saved.set_group(Some(&ask));
    }
    let message = label(side, "");
    message.set_margin_top(6);
    message.add_css_class("notice");
    let script_name = script.map(|s| s.head.content.name.clone());
    let id = script.map(|s| s.id);
    let search = search.downgrade();
    primary(
        side.actions(),
        "Preparar instalação",
        cb!(u,saved,ask=>{
            if let Some(id)=id && saved.as_ref().is_some_and(|w|w.is_active()){
                review::plan(&u,vec![id]);
            }else if let Some(search)=search.upgrade(){
                let name=script_name.clone().unwrap_or_else(||search.text().trim().to_owned());
                editor::prepare(&u,&name,ask.is_active());
            }
        }),
    );
    if let Some(s) = script {
        let target = match s.head.content.target.destination {
            Destination::Direct => format!("Ambiente atual · {}", data.host.distro),
            Destination::Distrobox => format!(
                "Distrobox · {}",
                data.context
                    .bindings
                    .iter()
                    .find(|b| b.script == s.id)
                    .map(|b| b.name.as_str())
                    .or(data.context.preferred_box.as_deref())
                    .unwrap_or("pendente")
            ),
        };
        let destination = destination.clone();
        let message = message.clone();
        saved.as_ref().unwrap().connect_toggled(move |w| {
            if w.is_active() {
                destination.set_text(&target);
                message.set_text("Confira o código e o destino antes de autorizar a instalação.");
            }
        });
    }
    for (button, notice) in [
        (
            &ask,
            "Você poderá editar o objetivo. Nenhum dado será enviado agora.",
        ),
        (
            &manual,
            "Revise o nome, escolha o destino e escreva o código antes de salvar.",
        ),
    ] {
        let destination = destination.clone();
        let message = message.clone();
        button.connect_toggled(move |w| {
            if w.is_active() {
                destination.set_text("A escolher no novo rascunho");
                message.set_text(notice);
            }
        });
    }
    saved.as_ref().unwrap_or(&manual).set_active(true);
}

#[test]
fn ranks_local_results_without_associating_similar_names() {
    assert!(!draft_name(""));
    assert!(!draft_name("abc\tdef"));
    assert!(!draft_name(&"a".repeat(81)));
    assert!(draft_name(&"á".repeat(80)));
    let index = Index {
        name: normalize("Áudio Livre"),
        id: "a1b2".into(),
        description: normalize("Saída de música"),
    };
    for (query, rank) in [
        (" aÚdio LIVRE ", Some(0)),
        ("A1B2", Some(0)),
        ("a", Some(1)),
        ("Livre", Some(2)),
        ("musica audio", Some(3)),
        ("video", None),
    ] {
        assert_eq!(index.rank(&normalize(query)), rank);
    }
}
