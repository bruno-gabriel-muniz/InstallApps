use super::*;
use lifecycle::{archive_question, operation_label};
use profiles::{agents_list, selected};
pub fn example() -> Draft {
    Draft {
        name: "Exemplo".into(),
        description: "Demonstração local".into(),
        bash: "printf '%s\\n' 'Exemplo concluído'".into(),
        author: "Manual".into(),
        target: Target {
            destination: Destination::Direct,
            distros: vec![],
            arches: vec![],
            requires: vec![],
        },
    }
}
fn join(v: &[String]) -> String {
    if v.is_empty() {
        "Qualquer".into()
    } else {
        v.join(", ")
    }
}
fn split(e: &Entry) -> Vec<String> {
    e.text()
        .split([',', ' '])
        .filter(|s| !s.is_empty())
        .map(String::from)
        .collect()
}
pub fn details(d: &Draft) -> String {
    format!(
        "{} · {} · {}\nDistribuições: {} · Arquiteturas: {} · Comandos: {}\n{}",
        d.name,
        d.author,
        target(d.target.destination),
        join(&d.target.distros),
        join(&d.target.arches),
        join(&d.target.requires),
        d.description
    )
}
pub fn checks(c: &Check) -> String {
    format!(
        "{}\n{}",
        if c.blockers.is_empty() {
            "✓ Sem bloqueios detectados".into()
        } else {
            format!("⚠ Bloqueado · {}", c.blockers.join(" · "))
        },
        c.warnings.join(" · ")
    )
}
fn inspection_message(error: Failure) -> String {
    match error.kind {
        Kind::Unavailable => format!("Ambiente indisponível. {}", error.message),
        Kind::Incompatible => format!("Ambiente incompatível. {}", error.message),
        _ => error.message,
    }
}

pub fn scripts(u: &Ui, focus: Option<Id>) {
    let b = u.page(
        "Scripts",
        "Abra os detalhes para escolher uma operação. Marque scripts para agrupá-los ou revisar em lote.",
    );
    Command::New.bind(primary(
        &b.header,
        "Novo script",
        cb!(u=>edit(&u,None,None)),
    ));
    let search = entry(&b, "Buscar por nome ou descrição", "");
    search.set_widget_name("search");
    let m = u.data();
    let [panel, agent_panel] = paired_fields(&b);
    let filter = choice(
        &panel,
        "Filtro de compatibilidade",
        &["Todos", "Sem bloqueios", "Com bloqueios"],
        0,
    );
    let mut agents = vec!["Todos os agentes", "Sem agente"];
    agents.extend(m.agents.iter().map(|a| a.name.as_str()));
    let by = choice(&agent_panel, "Filtrar por agente", &agents, 0);
    let active = label(&b, "Filtros aplicados");
    active.set_visible(false);
    let reset = button(
        &b,
        "Limpar busca e filtros",
        cb!(search,filter,by=>{
            search.set_text("");
            filter.set_selected(0);
            by.set_selected(0);
            search.grab_focus();
        }),
    );
    reset.set_visible(false);
    let show = cb!(filter,by,active,search,reset=>{
        let filtered=filter.selected()!=0||by.selected()!=0;
        active.set_visible(filtered);
        reset.set_visible(filtered||!search.text().is_empty());
    });
    let refresh = show.clone();
    filter.connect_selected_notify(move |_| refresh());
    let refresh = show.clone();
    by.connect_selected_notify(move |_| refresh());
    search.connect_changed(move |_| show());
    let list = col();
    b.append(&list);
    let selection = Rc::new(RefCell::new(Vec::new()));
    let count = label(b.actions(), "0 selecionados");
    let mut marks = vec![];
    let mut operations = std::collections::HashMap::new();
    let selection_epoch = Rc::new(Cell::new(0u64));
    let visible = Rc::new(Cell::new(m.scripts.len()));
    let empty = label(&b, "Nenhum script corresponde à busca.");
    empty.set_visible(false);
    if m.scripts.is_empty() {
        label(&list, "Use Novo script para começar.");
    }
    let id = m.profile.id;
    for s in m.scripts.clone() {
        let c = u.filterable_card(&list);
        let count_visible = visible.clone();
        let message = empty.clone();
        c.connect_visible_notify(move |w| {
            let n = count_visible.get();
            count_visible.set(if w.get_visible() { n + 1 } else { n - 1 });
            message.set_visible(count_visible.get() == 0);
        });
        let d = &s.head.content;
        let agent = m
            .agents
            .iter()
            .position(|a| Some(a.id) == s.agent)
            .map_or(1, |i| i + 2);
        let w = check(&c, &format!("{} · {}", d.name, agents[agent]), false);
        marks.push(w.clone());
        let script = s.id;
        let selected = selection.clone();
        let l = count.clone();
        let generation = selection_epoch.clone();
        w.connect_toggled(move |w| {
            generation.set(generation.get() + 1);
            selected.borrow_mut().retain(|v| *v != script);
            if w.is_active() {
                selected.borrow_mut().push(script)
            }
            l.set_text(&count_label(selected.borrow().len(), "selecionado"))
        });
        if focus == Some(s.id) {
            w.set_active(true);
            w.grab_focus();
        }
        label(
            &c,
            &format!(
                "{} · {} · {}\n{}",
                target(d.target.destination),
                d.author,
                time(s.head.created_utc),
                d.description
            ),
        );
        let result = label(&c, "Validando script…");
        let detail_result = gtk::Label::new(None);
        detail_result.set_wrap(true);
        detail_result.set_wrap_mode(gtk::pango::WrapMode::WordChar);
        detail_result.set_xalign(0.);
        result
            .bind_property("label", &detail_result, "label")
            .sync_create()
            .build();
        let words = format!("{} {}", d.name, d.description).to_lowercase();
        let compat = Rc::new(Cell::new(0));
        let refresh = cb!(c,compat,search,by,filter=>c.set_visible(words.contains(&search.text().to_lowercase())&&(by.selected()==0||by.selected()==agent as u32)&&(filter.selected()==0||filter.selected()==compat.get())));
        let f = refresh.clone();
        search.connect_changed(move |_| f());
        let f = refresh.clone();
        filter.connect_selected_notify(move |_| f());
        let f = refresh.clone();
        by.connect_selected_notify(move |_| f());
        let draft = d.clone();
        u.task(
            move |a| {
                Ok((
                    a.versions(id, script)?.len(),
                    a.inspect(id, script, &draft, &BoxSelection::Keep),
                ))
            },
            move |_, (n, r)| {
                compat.set(if r.as_ref().is_ok_and(|c| c.blockers.is_empty()) {
                    1
                } else {
                    2
                });
                result.set_text(&format!(
                    "Versão {n} · {}",
                    r.map_or_else(inspection_message, |c| checks(&c))
                ));
                refresh()
            },
        );
        let r = row();

        Command::Rename.bind(button(
            &r,
            "Editar",
            cb!(u,s=>edit(&u,Some(s.clone()),None)),
        ));
        let side = u.details(&r, "Detalhes do script");
        if let Some(opener) = r.last_child() {
            opener.set_widget_name(&format!("script-details-{script}"));
        }
        wrap_actions(&c, &r);
        side.identify(&d.name);
        label(&side, &format!("Agente · {}", agents[agent]));
        side.append(&detail_result);
        label(&side, &details(d));
        label(
            &side,
            &format!(
                "Atualizado em {} · {}",
                time(s.head.created_utc),
                s.head.commit.chars().take(10).collect::<String>()
            ),
        );
        let picker = operation_picker(u, &side, &s);
        let visibility = cb!(selection,picker=>{
            let individual = selection.borrow().len() <= 1;
            picker.scope.set_visible(individual);
            picker.review.set_visible(individual);
            picker.state.invalidate();
            if !individual { picker.install.set_active(true); }
        });
        visibility();
        count.connect_label_notify(move |_| visibility());
        let picker = picker.state;
        operations.insert(script, (s.head.id, picker));
        let r = row();
        primary(&r, "Editar script", cb!(u,s=>edit(&u,Some(s.clone()),None)));
        button(&r, "Versões", cb!(u=>versions(&u,script,None)));
        wrap_actions(side.actions(), &r);
        let r = row();
        button(
            &r,
            "Trocar agente",
            cb!(u,s=>{
            let (dialog,b)=u.dialog("Trocar agente");label(&b,"Somente pedidos futuros mudam. A autoria é preservada.");
            let m=u.data();let w=agents_list(&b,&m,s.agent);
            dialog_actions(&dialog,&b,"Cancelar", |r|{
                primary(r,"Aplicar",cb!(u,dialog=>{dialog.close();u.change(Change::Assign{script,agent:profiles::selected(&m,&w).map(|a|a.id)},|u|u.reset(1))}));
            });
            dialog.present()
            }),
        );
        button(
            &r,
            "Arquivar",
            cb!(u=>u.confirm(&archive_question(&s.head.content.name),"Arquivar script",cb!(u=>u.change(Change::RemoveScript(script),|u|u.reset(1))))),
        );
        wrap_actions(side.actions(), &r);
    }
    let r = row();

    button(
        &r,
        "Adicionar a grupo",
        cb!(u,selection=>groups::add(&u,selection.borrow().clone())),
    );
    let review = primary(
        &r,
        "Revisar operação",
        cb!(u,selection,selection_epoch=>{
            let scripts = selection.borrow().clone();
            let epoch = selection_epoch.get();
            let selection_epoch = selection_epoch.clone();
            let same_selection = move || epoch == selection_epoch.get();
            if let [script] = scripts.as_slice() {
                let (revision, picker) = &operations[script];
                let state = picker.clone();
                let serial = state.serial.get();
                review::plan_operation_if(&u, OperationRequest {
                    script: *script,
                    expected_revision: *revision,
                    operation: state.operation.get(),
                }, move |_| serial == state.serial.get() && same_selection());
            } else if !scripts.is_empty() {
                review::plan_if(&u, scripts, move |_| same_selection());
            } else if let Some(button) = find(u.context_panel.upcast_ref(), "review")
                .and_downcast::<Button>().filter(|w| w.is_mapped() && w.is_sensitive())
            {
                button.emit_clicked();
            } else {
                u.say("Selecione pelo menos um script.");
            }
        }),
    );
    Command::Review.bind(review);
    button(&r, "Limpar", move || {
        for w in &marks {
            w.set_active(false)
        }
    });
    wrap_actions(b.actions(), &r);
}
#[derive(Default)]
struct OperationPicker {
    operation: Cell<Operation>,
    serial: Cell<u64>,
}
impl OperationPicker {
    fn invalidate(&self) {
        self.serial.set(self.serial.get() + 1);
    }
}

