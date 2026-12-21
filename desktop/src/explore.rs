//! Busca local no catálogo e na biblioteca do perfil. A consulta livre
//! inicia escrita sem inferir um pacote ou vínculo com scripts.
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

struct CatalogIndex {
    catalog: AppCatalog,
    names: Vec<Index>,
    aliases: Vec<Vec<String>>,
    keys: std::collections::HashMap<String, usize>,
}

impl CatalogIndex {
    fn new(catalog: AppCatalog) -> Self {
        let mut names = vec![];
        let mut aliases = vec![];
        let mut keys = std::collections::HashMap::new();
        for (i, app) in catalog.entries.iter().enumerate() {
            keys.insert(app.key.clone(), i);
            names.push(Index {
                name: normalize(&app.name),
                id: app
                    .package
                    .as_ref()
                    .map_or_else(|| normalize(&app.key), |r| normalize(&r.app_id)),
                description: normalize(&app.summary),
            });
            aliases.push(app.aliases.iter().map(|a| normalize(a)).collect());
        }
        Self {
            catalog,
            names,
            aliases,
            keys,
        }
    }
    fn matches(&self, query: &str) -> Vec<(u8, usize)> {
        let mut ranked = std::collections::HashMap::new();
        if query.is_empty() {
            return vec![];
        }
        for (i, name) in self.names.iter().enumerate() {
            let alias = self.aliases[i]
                .iter()
                .filter_map(|a| {
                    if a == query {
                        Some(0)
                    } else if a.starts_with(query) {
                        Some(1)
                    } else if a.contains(query) {
                        Some(2)
                    } else {
                        None
                    }
                })
                .min();
            if let Some(rank) = name.rank(query).into_iter().chain(alias).min() {
                ranked.insert(i, rank);
                if rank <= 1 {
                    for key in &self.catalog.entries[i].related {
                        if let Some(index) = self.keys.get(key) {
                            ranked.entry(*index).or_insert(4);
                        }
                    }
                }
            }
        }
        let mut found = ranked
            .into_iter()
            .map(|(i, rank)| (rank, i))
            .collect::<Vec<_>>();
        found.sort_unstable_by_key(|(rank, i)| {
            (*rank, &self.names[*i].name, &self.catalog.entries[*i].key)
        });
        found
    }
}

fn catalog_status(state: &CatalogState) -> &'static str {
    match state {
        CatalogState::Ready => "Catálogo de pacotes local disponível.",
        CatalogState::NoFlatpak => {
            "Catálogo de pacotes indisponível. Flatpak não encontrado neste ambiente."
        }
        CatalogState::NoUserRemote => {
            "Nenhum remoto Flatpak de usuário elegível. Configure um remoto no Flatpak para consultar aplicativos."
        }
        CatalogState::NoMetadata => {
            "O catálogo de pacotes não tem metadados locais. Atualize o catálogo para obter os dados."
        }
        CatalogState::Offline => {
            "Atualização indisponível · modo offline. A pesquisa usa os metadados locais disponíveis."
        }
    }
}

fn metadata_age(catalog: &AppCatalog, now: i64) -> String {
    if !matches!(catalog.state, CatalogState::Ready | CatalogState::Offline) {
        return String::new();
    }
    match catalog
        .updated_utc
        .and_then(|date| now.checked_sub(date))
        .filter(|age| *age >= 0)
    {
        Some(age) => {
            let freshness = if age > 86_400 {
                " · dados desatualizados"
            } else {
                ""
            };
            format!("Metadados há {} h{}.", age / 3_600, freshness)
        }
        None => "Idade dos metadados desconhecida · dados possivelmente desatualizados.".into(),
    }
}