#[derive(Clone)]
struct IndividualControls {
    scope: Panel,
    review: Button,
    install: gtk::CheckButton,
    state: Rc<OperationPicker>,
}

pub(super) fn manage_revision(u: &Ui, script: Id, revision: Id) {
    let data = u.data();
    let Some(s) = data
        .scripts
        .iter()
        .find(|s| s.id == script && s.head.id == revision)
    else {
        historical_version(u, script, revision);
        return;
    };
    let page = u.page("Detalhes do script", "");
    page.identify(&s.head.content.name);
    label(&page, &s.head.content.description);
    attribute(&page, "Destino", target(s.head.content.target.destination));
    operation_picker(u, &page, s);
    validation_details(u, &page, data.profile.id, &s.head);
    let (_, technical) = disclosure(&page, "Informações técnicas");
    attribute(&technical, "Revisão", &revision.to_string());
    attribute(&technical, "Git", &s.head.commit);
    attribute(&technical, "SHA-256", &s.head.sha256);
    actions(page.actions(), |bar| {
        button(
            bar,
            "Editar script",
            cb!(u,s=>edit(&u,Some(s.clone()),None)),
        );
        button(bar, "Versões", cb!(u=>versions(&u,script,Some(revision))));
    });
}

fn validation_details(u: &Ui, page: &workspace::Page, profile: Id, revision: &Revision) {
    let status = label(page, "Validando ambiente e requisitos…");
    let script = revision.script;
    let draft = revision.content.clone();
    u.task(
        move |api| Ok(api.inspect(profile, script, &draft, &BoxSelection::Keep)),
        move |_, result| {
            status.set_text(&result.map_or_else(inspection_message, |c| checks(&c)));
        },
    );
}

fn operation_picker(u: &Ui, side: &workspace::Page, script_info: &Script) -> IndividualControls {
    let profile = u.data().profile.id;
    let revision = script_info.head.clone();
    let script = revision.script;
    let expected_revision = revision.id;
    let scope = col();
    side.append(&scope);
    heading(&scope, "Operação individual");
    let state = Rc::new(OperationPicker::default());
    let status = label(&scope, "Consultando capacidades…");
    let install = check(&scope, operation_label(Operation::Install), true);
    let operations = [Operation::Check, Operation::Uninstall];
    let options = operations.map(|operation| {
        let option = check(&scope, operation_label(operation), false);
        option.set_group(Some(&install));
        option.set_sensitive(false);
        let reason = label(&scope, "");
        reason.add_css_class("muted");
        (option, reason)
    });
    for (operation, option) in [Operation::Install, Operation::Check, Operation::Uninstall]
        .into_iter()
        .zip([&install, &options[0].0, &options[1].0])
    {
        let state = state.clone();
        option.connect_toggled(move |w| {
            if w.is_active() {
                state.operation.set(operation);
                state.invalidate();
            }
        });
    }
    let declare = button(
        &scope,
        "Declarar operações",
        cb!(u,script_info=>{
            editor(&u, Some(script_info.clone()), None, None, None)
                .capabilities.expander.set_expanded(true);
        }),
    );
    let confer = compact("Conferir capacidades");
    scope.append(&confer);
    declare.set_visible(false);
    confer.set_visible(false);
    let capabilities = Rc::new(RefCell::new(None::<RevisionCapabilities>));
    let review = primary(
        side.actions(),
        "Revisar operação",
        cb!(u,state,scope=>{
            let serial = state.serial.get();
            let scope = scope.downgrade();
            let state = state.clone();
            review::plan_operation_if(&u, OperationRequest {
                script, expected_revision, operation: state.operation.get(),
            }, move |_| serial == state.serial.get()
                && scope.upgrade().is_some_and(|w| w.is_mapped()));
        }),
    );
    Command::Review.bind(review.clone());

    // A resposta pertence ao quadro, à revisão e à geração consultados.
    let query = Query::default();
    side.root.connect_unmap({
        let query = query.clone();
        let state = state.clone();
        let install = install.clone();
        move |_| {
            query.cancel();
            state.invalidate();
            install.set_active(true);
        }
    });
    let load = {
        let u = u.clone();
        let root = side.root.downgrade();
        let confer = confer.downgrade();
        let capabilities = capabilities.clone();
        Rc::new(move || {
            let Some(confer) = confer.upgrade() else {
                return;
            };
            let token = query.start(&u);
            let query = query.clone();
            let root = root.clone();
            let status = status.clone();
            let options = options.clone();
            let declare = declare.clone();
            let capabilities = capabilities.clone();
            let generation = u.data().snap.generation;
            status.set_text("Consultando capacidades…");
            for (option, reason) in &options {
                option.set_sensitive(false);
                reason.set_visible(false);
            }
            declare.set_visible(false);
            confer.set_visible(false);
            capabilities.replace(None);
            u.task(
                move |a| Ok(a.capabilities(profile, script, expected_revision)),
                move |u, result| {
                    if !query.finish(&token)
                        || !root.upgrade().is_some_and(|w| w.is_mapped())
                        || u.data().snap.generation != generation
                    {
                        return;
                    }
                    match result {
                        Ok(current) => {
                            status.set_text(lifecycle::summary(&current));
                            let mut undeclared = false;
                            for (operation, (option, reason)) in operations.into_iter().zip(options)
                            {
                                let missing = lifecycle::unavailable(&current, operation);
                                option.set_sensitive(lifecycle::supports(&current, operation));
                                reason.set_visible(missing.is_some());
                                reason.set_text(missing.unwrap_or_default());
                                undeclared |= !lifecycle::declares(&current, operation);
                            }
                            declare.set_visible(undeclared);
                            confer.set_visible(lifecycle::pending(&current));
                            capabilities.replace(Some(current));
                        }
                        Err(error) => status.set_text(&format!(
                            "Falha ao consultar capacidades. {}",
                            error.message
                        )),
                    }
                },
            );
        })
    };
    side.root.connect_map({
        let load = load.clone();
        move |_| load()
    });
    if side.root.is_mapped() {
        load();
    }
    let confirm = cb!(u,capabilities,revision,load=> {
        if let Some(current) = capabilities.borrow().as_ref() {
            let load = load.clone();
            lifecycle::confirm(&u, profile, &revision, current, move |u| {
                load();
                u.say("Capacidades confirmadas neste perfil. Escolha uma operação para revisar.");
            });
        }
    });
    confer.connect_clicked(move |_| confirm());
    IndividualControls {
        scope,
        review,
        install,
        state,
    }
}