const RESULT_PAGE: usize = 40;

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
        &[
            "Todas as fontes",
            "Biblioteca",
            "Pesquisa livre",
            "Catálogo de aplicativos",
        ],
    );
    let available = filter(
        "Disponibilidade",
        &[
            "Disponibilidade",
            "Versão salva",
            "Novo rascunho",
            "Pacote Flatpak",
        ],
    );
    let list = col();
    list.set_margin_top(20);
    page.append(&list);
    let apps_title = label(&list, "Aplicativos");
    apps_title.add_css_class("brand");
    let alternatives = label(&list, "Alternativas relacionadas");
    alternatives.add_css_class("brand");
    let library_title = label(&list, "Na sua biblioteca");
    library_title.add_css_class("brand");
    let mut entries = vec![];
    for script in &u.data().scripts {
        let d = &script.head.content;
        let (item, side) = u.result(
            &list,
            &d.name,
            &format!("Script local · {}", target(d.target.destination)),
        );
        methods(u, &side, &item, Some(script), None, &search);
        let index = Index {
            name: normalize(&d.name),
            id: script.id.to_string(),
            description: normalize(&d.description),
        };
        entries.push((index, item));
    }
    let (new, side) = u.result(
        &list,
        "Criar a partir da pesquisa",
        "Escolha entre escrita manual e pedido à IA.",
    );
    methods(u, &side, &new, None, None, &search);
    let empty = label(&page, "");
    let more = compact("Mostrar mais aplicativos");
    page.append(&more);
    let status = label(page.actions(), "");
    status.add_css_class("muted");
    let age = label(page.actions(), "");
    age.add_css_class("muted");
    age.set_visible(false);
    let refresh = compact("Atualizar catálogo");
    let retry = compact("Tentar leitura local novamente");
    let cancel = compact("Cancelar consulta do catálogo");
    for control in [&refresh, &retry, &cancel] {
        page.actions().append(control);
    }
    let index = Rc::new(RefCell::new(None::<CatalogIndex>));
    let loading = Rc::new(Cell::new(true));
    let app_buttons = Rc::new(RefCell::new(Vec::<Button>::new()));
    let limit = Rc::new(Cell::new(RESULT_PAGE));
    navigate(&search, &list);
    let update = Rc::new({
        let (field, origin, availability, more) = (
            search.downgrade(),
            source.downgrade(),
            available.downgrade(),
            more.downgrade(),
        );
        let (ui, index, limit) = (u.clone(), index.clone(), limit.clone());
        let loading = loading.clone();
        move || {
            let (Some(search), Some(source), Some(available), Some(more)) = (
                field.upgrade(),
                origin.upgrade(),
                availability.upgrade(),
                more.upgrade(),
            ) else {
                return;
            };
            ui.remove_results(&list, &app_buttons.take());
            let query = normalize(&search.text());
            let library = source.selected() < 2 && available.selected() < 2;
            let mut scripts = vec![];
            let mut unfiltered = false;
            for (index, button) in &entries {
                let rank = index.rank(&query);
                unfiltered |= rank.is_some();
                let rank = rank.filter(|_| library);
                button.set_visible(rank.is_some());
                if let Some(rank) = rank {
                    scripts.push((rank, &index.name, button));
                }
            }
            scripts.sort_by_key(|(rank, name, _)| (*rank, *name));
            for (_, _, button) in scripts.iter().rev() {
                list.reorder_child_after(*button, Some(&library_title));
            }
            let mut app_count = 0;
            let mut direct = false;
            let mut related = false;
            let mut exact = scripts.first().is_some_and(|m| m.0 == 0);
            let catalog_selected = matches!(source.selected(), 0 | 3) && available.selected() != 1;
            let index = index.borrow();
            if let Some(index) = index.as_ref() {
                let mut last_app = apps_title.clone().upcast::<gtk::Widget>();
                let mut last_related = alternatives.clone().upcast::<gtk::Widget>();
                for (rank, i) in index.matches(&query) {
                    let app = &index.catalog.entries[i];
                    unfiltered = true;
                    if !catalog_selected || (available.selected() == 3 && app.package.is_none()) {
                        continue;
                    }
                    app_count += 1;
                    exact |= rank == 0;
                    if app_count > limit.get() {
                        continue;
                    }
                    let source = app.package.as_ref().map_or_else(
                        || app.source.clone(),
                        |r| format!("Flatpak · {} · {} / {}", r.remote.name, r.arch, r.branch),
                    );
                    let (button, side) = ui.result(&list, &app.name, &source);
                    methods(&ui, &side, &button, None, Some(app), &search);
                    let last = if rank == 4 {
                        related = true;
                        &mut last_related
                    } else {
                        direct = true;
                        &mut last_app
                    };
                    list.reorder_child_after(&button, Some(&*last));
                    *last = button.clone().upcast();
                    app_buttons.borrow_mut().push(button);
                }
            }
            let valid = draft_name(search.text().trim());
            let free = matches!(source.selected(), 0 | 2)
                && matches!(available.selected(), 0 | 2)
                && valid
                && !query.is_empty()
                && !exact;
            new.set_visible(free);
            side.identify(search.text().trim());
            library_title.set_visible(!scripts.is_empty());
            apps_title.set_visible(direct);
            alternatives.set_visible(related);
            more.set_visible(app_count > limit.get());
            let no_results = app_count == 0 && scripts.is_empty();
            empty.set_visible(no_results);
            empty.set_text(if !valid && !query.is_empty() {
                "Use um nome de até 80 caracteres sem controles para criar um rascunho."
            } else if query.is_empty() {
                "Digite para pesquisar aplicativos ou scripts."
            } else if catalog_selected && loading.get() && index.is_none() {
                "Aguardando a leitura do catálogo de pacotes."
            } else if catalog_selected {
                match index.as_ref().map(|i| &i.catalog.state) {
                    Some(CatalogState::NoMetadata) => "Sem metadados locais para pesquisar pacotes.",
                    Some(CatalogState::Ready | CatalogState::Offline) if unfiltered =>
                        "Nenhum resultado corresponde aos filtros selecionados.",
                    Some(CatalogState::Ready | CatalogState::Offline) =>
                        "Nenhum aplicativo ou script corresponde à pesquisa.",
                    _ => "Catálogo de pacotes indisponível para pesquisar. A biblioteca permanece acessível.",
                }
            } else if unfiltered {
                "Nenhum resultado corresponde aos filtros selecionados."
            } else if library {
                "Nenhum script da biblioteca corresponde à pesquisa."
            } else if free {
                ""
            } else {
                "Nenhum resultado corresponde à pesquisa."
            });
        }
    });
    update();
    let filter = Rc::new({
        let (u, update, limit) = (u.clone(), update.clone(), limit.clone());
        move || {
            u.clear_selection();
            limit.set(RESULT_PAGE);
            update();
        }
    });
    source.connect_selected_notify({
        let filter = filter.clone();
        move |_| filter()
    });
    available.connect_selected_notify({
        let filter = filter.clone();
        move |_| filter()
    });
    search.connect_changed(move |_| filter());
    more.connect_clicked({
        let update = update.clone();
        move |_| {
            limit.set(limit.get().saturating_add(RESULT_PAGE));
            update();
        }
    });

    let query = Query::default();
    let waiting = Rc::new({
        let refresh = refresh.downgrade();
        let retry = retry.downgrade();
        let cancel = cancel.downgrade();
        move |pending: bool, local_retry: bool| {
            if let (Some(refresh), Some(retry), Some(cancel)) =
                (refresh.upgrade(), retry.upgrade(), cancel.upgrade())
            {
                let focus = refresh.has_focus() || retry.has_focus() || cancel.has_focus();
                refresh.set_sensitive(!pending);
                retry.set_visible(!pending && local_retry);
                cancel.set_visible(pending);
                if focus {
                    if pending {
                        cancel.grab_focus();
                    } else {
                        refresh.grab_focus();
                    }
                }
            }
        }
    });
    let stopped = Rc::new({
        let (status, index, query, waiting) = (
            status.clone(),
            index.clone(),
            query.clone(),
            waiting.clone(),
        );
        let (loading, update) = (loading.clone(), update.clone());
        move |message: &str| {
            query.cancel();
            if loading.replace(false) && index.borrow().is_none() {
                update();
            }
            waiting(false, index.borrow().is_none());
            status.set_text(message);
        }
    });
    page.root.connect_map({
        let (query, stopped) = (query.clone(), stopped.clone());
        move |_| {
            if query.interrupted() {
                stopped("Consulta do catálogo interrompida. Os resultados locais continuam disponíveis.");
            }
        }
    });
    cancel.connect_clicked({
        let refresh = refresh.downgrade();
        move |_| {
            stopped("Consulta do catálogo cancelada. Os resultados locais continuam disponíveis.");
            if let Some(refresh) = refresh.upgrade() {
                refresh.grab_focus();
            }
        }
    });
    let profile = u.data().profile.id;
    let read = Rc::new({
        let u = u.clone();
        move |mode| {
            let token = query.start(&u);
            let worker = token.clone();
            waiting(true, false);
            if !loading.replace(true) && index.borrow().is_none() {
                update();
            }
            status.set_text(match mode {
                CatalogMode::Local => "Lendo catálogo de pacotes local…",
                CatalogMode::Refresh => {
                    "Atualizando catálogo de pacotes… A pesquisa local continua disponível."
                }
            });
            let (query, index, update, status, age, waiting, loading) = (
                query.clone(),
                index.clone(),
                update.clone(),
                status.clone(),
                age.clone(),
                waiting.clone(),
                loading.clone(),
            );
            u.task(
                move |api| Ok(api.apps(profile, mode, &worker).map(CatalogIndex::new)),
                move |_, value| {
                    if !query.finish(&token) {
                        return;
                    }
                    loading.set(false);
                    match value {
                        Ok(value) => {
                            let now = glib::DateTime::now_utc().map_or(0, |t| t.to_unix());
                            status.set_text(catalog_status(&value.catalog.state));
                            let metadata = metadata_age(&value.catalog, now);
                            age.set_text(&metadata);
                            age.set_visible(!metadata.is_empty());
                            let changed = index.borrow().as_ref().is_none_or(|old| {
                                old.catalog.entries != value.catalog.entries
                                    || old.catalog.state != value.catalog.state
                            });
                            index.replace(Some(value));
                            if changed {
                                update();
                            }
                            waiting(false, false);
                        }
                        Err(e) => {
                            status.set_text(&format!(
                                "Falha no catálogo de pacotes. {} Tente novamente.",
                                e.message
                            ));
                            if index.borrow().is_none() {
                                update();
                            }
                            waiting(false, mode == CatalogMode::Local);
                        }
                    }
                },
            );
        }
    });
    refresh.connect_clicked({
        let read = read.clone();
        move |_| read(CatalogMode::Refresh)
    });
    retry.connect_clicked({
        let read = read.clone();
        move |_| read(CatalogMode::Local)
    });
    read(CatalogMode::Local);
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