pub fn historical_version(u: &Ui, script: Id, revision: Id) {
    versions(u, script, Some(revision))
}
fn versions(u: &Ui, script: Id, selected: Option<Id>) {
    let id = u.data().profile.id;
    u.task(
        move |a| a.versions(id, script),
        move |u, revs| {
            let revs = Rc::new(revs);
            if let Some(revision) = selected {
                if let Some(i) = revs.iter().position(|r| r.id == revision) {
                    version(u, &revs, i);
                } else {
                    u.say("Revisão indisponível. A saída da execução continua no histórico.");
                }
                return;
            }
            let b = u.page(
                "Versões",
                "Da mais recente à mais antiga. Restaurar cria outra versão.",
            );
            if let Some(head) = revs.first() {
                b.identify(&head.content.name);
            }
            if revs.is_empty() {
                label(&b, "Nenhuma versão disponível.");
            }
            for (i, r) in revs.iter().enumerate() {
                let c = card(&b);
                heading(
                    &c,
                    &format!(
                        "Versão {} · {}{}",
                        revs.len() - i,
                        r.content.name,
                        if i == 0 { " · Atual" } else { "" }
                    ),
                );
                label(&c, &metadata(r));
                button(
                    &c,
                    &format!("Abrir versão {}", revs.len() - i),
                    cb!(u,revs=>version(&u,&revs,i)),
                );
            }
        },
    )
}
fn metadata(r: &Revision) -> String {
    format!(
        "{} · {} · {}",
        time(r.created_utc),
        r.content.author,
        r.commit.chars().take(10).collect::<String>()
    )
}
fn version(u: &Ui, revs: &[Revision], i: usize) {
    let r = &revs[i];
    let b = u.page(
        &format!("Versão {} · {}", revs.len() - i, r.content.name),
        &metadata(r),
    );
    label(&b, &details(&r.content));
    label(&b, &format!("Git · {}\nSHA-256 · {}", r.commit, r.sha256)).set_selectable(true);
    let hash = &r.sha256;
    button(&b, "Copiar hash", cb!(hash=>copy(&hash)));
    let side = u.split(&b, "Código da versão");
    area(&side, "Código", &r.content.bash, false);
    button(
        side.actions(),
        "Copiar código",
        cb!(r=>copy(&r.content.bash)),
    );
    if i != 0 {
        area(
            &side,
            "Diferenças para a atual",
            &diff(&r.content.bash, &revs[0].content.bash),
            false,
        );
    }
    if let Some(s) = u.data().scripts.iter().find(|s| s.id == r.script) {
        let restore = cb!(u,s,r=>edit(&u,Some(s.clone()),Some(r.content.clone())));
        if i == 0 {
            primary(b.actions(), "Editar como nova versão", restore);
        } else {
            primary(
                b.actions(),
                "Restaurar como nova versão",
                cb!(u,r=>u.confirm(&format!("Abrir {} no editor para restaurar? A atual permanece no histórico.",r.content.name),"Restaurar",restore.clone())),
            );
        }
    } else {
        label(&b, "Script arquivado · somente leitura");
    }
}
#[derive(Clone)]
struct Form {
    name: Entry,
    description: Entry,
    code: gtk::TextView,
    dest: gtk::DropDown,
    compatibility: gtk::Expander,
    distros: Entry,
    arches: Entry,
    requires: Entry,
    author: Rc<RefCell<(String, String)>>,
    agent: gtk::DropDown,
    base: Option<Revision>,
    dirty: Rc<Cell<bool>>,
    script: Id,
    selection: Rc<RefCell<BoxSelection>>,
    capabilities: CapabilityForm,
}
fn draft_author(source: &(String, String), bash: &str) -> String {
    let (author, original) = source;
    if bash == original || author == "Manual" {
        author.clone()
    } else {
        format!("{} + edição", author.chars().take(70).collect::<String>())
    }
}
#[test]
fn attribution_tracks_the_original_proposal() {
    let source = ("Meu chat".into(), "printf exemplo".into());
    assert_eq!(draft_author(&source, "printf exemplo"), "Meu chat");
    assert_eq!(draft_author(&source, "printf outro"), "Meu chat + edição");
    assert_eq!(
        draft_author(&("Manual".into(), String::new()), "true"),
        "Manual"
    );
    let long = ("á".repeat(80), "false".into());
    assert_eq!(
        draft_author(&long, "true"),
        format!("{} + edição", "á".repeat(70))
    );
}
impl Form {
    fn selection(&self, dest: Destination) -> BoxSelection {
        if dest == Destination::Direct {
            BoxSelection::Preferred
        } else {
            self.selection.borrow().clone()
        }
    }
    fn destination(&self) -> Option<Destination> {
        match self.dest.selected() {
            1 => Some(Destination::Direct),
            2 => Some(Destination::Distrobox),
            _ => None,
        }
    }
    fn read(&self, u: &Ui) -> Option<Draft> {
        let Some(destination) = self.destination() else {
            u.say("Escolha explicitamente o destino de execução.");
            return None;
        };
        Some(self.draft(destination))
    }
    fn draft(&self, destination: Destination) -> Draft {
        let bash = text(&self.code);
        let author = draft_author(&self.author.borrow(), &bash);
        Draft {
            name: self.name.text().into(),
            description: self.description.text().into(),
            bash,
            author,
            target: Target {
                destination,
                distros: split(&self.distros),
                arches: split(&self.arches),
                requires: split(&self.requires),
            },
        }
    }
}
fn fill_target(u: &Ui, f: &Form, probe: &machine::Probe, origin: &gtk::Label) {
    let Some(dest) = f.destination() else {
        u.say("Escolha primeiro o destino de execução.");
        return;
    };
    let (distros, arches, info) = (f.distros.clone(), f.arches.clone(), origin.clone());
    probe.verify(u, dest, (f.script, f.selection(dest)), move |u, site| {
        let distro = site.system.distro;
        let version = site.system.version;
        let arch = site.system.arch;
        let src = site.selected_box.map_or_else(
            || "Ambiente atual".to_string(),
            |b| format!("Caixa {}", b.name),
        );
        let changed =
            |field: &Entry, value: &str| !field.text().is_empty() && field.text() != value;
        let confirm = changed(&distros, &distro) || changed(&arches, &arch);
        let question = format!("Substituir os requisitos atuais por {distro} e {arch} de {src}?");
        info.set_text("Requisitos mantidos até confirmar a substituição.");
        let apply = move || {
            distros.set_text(&distro);
            arches.set_text(&arch);
            info.set_text(&format!("{src} · {distro} {version} · {arch} · verificado"));
        };
        if confirm {
            u.confirm(&question, "Substituir", apply)
        } else {
            apply()
        }
    });
}
/// Desenha apenas os números das linhas lógicas visíveis. A posição do
/// primeiro caractere incorpora as quebras visuais e a rolagem do TextView.
fn line_numbers(view: &gtk::TextView) {
    let gutter = gtk::DrawingArea::new();
    gutter.add_css_class("muted");
    gutter.add_css_class("line-numbers");
    view.set_gutter(gtk::TextWindowType::Left, Some(&gutter));
    view.set_pixels_above_lines(4);
    view.set_pixels_below_lines(4);
    view.set_top_margin(10);
    view.set_bottom_margin(10);
    let weak = view.downgrade();
    gutter.set_draw_func(move |area, cr, width, height| {
        let Some(view) = weak.upgrade() else { return };
        let top = view.visible_rect().y();
        let first = view.line_at_y(top).0.line();
        let buffer = view.buffer();
        let layout = area.create_pango_layout(None);
        let style = area.style_context();
        for i in first..buffer.line_count() {
            let Some(line) = buffer.iter_at_line(i) else {
                break;
            };
            let rect = view.iter_location(&line);
            let y = rect.y() - top;
            if y >= height {
                break;
            }
            layout.set_text(&(i + 1).to_string());
            let (w, h) = layout.pixel_size();
            gtk::render_layout(
                &style,
                cr,
                (width - w - 16).into(),
                (y + (rect.height() - h) / 2).into(),
                &layout,
            );
        }
    });
    let resize = {
        let gutter = gutter.clone();
        move |buffer: &gtk::TextBuffer| {
            let digits = buffer.line_count().to_string().len().max(2);
            let (width, _) = gutter
                .create_pango_layout(Some(&"0".repeat(digits)))
                .pixel_size();
            gutter.set_content_width(width + 24);
            gutter.queue_draw();
        }
    };
    resize(&view.buffer());
    view.buffer().connect_changed(resize);
    if let Some(scroll) = view.vadjustment() {
        let area = gutter.clone();
        scroll.connect_value_changed(move |_| area.queue_draw());
        scroll.connect_changed(move |_| gutter.queue_draw());
    }
}

pub fn edit(u: &Ui, s: Option<Script>, override_draft: Option<Draft>) {
    editor(u, s, override_draft, None, None);
}
pub(super) fn prepare(u: &Ui, name: &str, ask: bool) {
    let form = editor(u, None, None, Some(name), None);
    if ask {
        assistant(u, form, &format!("Instalar {name}"));
    }
}
fn editor(
    u: &Ui,
    s: Option<Script>,
    override_draft: Option<Draft>,
    seed: Option<&str>,
    prepared: Option<ScriptCapabilities>,
) -> Form {
    let m = u.data();
    let b = u.page(
        if s.is_none() {
            "Criar script"
        } else {
            "Editar script"
        },
        "Confira destino, requisitos e código. Salvar uma versão não instala nada.",
    );
    b.set_spacing(8);
    let name = entry(&b, "Nome", seed.unwrap_or_default());
    name.set_halign(gtk::Align::Fill);
    name.grab_focus();
    let description = entry(&b, "Descrição", "");
    let prefer_box = m.context.strategy == Strategy::PreferDistrobox
        && m.context.preferred_box.is_some()
        && !m.host.container;
    let dest = choice(
        &b,
        "Destino de execução",
        &["Escolha o destino", "Ambiente atual", "Distrobox"],
        if prefer_box { 2 } else { 0 },
    );
    label(
        &b,
        "Prefira uma caixa ativa para dependências de usuário. Para Flatpak local escolha Ambiente atual. Sem caixa verificada o destino Distrobox fica pendente.",
    );
    let verification = col();
    b.append(&verification);
    b.reorder_child_after(&verification, Some(&dest));
    let ask = compact("Pedir à IA");
    Command::Ask.bind(ask.clone());
    let links = row();

    button(
        &b,
        "Escolher caixa em Minha máquina",
        cb!(u,dest=>machine::from_editor(&u,&dest)),
    );

    let origin = label(&b, "");
    origin.set_widget_name("target-origin");
    let probe = machine::Probe::new(&origin);
    let selection = Rc::new(RefCell::new(BoxSelection::Keep));
    let script = s.as_ref().map_or_else(Id::new_v4, |s| s.id);
    let options = col();
    options.set_spacing(6);
    b.append(&options);
    let preferred = label(&options, "");
    let update = cb!(u,dest,options,preferred,selection=>{
        options.set_visible(dest.selected()==2);
        let data=u.data();
        let bound=data.context.bindings.iter().find(|b|b.script==script);
        let summary=match &*selection.borrow(){
            BoxSelection::Explicit(b)=>format!("Exclusiva · {} · {}",b.name,if b.running{"ativa, verifique"}else{"parada, inicialize manualmente"}),
            BoxSelection::Keep if bound.is_some()=>format!("Exclusiva · {} · vínculo salvo",bound.unwrap().name),
            _=>format!("Preferida do perfil · {}",data.context.preferred_box.as_deref().unwrap_or("pendente de escolha"))
        };
        preferred.set_text(&summary)
    });
    let redraw = update.clone();
    dest.connect_selected_notify(move |_| redraw());
    let redraw = update.clone();
    b.connect_map(move |_| redraw());
    let side = u.split(&links, "Editor Bash");
    b.append(&links);
    b.reorder_child_after(&links, None::<&gtk::Widget>);
    links.set_visible(!side.root.is_mapped());
    let opener = links.downgrade();
    side.root.connect_map(move |_| {
        if let Some(links) = opener.upgrade() {
            links.set_visible(false)
        }
    });
    let opener = links.downgrade();
    side.root.connect_unmap(move |_| {
        if let Some(links) = opener.upgrade() {
            links.set_visible(true)
        }
    });
    let status = label(&side.header, "Rascunho alterado");
    status.add_css_class("warning");
    status.set_visible(false);
    side.set_spacing(8);
    let code = area(&side, "Escrever código Bash", "", true);
    line_numbers(&code);
    let r = row();
    button(&r, "Desfazer", cb!(code=>code.buffer().undo()));
    button(&r, "Refazer", cb!(code=>code.buffer().redo()));
    let tools = wrap_actions(&side, &r);
    side.reorder_child_after(&tools, None::<&gtk::Widget>);
    let preparation = u.frames.borrow().last().unwrap().preparation.clone();
    let base = s.as_ref().map(|s| s.head.clone());
    let restoring = base.is_some() && override_draft.is_some();
    let capabilities = CapabilityForm::new(&b, preparation, prepared, restoring);
    let (compatibility, requirements) = disclosure(&b, "Compatibilidade e requisitos");
    label(
        &requirements,
        "Separe valores por vírgula. Vazio aceita qualquer sistema ou dispensa comandos extras.",
    )
    .add_css_class("muted");
    let distros = entry(&requirements, "Distribuições", "");
    let arches = entry(&requirements, "Arquiteturas", "");
    let requires = entry(&requirements, "Comandos necessários", "");
    let (_, ai) = disclosure(&b, "Configurações de IA");
    let agent = agents_list(
        &ai,
        &m,
        s.as_ref().map_or(m.settings.default_agent, |s| s.agent),
    );
    button(&ai, "Gerenciar agentes", cb!(u=>profiles::agents(&u)));
    let (_, technical) = disclosure(&b, "Informações técnicas");
    for field in [&distros, &arches, &requires] {
        field.set_halign(gtk::Align::Fill);
    }
    dest.set_halign(gtk::Align::Fill);
    agent.set_halign(gtk::Align::Fill);
    let mut a = ("Manual".into(), String::new());
    if let Some(d) = override_draft
        .as_ref()
        .or_else(|| base.as_ref().map(|r| &r.content))
    {
        name.set_text(&d.name);
        description.set_text(&d.description);
        code.buffer().set_text(&d.bash);
        dest.set_selected(if d.target.destination == Destination::Direct {
            1
        } else {
            2
        });
        distros.set_text(&d.target.distros.join(", "));
        arches.set_text(&d.target.arches.join(", "));
        requires.set_text(&d.target.requires.join(", "));
        a = (d.author.clone(), d.bash.clone());
    }
    let reset = probe.clone();
    dest.connect_selected_notify(move |_| reset.reset("Destino alterado · confira os requisitos."));
    probe.reset(match dest.selected() {
        2 => "Caixa pendente de verificação.",
        1 => "Ambiente atual pendente de verificação.",
        _ => "Selecione o destino para verificar.",
    });
    let save = compact("Salvar versão");
    save.add_css_class("primary");
    let dirty = u.watch(&save);
    // Quebra visual altera apenas a exibição, sem criar uma versão pendente.
    label(&side, "Bash · UTF-8").add_css_class("muted");
    actions(&side, |r| {
        button(
            r,
            "Indentar",
            cb!(code=>code.buffer().insert_at_cursor("    ")),
        );
        check(r, "Quebra visual", true).connect_toggled({
            let code = code.clone();
            move |w| {
                code.set_wrap_mode(if w.is_active() {
                    gtk::WrapMode::WordChar
                } else {
                    gtk::WrapMode::None
                })
            }
        });
    });
    dirty.set(override_draft.is_some());
    // Os filhos recolhidos podem ficar fora da árvore observada por watch.
    for field in [&distros, &arches, &requires] {
        let dirty = dirty.clone();
        field.connect_changed(move |_| dirty.set(true));
    }
    let agent_dirty = dirty.clone();
    agent.connect_selected_notify(move |_| agent_dirty.set(true));
    let changed = dirty.clone();
    status.set_wrap(false);
    status.set_ellipsize(gtk::pango::EllipsizeMode::End);
    side.root.add_tick_callback(move |_, _| {
        if changed.get() {
            status.set_visible(true);
            glib::ControlFlow::Break
        } else {
            glib::ControlFlow::Continue
        }
    });
    let choose = Rc::new({
        let selection = selection.clone();
        let dirty = dirty.clone();
        let probe = probe.clone();
        move |value: BoxSelection| {
            *selection.borrow_mut() = value;
            dirty.set(true);
            probe.reset("Seleção alterada · verifique antes de executar.");
            update();
        }
    });
    actions(&options, |r| {
        button(
            r,
            "Usar preferida",
            cb!(choose=>choose(BoxSelection::Preferred)),
        );
        button(
            r,
            "Escolher caixa exclusiva",
            cb!(u,choose=>{
                let choose=choose.clone();
                u.task(|api|api.boxes(),move|u,items|{
                    let panel=u.page("Escolher caixa","A escolha só será gravada ao salvar o script.");
                    if items.is_empty(){label(&panel,"Nenhuma caixa encontrada.");}
                    for item in items{
                        button(&panel,&format!("{} · {}",item.name,if item.running{"Ativa"}else{"Parada"}),cb!(u,choose=>{u.pop();choose(BoxSelection::Explicit(item.clone()))}));
                    }
                });
            }),
        );
        button(
            r,
            "Criar caixa…",
            cb!(u,choose=>{
                let choose=choose.clone();
                creation::open(&u,"Usar no rascunho",move|_,b|choose(BoxSelection::Explicit(b)));
            }),
        );
    });
    let form = Form {
        capabilities,
        selection,
        script,
        name,
        description,
        code,
        dest,
        compatibility: compatibility.clone(),
        distros,
        arches,
        requires,
        author: Rc::new(RefCell::new(a)),
        agent,
        base,
        dirty,
    };
    let id = m.profile.id;
    form.capabilities.bind(u, &form);
    ask.connect_clicked({
        let f = cb!(u,form=>assistant(&u,form.clone(),""));
        move |_| f()
    });
    for field in [&form.distros, &form.arches] {
        let origin = origin.clone();
        field.connect_changed(move |_| origin.set_text("Compatibilidade preenchida manualmente."));
    }
    let validation = label(&verification, "");
    let checks_row = row();
    button(
        &checks_row,
        "Usar ambiente escolhido",
        cb!(u,form,probe,origin,compatibility=>{
            compatibility.set_expanded(true);
            fill_target(&u,&form,&probe,&origin);
        }),
    );
    Command::Refresh.bind(button(
        &checks_row,
        "Validar script",
        cb!(u,form,compatibility,validation=>{
            if let Some(d)=form.read(&u){
                validation.set_text("Validando script…");
                let (compatibility, validation) = (compatibility.clone(), validation.clone());
                let submitted=d.clone();
                let f=form.clone();
                let selection=form.selection(d.target.destination);let requested=selection.clone();
                u.task(move|a|Ok(a.inspect(id,script,&d,&selection)),move|_,result|{
                    let dest = submitted.target.destination;
                    if f.destination() == Some(dest) && f.draft(dest) == submitted && f.selection(dest) == requested {
                        match result {
                            Ok(c) => {
                                if c.blockers.iter().any(|message| [
                                    "Distribuição incompatível:", "Arquitetura incompatível:", "Comando ausente:",
                                ].iter().any(|prefix| message.starts_with(prefix))) {
                                    compatibility.set_expanded(true);
                                }
                                let outcome = checks(&c);
                                validation.set_text(&outcome);
                            }
                            Err(e) => {
                                if requirement_error(&e) { compatibility.set_expanded(true); }
                                validation.set_text(&inspection_message(e));
                            }
                        }
                    } else {
                        validation.set_text("");
                    }
                })
            }
        }),
    ));
    wrap_actions(&verification, &checks_row);
    let source = form.author.clone();
    let base = form.base.as_ref().map_or("nova", |r| &r.commit).to_owned();
    let caption = move |name: &str| format!("Autoria: {name} · Base: {base}");
    let authorship = label(&technical, &caption(&source.borrow().0));
    form.code.buffer().connect_changed(move |buf| {
        let bash = buf.text(&buf.start_iter(), &buf.end_iter(), true);
        authorship.set_text(&caption(&draft_author(&source.borrow(), &bash)));
    });
    let notice = label(&b, "");
    notice.add_css_class("notice");
    let destination_notice = move |dest: &gtk::DropDown| {
        notice.set_text(match dest.selected() {
            1 => "O script será executado no ambiente atual.\nConfira o destino antes de revisar a instalação.",
            2 => "O script será executado no Distrobox.\nConfira a caixa antes de revisar a instalação.",
            _ => "Escolha o destino antes de revisar a instalação.",
        });
    };
    destination_notice(&form.dest);
    form.dest.connect_selected_notify(destination_notice);
    let controls = row();
    controls.append(&save);
    b.actions().add_css_class("editor-actions");
    side.actions().add_css_class("review-actions");

    if let Some(script_info) = s {
        let archived = button(
            &controls,
            "Arquivar…",
            cb!(u,form=>{
                let archive=cb!(u,script_info=>u.confirm(
                    &archive_question(&script_info.head.content.name),
                    "Arquivar script",
                    cb!(u=>u.change(Change::RemoveScript(script),|u|u.reset(1)))
                ));
                if form.dirty.get() || form.capabilities.prepared.get() {u.confirm_discard(archive)} else {archive()}
            }),
        );
        archived.set_hexpand(true);
        archived.set_halign(gtk::Align::End);
    }
    let bar = wrap_actions(b.actions(), &controls);
    bar.set_max_children_per_line(2);
    bar.set_homogeneous(true);
    let code_actions = row();
    Command::bind_editor_review(button(
        &code_actions,
        "Revisar instalação",
        cb!(u,form=>{
            if form.capabilities.prepared.get() && !form.dirty.get() && form.base.is_some() {
                form.capabilities.expander.set_expanded(true);
                u.say("Resolva a declaração preparada antes de revisar a instalação.");
            } else if let Some(base) = form.base.as_ref().filter(|_| !form.dirty.get()) {
                let form = form.clone();
                review::plan_operation_if(&u, OperationRequest {
                    script, expected_revision: base.id, operation: Operation::Install,
                }, move |_| !form.dirty.get() && !form.capabilities.prepared.get());
            }else{
                u.confirm("O plano usa uma versão salva. Salvar este rascunho e abrir a revisão?","Salvar e revisar",
                    cb!(u,form=>save_draft(&u,&form,script,true)));
            }
        }),
    ));
    let code_bar = wrap_actions(side.actions(), &code_actions);
    // The same command follows the editor when the compact layout shows one panel.
    let move_ask = {
        let (main, code) = (b.header.downgrade(), code_bar.downgrade());
        move |show_code| {
            let (Some(main), Some(code)) = (main.upgrade(), code.upgrade()) else {
                return;
            };
            if show_code {
                if ask.parent().as_ref() == Some(main.upcast_ref()) {
                    main.remove(&ask);
                }
                if ask.parent().is_none() {
                    code.insert(&ask, -1);
                    if let Some(child) = ask.parent() {
                        child.set_focusable(false);
                    }
                }
            } else {
                if let Some(child) = ask.parent().and_downcast::<gtk::FlowBoxChild>() {
                    code.remove(&child);
                    child.set_child(None::<&gtk::Widget>);
                }
                if ask.parent().is_none() {
                    main.append(&ask);
                }
            }
        }
    };
    move_ask(side.root.is_mapped());
    side.root.connect_map({
        let move_ask = move_ask.clone();
        move |_| move_ask(true)
    });
    side.root.connect_unmap(move |_| move_ask(false));
    save.connect_clicked({
        let form = form.clone();
        let u = u.clone();
        move |_| save_draft(&u, &form, script, false)
    });
    form
}