fn methods(
    u: &Ui,
    side: &workspace::Page,
    item: &Button,
    script: Option<&Script>,
    app: Option<&AppEntry>,
    search: &Entry,
) {
    let data = u.data();
    side.set_margin_top(24);
    side.actions().set_margin_start(12);
    side.actions().set_margin_end(12);
    let info = col();
    info.set_spacing(17);
    info.set_margin_bottom(16);
    side.append(&info);
    if let Some(summary) = script
        .map(|s| s.head.content.description.as_str())
        .or_else(|| app.map(|a| a.summary.as_str()))
        .filter(|s| !s.is_empty())
    {
        label(&info, summary);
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
    let package = app.and_then(|a| a.package.clone());
    let flatpak = package.as_ref().map(|_| {
        heading(side, "Flatpak de usuário");
        label(side, "O preparo confere o remoto e abre o rascunho Bash no ambiente atual. Confira a origem antes de instalar.");
        let button = compact("Preparar rascunho Flatpak");
        button.add_css_class("primary");
        button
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
    let box_method = (!data.host.container).then(|| {
        let choice = method(
            "Usar Distrobox",
            "Separe as dependências em uma caixa, com acesso à pasta pessoal compartilhada.",
        );
        choice.set_visible(false);
        choice.set_group(Some(&ask));
        let lookup = cb!(u,choice=>{
            let choice = choice.clone();
            u.task(
                |api| Ok(api.boxes().is_ok_and(|boxes| boxes.iter().any(|b| b.running))),
                move |_, available| choice.set_visible(available),
            )
        });
        if side.root.is_mapped() {
            lookup();
        }
        side.root.connect_map(move |_| lookup());
        choice
    });
    let message = label(side, "");
    message.set_margin_top(6);
    message.add_css_class("notice");
    if script.is_some() || app.is_some() {
        let (_, technical) = disclosure(side, "Informações técnicas");
        if let Some(s) = script {
            let d = &s.head.content;
            for (key, value) in [
                ("Fonte", format!("Biblioteca · {}", data.profile.name)),
                ("ID do script", s.id.to_string()),
                ("ID da revisão", s.head.id.to_string()),
                ("Autoria", d.author.clone()),
                ("Versão Git", s.head.commit.clone()),
                ("SHA-256", s.head.sha256.clone()),
            ] {
                attribute(&technical, key, &value).set_selectable(true);
            }
        } else if let Some(app) = app {
            attribute(&technical, "Fonte", &app.source);
            attribute(&technical, "Identificador do catálogo", &app.key);
            if let Some(package) = &app.package {
                attribute(&technical, "ID Flatpak", &package.app_id);
                attribute(&technical, "Remoto", &package.remote.name);
                attribute(
                    &technical,
                    "Arquitetura / ramo",
                    &format!("{} / {}", package.arch, package.branch),
                );
            }
            if let Some(maintainer) = &app.maintainer {
                attribute(&technical, "Mantenedor", maintainer);
            }
            if let Some(version) = &app.version {
                attribute(&technical, "Versão", version);
            }
        }
    }
    let result_name = script
        .map(|s| s.head.content.name.clone())
        .or_else(|| app.map(|a| a.name.chars().take(80).collect()));
    let saved_revision = script.map(|s| (s.id, s.head.id));
    let search = search.downgrade();
    let prepare = compact("Preparar instalação");
    let actions = row();
    if let Some(flatpak) = &flatpak {
        actions.append(flatpak);
    } else {
        prepare.add_css_class("primary");
    }
    actions.append(&prepare);
    if let Some(s) = script {
        let (script, revision) = (s.id, s.head.id);
        button(
            &actions,
            "Gerenciar script",
            cb!(u=>editor::manage_revision(&u,script,revision)),
        );
    }
    let cancel = compact("Cancelar preparo Flatpak");
    cancel.set_visible(false);
    actions.append(&cancel);
    if saved_revision.is_some() {
        wrap_actions(side.actions(), &actions);
    } else {
        side.actions().append(&actions);
    }
    let feedback = label(side, "");
    feedback.set_visible(false);
    feedback.add_css_class("notice");
    let query = Query::default();
    let idle = Rc::new({
        let (prepare, cancel, feedback) = (
            flatpak.as_ref().map(|w| w.downgrade()),
            cancel.downgrade(),
            feedback.clone(),
        );
        let query = query.clone();
        move |text: &str| {
            query.cancel();
            feedback.set_text(text);
            feedback.set_visible(!text.is_empty());
            if let Some(cancel) = cancel.upgrade() {
                cancel.set_visible(false);
            }
            if let Some(prepare) = prepare.as_ref().and_then(|w| w.upgrade()) {
                prepare.set_visible(true);
            }
        }
    });
    cancel.connect_clicked({
        let (idle, prepare) = (idle.clone(), flatpak.as_ref().map(|w| w.downgrade()));
        move |_| {
            idle("Preparo Flatpak cancelado.");
            if let Some(prepare) = prepare.as_ref().and_then(|w| w.upgrade()) {
                prepare.grab_focus();
            }
        }
    });
    item.connect_css_classes_notify({
        let idle = idle.clone();
        move |w| {
            if !w.has_css_class("selected") {
                idle("");
            }
        }
    });
    side.root.connect_map({
        let (idle, query) = (idle.clone(), query.clone());
        move |_| {
            if query.interrupted() {
                idle("Preparo interrompido. Tente novamente.");
            }
        }
    });
    let profile = data.profile.id;
    if let Some((package, flatpak)) = package.zip(flatpak.as_ref()) {
        let (u, cancel, idle) = (u.clone(), cancel.downgrade(), idle.clone());
        flatpak.connect_clicked(move |prepare| {
            let token = query.start(&u);
            let worker = token.clone();
            prepare.set_visible(false);
            feedback.set_text("Conferindo remoto e referência Flatpak…");
            feedback.set_visible(true);
            if let Some(cancel) = cancel.upgrade() {
                cancel.set_visible(true);
                cancel.grab_focus();
            }
            let (query, idle, prepare) = (query.clone(), idle.clone(), prepare.downgrade());
            let package = package.clone();
            u.task(
                move |api| Ok(api.prepare_flatpak(profile, &package, &worker)),
                move |u, result| {
                    if !query.finish(&token) {
                        return;
                    }
                    idle("");
                    if let Some(prepare) = prepare.upgrade() {
                        prepare.grab_focus();
                    }
                    match result {
                        Ok(draft) => editor::flatpak(u, draft),
                        Err(e) => idle(&format!(
                            "Falha ao preparar Flatpak. {} Tente novamente.",
                            e.message
                        )),
                    }
                },
            );
        });
    }
    prepare.connect_clicked({
        let (u, ask, saved, box_method) =
            (u.clone(), ask.clone(), saved.clone(), box_method.clone());
        move |_| {
            if let Some((script, expected_revision)) = saved_revision
                && saved.as_ref().is_some_and(|w| w.is_active())
            {
                review::plan_operation(
                    &u,
                    OperationRequest {
                        script,
                        expected_revision,
                        operation: Operation::Install,
                    },
                );
            } else if let Some(search) = search.upgrade() {
                let name = result_name
                    .clone()
                    .unwrap_or_else(|| search.text().trim().to_owned());
                let destination = box_method
                    .as_ref()
                    .filter(|w| w.is_active())
                    .map(|_| Destination::Distrobox);
                editor::prepare(&u, &name, ask.is_active(), destination);
            }
        }
    });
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
    if let Some(box_method) = box_method {
        box_method.connect_toggled(move |w| {
            if w.is_active() {
                destination.set_text("Distrobox · escolha uma caixa no editor");
                message.set_text("Confira o destino e o acesso à pasta pessoal antes de salvar.");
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