fn requirement_error(error: &Failure) -> bool {
    error.kind == Kind::Invalid
        && ["Requisitos devem ser", "Use minúsculas na arquitetura"]
            .iter()
            .any(|prefix| error.message.starts_with(prefix))
}

fn save_draft(u: &Ui, form: &Form, script: Id, review_after: bool) {
    let Some(draft) = form.read(u) else { return };
    let agent = selected(&u.data(), &form.agent).map(|a| a.id);
    let data = u.data();
    let (profile, generation) = (data.profile.id, data.snap.generation);
    let restoring = form.capabilities.restoring;
    let prepared = form
        .capabilities
        .prepared
        .get()
        .then(|| form.capabilities.read());
    let change = Change::Save {
        script,
        selection: form.selection(draft.target.destination),
        expected_head: form.base.as_ref().map(|r| r.id),
        draft,
        agent,
    };
    if u.running.borrow().is_some() {
        u.say("Aguarde a execução ou interrompa antes de salvar a versão.");
        return;
    }
    let compatibility = form.compatibility.clone();
    u.task_delivery(
        move |api| Ok(api.apply(profile, generation, change)
            .map(|snapshot| (snapshot, api.context(profile)))),
        move |u, result, current| {
            let (snapshot, context) = match result {
                Ok(saved) => saved,
                Err(mut error) => {
                    if current {
                        if requirement_error(&error) {
                            compatibility.set_expanded(true);
                        }
                        error.message = format!("Falha ao salvar a versão. {}", error.message);
                        u.error(error);
                    }
                    return;
                }
            };
            let data = u.data();
            if data.profile.id != profile || data.snap.generation > snapshot.generation { return; }
            let saved = snapshot.data.scripts.iter().find(|s| s.id == script).cloned();
            let mut model = (*data).clone();
            model.snap = snapshot;
            if let Ok(context) = &context {
                model.context = context.clone();
            }
            u.install(model);
            if !current { return; }
            if let Err(error) = context {
                u.reset_to(1, Some(script));
                u.say(&format!("Versão salva. Falha ao recarregar o contexto do perfil. {}", error.message));
                return;
            }
            u.reset_to(1, Some(script));
            if let Some(saved) = saved {
                if let Some(prepared) = prepared {
                    editor(u, Some(saved), None, None, Some(prepared));
                    u.say("Versão salva. Confira e declare as capacidades preparadas para esta revisão.");
                } else if review_after {
                    review::plan_operation(u, OperationRequest {
                        script, expected_revision: saved.head.id, operation: Operation::Install,
                    });
                } else if restoring {
                    u.say("Versão salva. A restauração usa o protocolo tradicional. Abra os detalhes ou o editor para conferir as capacidades da nova revisão.");
                } else {
                    u.say("Versão salva. Adicione a um grupo ou revise uma operação.");
                }
            }
        },
    );
}

#[derive(Clone)]
struct CapabilityForm {
    expander: gtk::Expander,
    legacy: gtk::CheckButton,
    flags: gtk::CheckButton,
    verify: gtk::CheckButton,
    uninstall: gtk::CheckButton,
    options: Panel,
    status: gtk::Label,
    controls: Panel,
    confirm: Button,
    saved: Rc<RefCell<Option<RevisionCapabilities>>>,
    prepared: Rc<Cell<bool>>,
    syncing: Rc<Cell<bool>>,
    restoring: bool,
}

impl CapabilityForm {
    fn new(
        b: &Panel,
        prepared: Rc<Cell<bool>>,
        choice: Option<ScriptCapabilities>,
        restoring: bool,
    ) -> Self {
        let (expander, content) = disclosure(b, "Operações disponíveis");
        let legacy = check(&content, "Script tradicional", true);
        let flags = check(&content, "Script com operações padronizadas", false);
        flags.set_group(Some(&legacy));
        let options = col();
        label(
            &options,
            "Instalação com --install · solicita a instalação e faz parte do protocolo.",
        );
        let verify = check(&options, "Verificação com --check", false);
        label(
            &options,
            "Executa o Bash para verificar a instalação atual.",
        );
        let uninstall = check(&options, "Desinstalação com --uninstall", false);
        label(
            &options,
            "Solicita a remoção no destino escolhido e pode alterar arquivos.",
        );
        options.set_visible(false);
        content.append(&options);
        let status = label(
            &content,
            if restoring {
                "A restauração cria uma revisão tradicional. Declare as operações depois de salvar a nova revisão."
            } else {
                "Salve o rascunho antes de declarar operações para a revisão."
            },
        );
        let controls = col();
        let confirm = compact("Conferir capacidades");
        confirm.set_sensitive(false);
        content.append(&controls);
        let form = Self {
            expander,
            legacy,
            flags,
            verify,
            uninstall,
            options,
            status,
            controls,
            confirm,
            saved: Rc::default(),
            prepared,
            syncing: Rc::default(),
            restoring,
        };
        if let Some(choice) = choice {
            form.set(choice);
            form.prepared.set(choice != ScriptCapabilities::Legacy);
            form.expander.set_expanded(true);
        }
        form
    }

    fn read(&self) -> ScriptCapabilities {
        if self.flags.is_active() {
            ScriptCapabilities::FlagsV1 {
                check: self.verify.is_active(),
                uninstall: self.uninstall.is_active(),
            }
        } else {
            ScriptCapabilities::Legacy
        }
    }

    fn set(&self, capabilities: ScriptCapabilities) {
        self.syncing.set(true);
        if let ScriptCapabilities::FlagsV1 { check, uninstall } = capabilities {
            self.flags.set_active(true);
            self.verify.set_active(check);
            self.uninstall.set_active(uninstall);
        } else {
            self.legacy.set_active(true);
            self.verify.set_active(false);
            self.uninstall.set_active(false);
        }
        self.options.set_visible(self.flags.is_active());
        self.syncing.set(false);
    }

    fn show(&self, current: RevisionCapabilities) {
        if !self.prepared.get() {
            self.set(current.declaration.capabilities);
        }
        self.status.set_text(lifecycle::summary(&current));
        self.prepared
            .set(self.read() != current.declaration.capabilities);
        self.confirm
            .set_sensitive(lifecycle::pending(&current) && !self.prepared.get());
        self.saved.replace(Some(current));
    }

    fn bind(&self, u: &Ui, form: &Form) {
        for control in [&self.flags, &self.verify, &self.uninstall] {
            let this = self.clone();
            control.connect_toggled(move |_| {
                if this.syncing.get() {
                    return;
                }
                this.options.set_visible(this.flags.is_active());
                let current = this.saved.borrow();
                let saved = current
                    .as_ref()
                    .map_or(ScriptCapabilities::Legacy, |v| v.declaration.capabilities);
                this.prepared.set(this.read() != saved);
                this.confirm.set_sensitive(
                    !this.prepared.get() && current.as_ref().is_some_and(lifecycle::pending),
                );
            });
        }
        let Some(base) = form.base.clone() else {
            return;
        };
        let profile = u.data().profile.id;
        let script = form.script;
        let revision = base.id;
        let query = Query::default();
        let load = {
            let u = u.clone();
            let this = self.clone();
            move || {
                let this = this.clone();
                let token = query.start(&u);
                let query = query.clone();
                let generation = u.data().snap.generation;
                u.task(
                    move |a| Ok(a.capabilities(profile, script, revision)),
                    move |u, result| {
                        if !query.finish(&token) || generation != u.data().snap.generation {
                            return;
                        }
                        match result {
                            Ok(current) if !this.restoring => {
                                let current_pending = lifecycle::pending(&current);
                                this.show(current);
                                if current_pending {
                                    this.expander.set_expanded(true);
                                }
                            }
                            Ok(_) => {}
                            Err(error) => this.status.set_text(&format!(
                                "Falha ao consultar capacidades. {}",
                                error.message
                            )),
                        }
                    },
                );
            }
        };
        let on_map = load.clone();
        self.expander.connect_map(move |_| on_map());
        if self.expander.is_mapped() {
            load();
        }

        actions(&self.controls, |bar| {
            button(
                bar,
                "Declarar capacidades",
                cb!(u,form,base=>{
                    if form.dirty.get() {
                        u.say("Salve a nova revisão antes de declarar capacidades.");
                        return;
                    }
                    let this = form.capabilities.clone();
                    let Some(saved) = this.saved.borrow().clone() else {
                        u.say("Aguarde a consulta das capacidades da revisão.");
                        return;
                    };
                    let capabilities = this.read();
                    if capabilities == saved.declaration.capabilities {
                        u.say("A revisão já tem essa declaração.");
                        return;
                    }
                    let declaration = CapabilityDeclaration {
                        revision, sha256: base.sha256.clone(), capabilities,
                    };
                    let requested = declaration.clone();
                    let generation = u.data().snap.generation;
                    lifecycle::update_capabilities(&u, profile, "Falha ao declarar capacidades", move |api| {
                        api.declare_capabilities(profile, generation, script, requested)
                    }, move |u| {
                        this.show(RevisionCapabilities { declaration, locally_confirmed: false });
                        if capabilities == ScriptCapabilities::Legacy {
                            u.say("Declaração tradicional salva.");
                        } else {
                            u.say("Declaração salva. Confira as capacidades localmente para habilitar as operações adicionais.");
                        }
                    });
                }),
            );
            bar.append(&self.confirm);
            let confirm = cb!(u,form,base=>{
                let this = form.capabilities.clone();
                if form.dirty.get() || this.prepared.get() {
                    u.say("Salve a revisão e declare as mudanças antes da conferência.");
                    return;
                }
                let Some(current) = this.saved.borrow().clone() else { return; };
                lifecycle::confirm(&u, profile, &base, &current, {
                    let mut confirmed = current.clone();
                    confirmed.locally_confirmed = true;
                    move |u| {
                        this.show(confirmed.clone());
                        u.say("Capacidades confirmadas neste perfil.");
                    }
                });
            });
            self.confirm.connect_clicked(move |_| confirm());
        });
    }
}

fn assistant(u: &Ui, f: Form, objective: &str) {
    let m = u.data();
    let b=u.page("1 de 4 · Pedido","Na próxima etapa você escolhe se quer informar o destino ao agente. O nome da caixa fica neste computador.");
    b.identify(&f.name.text());
    let goal = area(&b, "O que deseja instalar ou mudar?", objective, true);
    goal.grab_focus();
    u.watch_text(&goal);
    let agents = agents_list(&b, &m, selected(&m, &f.agent).map(|a| a.id));
    button(&b, "Cadastrar agente", cb!(u=>profiles::agent(&u,None)));
    let destination = choice(
        &b,
        "Destino do pedido",
        &["Ambiente atual", "Distrobox"],
        usize::from(f.destination() == Some(Destination::Distrobox)),
    );
    let on = check(&b, "Usar pré-prompt", m.settings.use_preamble);
    let facts = Rc::new(RefCell::new(Vec::<Fact>::new()));
    u.frames.borrow_mut().last_mut().unwrap().request = Some(facts.clone());
    let clear = cb!(facts=>facts.borrow_mut().clear());
    let reset = clear.clone();
    destination.connect_selected_notify(move |_| reset());
    let reset = clear.clone();
    agents.connect_selected_notify(move |_| reset());
    let reset = clear.clone();
    on.connect_toggled(move |_| reset());
    button(&b, "Minha máquina", cb!(u=>machine::show(&u)));
    let extra = u.split(&b, "Personalizar instruções");
    label(
        &extra,
        "Revise os requisitos do destino. Na próxima etapa você escolhe os dados a compartilhar. Nenhuma informação é coletada automaticamente.",
    );
    let pre = area(
        &extra,
        "Exibir e editar nesta solicitação",
        &m.settings.preamble,
        true,
    );
    button(
        &extra,
        "Restaurar",
        cb!(pre,u=>pre.buffer().set_text(&u.data().settings.preamble)),
    );
    pre.buffer().connect_changed(move |_| clear());
    u.watch_text(&pre);
    primary(
        b.actions(),
        "Preparar solicitação",
        cb!(u=>{
        let Some(agent)=selected(&u.data(),&agents)else{u.say("Escolha ou cadastre um agente.");return};
        let req=Request{agent,goal:text(&goal),base:f.base.clone(),context:Vec::new(),preamble:on.is_active().then(||text(&pre))};
        let form=f.clone();
        let dest=if destination.selected()==0{Destination::Direct}else{Destination::Distrobox};
        let source=machine::Sharing{profile:u.data().profile.id,script:f.script,dest,selection:f.selection(dest),request:req};
        machine::share(&u,source,facts.clone(),move|u,preview,summary|confer(u,form.clone(),preview,summary))
        }),
    );
}
fn confer(u: &Ui, f: Form, preview: machine::PreviewText, summary: String) {
    let dest = preview.source.dest;
    let preamble = preview.source.request.preamble.is_some();
    let p = preview.prompt.clone();
    let b = u.page(
        "3 de 4 · Conferência",
        &format!(
            "{} · {} · {}",
            p.agent.name,
            profiles::provider(&p.agent),
            target(dest)
        ),
    );
    b.identify(&f.name.text());
    label(
        &b,
        if preamble {
            "Pré-prompt incluído"
        } else {
            "Pré-prompt desligado"
        },
    );
    label(&b, &summary);
    let side = u.split(&b, "Texto integral");
    area(&side, "Solicitação completa", &p.text, false);
    button(&b, "Alterar seleção", cb!(u=>u.back()));
    label(
        &b,
        "Confira também o objetivo, o Bash base e qualquer texto livre antes de compartilhar.",
    );
    button(
        &b,
        "Copiar solicitação",
        cb!(u,preview=>{
            let submitted=preview.clone();
            u.task(move|api|submitted.recheck(&api),|u,p|{copy(&p.text);u.say("Solicitação copiada. Atenção ao histórico da área de transferência.")})
        }),
    );
    if matches!(p.agent.provider, Provider::Ollama { .. }) && p.text.contains("<<<DADOS") {
        label(&b,"Processamento local não comprovado. Remova os dados para enviar ao modelo ou use a cópia manual.").add_css_class("warning");
    } else if matches!(p.agent.provider, Provider::Ollama { .. }) {
        let controls = row();
        primary(
            &controls,
            "Enviar ao modelo",
            cb!(u,p,f,preview=>{
            u.invalidate();
            u.say("Aguardando o modelo local…");
            let cancel=Arc::new(AtomicBool::new(false));u.cancel.replace(Some(cancel.clone()));
            let submitted=preview.clone();let a=p.agent.clone();let f=f.clone();
            u.task(move|api|api.generate(&submitted.recheck(&api)?,&cancel),move|u,v|proposal(u,f,a,v,dest))
            }),
        );
        button(
            &controls,
            "Cancelar pedido",
            cb!(u=>{u.invalidate();u.say("Pedido cancelado. O serviço pode continuar processando.")}),
        );
        let bar = wrap_actions(b.actions(), &controls);
        bar.set_max_children_per_line(2);
        bar.set_homogeneous(true);
    }
    let response = area(&b, "Colar ou digitar resposta", "", true);
    u.watch_text(&response);
    let pure = check(&b, "Tratar como Bash puro", false);
    let commands = row();
    primary(
        &commands,
        "Analisar resposta",
        cb!(u=>{
        let raw=text(&response);let mode=pure.is_active();let f=f.clone();let a=p.agent.clone();let id=u.data().profile.id;
        let mut draft=f.draft(dest);
        let script=f.script;let selection=f.selection(dest);
        u.task(move|api|{
        let mut v=api.parse(&raw)?;
        if mode&&v.bash.is_empty(){
        draft.bash=raw.clone();
        let c=api.inspect(id,script,&draft,&selection)?;
        if !c.blockers.is_empty(){return Err(Failure{kind:Kind::Invalid,message:c.blockers.join("\n")})}
        v.bash=raw;v.explanation="Bash puro classificado manualmente.".into();
        }
        Ok(v)
        },move|u,v|proposal(u,f,a,v,dest))
        }),
    );
    button(&commands, "Ajustar pedido", cb!(u=>u.back_steps(2)));
    wrap_actions(b.actions(), &commands);
}
fn proposal(u: &Ui, f: Form, a: Agent, v: Proposal, dest: Destination) {
    if v.bash.is_empty() {
        u.pop();
        u.pop();
        u.say(&format!("Esclarecimento · {} · Ajuste o pedido. Para código sem cercas, marque Bash puro antes de analisar.",v.explanation.chars().take(350).collect::<String>()));
        return;
    }
    let b = u.page(
        "4 de 4 · Proposta",
        &format!(
            "{} · Revise rede, permissões e comandos. O texto pode conter dados pessoais.",
            a.name
        ),
    );
    b.identify(&f.name.text());
    label(&b, &v.explanation);
    let side = u.split(&b, "Revisar código");
    let code = area(&side, "Código completo", &v.bash, true);
    u.watch_text(&code);
    let base = text(&f.code);
    let comparison = area(&side, "Diferenças", &diff(&base, &v.bash), false);
    code.buffer().connect_changed(move |buf| {
        comparison.buffer().set_text(&diff(
            &base,
            &buf.text(&buf.start_iter(), &buf.end_iter(), true),
        ));
    });
    button(
        side.actions(),
        "Copiar código",
        cb!(code=>copy(&text(&code))),
    );
    label(
        &b,
        &format!(
            "Usar transfere o código e o destino {} para o rascunho. Só Salvar versão grava uma revisão.",
            target(dest)
        ),
    );
    let commands = row();
    primary(
        &commands,
        "Usar no editor",
        cb!(u=>{
        f.dest.set_selected(if dest==Destination::Direct{1}else{2});
        f.author.replace((a.name.clone(),v.bash.clone()));
        f.code.buffer().set_text(&text(&code));
        f.dirty.set(true);
        if let Some(i)=u.data().agents.iter().position(|x|x.id==a.id){f.agent.set_selected(i as u32+1)}
        u.pop();u.pop();u.pop();u.pop();if !u.context_panel.is_visible(){u.toggle_details()}f.code.grab_focus();u.say("Proposta no editor. Confira antes de salvar.")
        }),
    );
    button(&commands, "Ajustar pedido", cb!(u=>u.back_steps(3)));
    wrap_actions(b.actions(), &commands);
    button(
        &b,
        "Descartar proposta",
        cb!(u=>{u.pop();u.pop();u.pop();u.pop()}),
    );
}
