use super::*;
use std::time::Instant;
const RISK: &str = "Estes scripts poderão alterar seus arquivos e acessar a rede. O InstallApps não desfaz essas alterações.";
pub struct Progress {
    cancel: Arc<AtomicBool>,
    operation: Operation,
    panel: Panel,
    output: Panel,
    commands: Panel,
    log_actions: Panel,
    title: gtk::Label,
    elapsed: gtk::Label,
    states: Vec<gtk::Label>,
    log: gtk::TextView,
    bar: gtk::ProgressBar,
    paused: gtk::CheckButton,
    start: Instant,
}
#[derive(Clone)]
enum Request {
    Traditional(Vec<Id>),
    Individual(OperationRequest),
}
struct Review {
    plan: Plan,
    versions: Vec<(usize, Option<Revision>)>,
    capabilities: Option<RevisionCapabilities>,
}
impl Request {
    fn load(&self, a: &Api, profile: Id) -> Result<Review> {
        let plan = match self {
            Self::Traditional(ids) => a.plan(profile, ids)?,
            Self::Individual(request) => a.plan_operation(profile, *request)?,
        };
        let versions = plan
            .steps
            .iter()
            .map(|step| {
                let versions = a.versions(profile, step.revision.script)?;
                let position = versions
                    .iter()
                    .position(|v| v.id == step.revision.id)
                    .ok_or_else(|| Failure {
                        kind: Kind::Conflict,
                        message: "A versão revisada mudou. Confira a seleção.".into(),
                    })?;
                Ok((
                    versions.len() - position,
                    versions.get(position + 1).cloned(),
                ))
            })
            .collect::<Result<Vec<_>>>()?;
        let capabilities = match self {
            Self::Individual(request) => {
                Some(a.capabilities(profile, request.script, request.expected_revision)?)
            }
            Self::Traditional(_) => None,
        };
        if a.open(profile)?.generation != plan.generation {
            return Err(Failure {
                kind: Kind::Conflict,
                message: "O plano mudou. Verifique novamente antes de autorizar.".into(),
            });
        }
        Ok(Review {
            plan,
            versions,
            capabilities,
        })
    }
}
pub fn plan(u: &Ui, ids: Vec<Id>) {
    plan_if(u, ids, |_| true);
}
pub(super) fn plan_if(u: &Ui, ids: Vec<Id>, current: impl FnOnce(&Ui) -> bool + 'static) {
    prepare(u, Request::Traditional(ids), current);
}
pub fn plan_operation(u: &Ui, request: OperationRequest) {
    plan_operation_if(u, request, |_| true);
}
pub(super) fn plan_operation_if(
    u: &Ui,
    request: OperationRequest,
    current: impl FnOnce(&Ui) -> bool + 'static,
) {
    prepare(u, Request::Individual(request), current);
}
fn prepare(u: &Ui, request: Request, current: impl FnOnce(&Ui) -> bool + 'static) {
    if u.running.borrow().is_some() {
        u.say("Aguarde o fim da execução para revisar outro plano.");
        return;
    }
    let profile = u.data().profile.id;
    request_review(u, profile, request.clone(), move |u, review| {
        if current(u) {
            match review {
                Ok(review) if current_plan(u, &review.plan) => show(u, request, review),
                Ok(_) => u.say("O plano mudou. Revise a seleção novamente."),
                Err(e) => u.error(e),
            }
        }
    });
}
fn request_review(
    u: &Ui,
    profile: Id,
    request: Request,
    done: impl FnOnce(&Ui, Result<Review>) + 'static,
) {
    u.say("Verificando versões e destinos…");
    let token = u.plan_query.start(u);
    let pending = token.clone();
    let planning = u.planning.clone();
    u.task(
        move |a| {
            // A fachada mantém somente um plano pendente por perfil.
            let _serial = planning.lock().unwrap();
            Ok((!pending.load(Ordering::Acquire)).then(|| request.load(&a, profile)))
        },
        move |u, review| {
            if u.plan_query.finish(&token)
                && let Some(review) = review
            {
                done(u, review);
            }
        },
    );
}
fn current_plan(u: &Ui, p: &Plan) -> bool {
    let m = u.data();
    m.profile.id == p.profile && m.snap.generation == p.generation && u.running.borrow().is_none()
}
fn invocation_label(invocation: Invocation) -> &'static str {
    match invocation {
        Invocation::NoArguments => "Sem argumentos",
        Invocation::Install => "--install",
        Invocation::Check => "--check",
        Invocation::Uninstall => "--uninstall",
    }
}
fn operation_label(operation: Operation) -> &'static str {
    match operation {
        Operation::Install => "Instalação",
        Operation::Check => "Verificação",
        Operation::Uninstall => "Desinstalação",
    }
}
fn confirmation_label(operation: Operation) -> &'static str {
    match operation {
        Operation::Install => "Confirmar instalação",
        Operation::Check => "Confirmar verificação",
        Operation::Uninstall => "Confirmar desinstalação",
    }
}
fn progress_title(operation: Operation) -> &'static str {
    match operation {
        Operation::Install => "Instalando",
        Operation::Check => "Verificando instalação",
        Operation::Uninstall => "Desinstalando",
    }
}
fn step_destination(step: &Step) -> String {
    step.site.selected_box.as_ref().map_or_else(
        || "Ambiente atual".into(),
        |b| format!("Caixa {} · {}", b.name, step.site.system.distro),
    )
}
fn show(u: &Ui, request: Request, review: Review) {
    let Review {
        plan: p,
        versions,
        capabilities,
    } = review;
    let n = p.steps.len();
    let total = match &request {
        Request::Traditional(ids) => ids.len(),
        Request::Individual(_) => 1,
    };
    let operation = p.steps[0].operation;
    let title = match operation {
        Operation::Install => "Revisar instalação",
        Operation::Check => "Revisar verificação",
        Operation::Uninstall => "Revisar desinstalação",
    };
    let steps = count_label(n, "passo");
    let duplicates = match total - n {
        0 => String::new(),
        1 => " · 1 duplicata removida".into(),
        count => format!(" · {count} duplicatas removidas"),
    };
    let ids: Vec<_> = p.steps.iter().map(|s| s.revision.script).collect();
    let b = u.page(
        title,
        &format!(
            "{steps}{duplicates} · {} s por passo\n{}",
            p.timeout_secs,
            host(&p.host)
        ),
    );
    if p.steps.iter().any(|s| s.site.selected_box.is_some()) {
        label(
            &b,
            "O Distrobox ajuda a organizar dependências. Ele pode acessar sua pasta pessoal e outros recursos do sistema. Revise o script antes de executar.",
        );
    }
    label(
        &b,
        "Confira o impacto, os acessos à rede e os efeitos das operações declaradas. A revisão do programa verifica ambiente e requisitos. Confirme a procedência do código e dos downloads antes de autorizar.",
    );
    if operation == Operation::Check {
        label(
            &b,
            "A verificação executa Bash e pode alterar arquivos ou acessar a rede.",
        )
        .add_css_class("notice");
    }
    let mut destinations = vec![];
    let mut numbers = vec![];
    for (i, step) in p.steps.iter().enumerate() {
        let c = card(&b);
        let r = &step.revision;
        let destination = step_destination(step);
        let (number, previous) = &versions[i];
        numbers.push(*number);
        if !destinations.contains(&destination) {
            destinations.push(destination.clone())
        }
        heading(
            &c,
            &format!(
                "{}. {} · versão {} · {}",
                i + 1,
                r.content.name,
                number,
                destination
            ),
        );
        label(&c, &editor::checks(&step.check));
        let script = r.script;
        let buttons = row();
        let title = format!("Ver passo {}", i + 1);
        let side = u.details(&buttons, &title);
        if matches!(request, Request::Traditional(_)) {
            button(
                &buttons,
                "Remover deste plano",
                cb!(u,ids=>{
                    let mut list=ids.clone();
                    list.remove(i);
                    u.pop();
                    if !list.is_empty(){plan(&u,list)}
                }),
            );
        }
        wrap_actions(&c, &buttons);
        side.identify(&format!("{} · versão {}", r.content.name, number));
        label(
            &side,
            &format!(
                "Destino efetivo · {destination}\n{}",
                host(&step.site.system)
            ),
        );
        label(
            &side,
            &format!(
                "Operação · {}\nArgumentos do Bash · {}",
                operation_label(step.operation),
                invocation_label(step.invocation),
            ),
        );
        if let Some(capabilities) = &capabilities {
            let protocol = match capabilities.declaration.capabilities {
                ScriptCapabilities::Legacy => "Legacy",
                ScriptCapabilities::FlagsV1 { .. } if capabilities.locally_confirmed => {
                    "FlagsV1 · confirmação local registrada"
                }
                ScriptCapabilities::FlagsV1 { .. } => "FlagsV1 · confirmação local pendente",
            };
            label(&side, &format!("Protocolo · {protocol}"));
        }
        label(&side, &editor::details(&r.content));
        label(&side, &editor::checks(&step.check));
        area(&side, "Código integral", &r.content.bash, false);
        if let Some(old) = previous {
            area(
                &side,
                "Diferenças desde a anterior",
                &diff(&old.content.bash, &r.content.bash),
                false,
            );
        }
        label(&side, &format!("SHA-256 · {}", r.sha256)).set_selectable(true);
        let hash = &r.sha256;
        actions(side.actions(), |buttons| {
            button(buttons, "Copiar hash", cb!(hash=>copy(&hash)));
            button(
                buttons,
                "Editar script",
                cb!(u=>{
                    let s=u.data().scripts.iter().find(|s|s.id==script).cloned();
                    u.pop();
                    editor::edit(&u,s,None)
                }),
            );
        });
    }
    u.show_first_detail();
    let commands = row();
    let blocked = p.steps.iter().any(|s| !s.check.blockers.is_empty());
    let fresh = Rc::new(Cell::new(true));
    let refresh = compact("Verificar novamente");
    commands.append(&refresh);
    Command::Refresh.bind(refresh.clone());
    let title = confirmation_label(operation);
    let confirm = primary(
        &commands,
        &format!("{title}…"),
        cb!(u,p,fresh=>{
            if !blocked && fresh.get() && current_plan(&u, &p) {
                authorize(&u, &p, &numbers, &destinations);
            } else {
                u.say("O plano mudou. Use Verificar novamente antes de autorizar.");
            }
        }),
    );
    confirm.set_sensitive(!blocked);
    refresh.connect_clicked({
        let u = u.clone();
        move |_| {
            if u.running.borrow().is_some() {
                u.say("Aguarde o fim da execução para revisar outro plano.");
                return;
            }
            fresh.set(false);
            confirm.set_sensitive(false);
            let request = request.clone();
            request_review(
                &u,
                p.profile,
                request.clone(),
                move |u, review| match review {
                    Ok(review) if current_plan(u, &review.plan) => {
                        u.pop();
                        show(u, request, review);
                    }
                    Ok(_) => u.say("O plano mudou. Revise a seleção novamente."),
                    Err(e) => u.error(e),
                },
            );
        }
    });
    wrap_actions(b.actions(), &commands);
    label(&b, RISK).add_css_class("notice");
    if blocked {
        label(&b, "Resolva os bloqueios e verifique novamente.");
    }
}
fn authorize(u: &Ui, p: &Plan, numbers: &[usize], destinations: &[String]) {
    let operation = p.steps[0].operation;
    let destructive = operation == Operation::Uninstall;
    let title = confirmation_label(operation);
    let (d, b) = u.dialog(title);
    if destructive {
        heading(&b, &p.steps[0].revision.content.name);
        attribute(&b, "Destino efetivo", &destinations.join(", "));
    } else {
        if p.steps.len() == 1 {
            label(
                &b,
                &format!("Aplicativo · {}", p.steps[0].revision.content.name),
            );
        }
        label(
            &b,
            &format!(
                "{}\nDestino efetivo · {}",
                count_label(p.steps.len(), "passo"),
                destinations.join(", "),
            ),
        );
    }
    label(&b, &format!("{RISK}\nO aplicativo não é uma sandbox."));
    if destructive {
        label(
            &b,
            "A desinstalação pode remover o aplicativo e seus dados.",
        )
        .add_css_class("notice");
    }
    if operation == Operation::Check {
        label(&b, "A verificação executa o código Bash revisado.");
    }
    let mark = check(&b, "Revisei os scripts e autorizo esta execução", false);
    let p = p.clone();
    let numbers = numbers.to_vec();
    dialog_actions(
        &d,
        &b,
        if destructive { "Cancelar" } else { "Voltar" },
        |r| {
            let used = Cell::new(false);
            let action = if operation == Operation::Check {
                "Executar verificação"
            } else {
                title
            };
            let run = primary(
                r,
                action,
                cb!(u,d,p,mark=>{
                    if mark.is_active() && !used.replace(true) {
                        d.close();
                        if current_plan(&u, &p) {
                            start(&u, p.clone(), numbers.clone());
                        } else {
                            u.say("O plano mudou. Use Verificar novamente antes de autorizar.");
                        }
                    }
                }),
            );
            if destructive {
                run.add_css_class("destructive");
            }
            run.set_sensitive(false);
            mark.connect_toggled(move |w| run.set_sensitive(w.is_active()));
        },
    );
    label(&b, "Marque a autorização para habilitar a execução.");
    d.present()
}
enum Update {
    Step(Event),
    End(Result<Run>),
}
fn start(u: &Ui, p: Plan, numbers: Vec<usize>) {
    if u.running.borrow().is_some() {
        return;
    }
    u.pop();
    let operation = p.steps[0].operation;
    let panel = col();
    let title = label(&panel, "Preparando…");
    let bar = gtk::ProgressBar::new();
    panel.append(&bar);
    let elapsed = label(&panel, "Tempo decorrido · 0 s");
    let mut states = vec![];
    for (i, (step, number)) in p.steps.iter().zip(&numbers).enumerate() {
        let c = card(&panel);
        heading(
            &c,
            &format!(
                "{}. {} · versão {number}",
                i + 1,
                step.revision.content.name
            ),
        );
        label(
            &c,
            &format!(
                "{} · {}",
                operation_label(step.operation),
                step_destination(step)
            ),
        );
        states.push(label(&c, status(Status::Pending)));
    }
    let output = col();
    let controls = row();
    let paused = check(&controls, "Pausar rolagem", false);
    let log = area(&output, "Mostrar saída", "", false);
    button(&controls, "Copiar saída", cb!(log=>copy(&text(&log))));
    let log_actions = col();
    wrap_actions(&log_actions, &controls);
    label(&output,"A saída do passo atual pode conter dados pessoais. O histórico guarda até 256 KiB por passo.").add_css_class("muted");
    let commands = col();
    button(
        &commands,
        &format!("Cancelar {}", operation_label(operation).to_lowercase()),
        cb!(u=>cancel(&u,false)),
    );
    let cancel = Arc::new(AtomicBool::new(false));
    u.running.replace(Some(Progress {
        operation,
        panel,
        output,
        commands,
        log_actions,
        elapsed,
        states,
        title,
        log,
        bar,
        paused,
        cancel: cancel.clone(),
        start: Instant::now(),
    }));
    u.activity.set_visible(true);
    u.activity.set_label(progress_title(operation));
    active(u);
    let ui = u.clone();
    let clock = cancel.clone();
    let timer = glib::timeout_add_seconds_local(1, move || {
        let state = ui.running.borrow();
        let Some(pr) = state.as_ref().filter(|pr| Arc::ptr_eq(&clock, &pr.cancel)) else {
            return glib::ControlFlow::Break;
        };
        pr.elapsed.set_text(&format!(
            "Tempo decorrido · {} s",
            pr.start.elapsed().as_secs()
        ));
        glib::ControlFlow::Continue
    });
    let (tx, rx) = async_channel::bounded(32);
    let api = u.api();
    let consent = Consent {
        plan: p.id,
        digest: p.digest,
    };
    std::thread::spawn(move || {
        let run = api.execute(consent, &cancel, &mut |e| {
            let _ = tx.send_blocking(Update::Step(e));
        });
        let _ = tx.send_blocking(Update::End(run));
    });
    let u = u.clone();
    glib::spawn_future_local(async move {
        let n = p.steps.len();
        let mut done = 0;
        while let Ok(event) = rx.recv().await {
            match event {
                Update::Step(e) => {
                    let r = u.running.borrow();
                    let pr = r.as_ref().unwrap();
                    let log = pr.log.buffer();
                    match e {
                        Event::Started(_) => {
                            log.set_text("");
                            pr.states[done].set_text(status(Status::Running));
                            pr.title.set_text(&format!(
                                "Etapa {} de {n} · {}",
                                done + 1,
                                p.steps[done].revision.content.name
                            ));
                        }
                        Event::Output { text, .. } => {
                            log.insert(&mut log.end_iter(), &text);
                            if !pr.paused.is_active() {
                                pr.log
                                    .scroll_to_iter(&mut log.end_iter(), 0., false, 0., 1.);
                            }
                        }
                        Event::Finished(o) => {
                            pr.states[done].set_text(status(o.status));
                            done += 1;
                            pr.bar.set_fraction(done as f64 / n as f64);
                            if text(&pr.log) != o.log {
                                log.set_text(&o.log);
                            }
                        }
                    }
                }
                Update::End(r) => {
                    timer.remove();
                    u.activity.set_visible(false);
                    let progress = u.running.take().unwrap();
                    clear(&progress.panel);
                    label(&progress.panel, "Execução encerrada. Consulte o histórico.");
                    clear(&progress.commands);
                    button(&progress.commands, "Consultar histórico", cb!(u=>u.go(4)));
                    if u.closing.get() {
                        u.win.close();
                        return;
                    }
                    let visible = on_progress(&u, operation);
                    if visible {
                        u.pop()
                    }
                    match r {
                        Ok(run) => {
                            let mut m = (*u.data()).clone();
                            for (step, n) in p.steps.iter().zip(numbers.iter()) {
                                let r = &step.revision;
                                m.revisions
                                    .insert(r.id, (r.script, *n, r.content.name.clone()));
                            }
                            m.history.insert(0, run.clone());
                            u.model.replace(Some(Rc::new(m)));
                            if let Some(list) = find(&u.body.clone().upcast(), "history-runs")
                                .and_downcast::<Panel>()
                            {
                                refresh_history(&u, &list);
                            }
                            if visible {
                                result(&u, run)
                            } else {
                                u.activity.set_label("Ver resultado");
                                u.activity.set_visible(true);
                                u.say(&format!(
                                    "{} · {} · consulte Histórico.",
                                    operation_label(operation),
                                    status(run.status)
                                ))
                            }
                        }
                        Err(e) => u.error(e),
                    }
                    break;
                }
            }
        }
    });
}
fn on_progress(u: &Ui, operation: Operation) -> bool {
    u.frames
        .borrow()
        .last()
        .is_some_and(|f| f.title == progress_title(operation))
}
pub fn active(u: &Ui) {
    let current = u.running.borrow().as_ref().map(|p| {
        (
            p.panel.clone(),
            p.output.clone(),
            p.commands.clone(),
            p.log_actions.clone(),
            p.operation,
        )
    });
    let Some((panel, output, commands, log_actions, operation)) = current else {
        u.activity.set_visible(false);
        if let Some(run) = u.data().history.first() {
            result(u, run.clone())
        }
        return;
    };
    if on_progress(u, operation) {
        return;
    }
    for part in [&panel, &output, &commands, &log_actions] {
        if let Some(parent) = part.parent().and_downcast::<Panel>() {
            parent.remove(part)
        }
    }
    let b = u.page(
        progress_title(operation),
        "Você pode navegar. Os logs locais podem conter dados pessoais.",
    );
    b.append(&panel);
    b.actions().append(&commands);
    let side = u.split(&b, "Saída da execução");
    side.append(&output);
    side.actions().append(&log_actions);
}
pub fn cancel(u: &Ui, exit: bool) {
    let Some(operation) = u.running.borrow().as_ref().map(|p| p.operation) else {
        return;
    };
    let name = operation_label(operation).to_lowercase();
    let (d, b) = u.dialog(&format!("Cancelar {name}"));
    label(
        &b,
        "Alterações já feitas permanecem. Processos fora do grupo podem continuar.",
    );
    dialog_actions(&d, &b, &format!("Continuar {name}"), |r| {
        button(
            r,
            if exit {
                "Interromper e sair"
            } else {
                "Interromper"
            },
            cb!(u,d=>{d.close();if let Some(p)=u.running.borrow().as_ref(){u.closing.set(exit);p.cancel.store(true,Ordering::Release);u.say("Interrompendo…")}}),
        );
    });
    d.present()
}
fn historical_name(m: &Model, o: &Outcome) -> String {
    if let Some((id, n, name)) = m.revisions.get(&o.revision)
        && *id == o.script
    {
        return format!("{name} · versão {n}");
    }
    m.scripts
        .iter()
        .find(|s| s.id == o.script && s.head.id == o.revision)
        .map_or_else(
            || format!("Revisão {}", o.revision),
            |s| s.head.content.name.clone(),
        )
}
fn summary(r: &Run) -> String {
    format!(
        "{} · {} · {} · {} s",
        time(r.started_utc),
        status(r.status),
        count_label(r.results.len(), "passo"),
        r.ended_utc.unwrap_or(r.started_utc) - r.started_utc
    )
}
const OPERATION_FILTERS: [Operation; 3] =
    [Operation::Install, Operation::Check, Operation::Uninstall];

fn history_matches(run: &Run, operation: Operation) -> bool {
    run.results.iter().any(|o| o.operation == operation)
}

pub fn history(u: &Ui) {
    let b = u.page(
        "Histórico",
        "O resultado anterior não comprova que o aplicativo continua instalado.",
    );
    let e = entry(&b, "Buscar script", "");
    e.set_widget_name("search");
    let filter = choice(
        &b,
        "Filtro de estado",
        &[
            "Todos",
            "Concluída",
            "Falhou",
            "Cancelada",
            "Tempo esgotado",
            "Interrompida",
        ],
        0,
    );
    filter.set_widget_name("history-state");
    let operation = choice(
        &b,
        "Filtro de operação",
        &["Todos", "Instalação", "Verificação", "Desinstalação"],
        0,
    );
    operation.set_widget_name("history-operation");
    if let Some(p) = u.running.borrow().as_ref() {
        label(
            &b,
            &format!(
                "Use {} na barra superior para voltar à execução.",
                progress_title(p.operation)
            ),
        )
        .set_widget_name("history-active");
    }
    let list = col();
    list.set_widget_name("history-runs");
    b.append(&list);
    refresh_history(u, &list);
    list.connect_map({
        let u = u.clone();
        move |list| {
            let list = list.downgrade();
            let u = u.clone();
            // O mapa também ocorre enquanto Voltar restaura a pilha de páginas.
            glib::idle_add_local_once(move || {
                if let Some(list) = list.upgrade().filter(|list| list.is_mapped()) {
                    refresh_history(&u, &list);
                }
            });
        }
    });
}
fn refresh_history(u: &Ui, list: &Panel) {
    let root = u.body.clone().upcast();
    let Some(e) = find(&root, "search").and_downcast::<Entry>() else {
        return;
    };
    let Some(filter) = find(&root, "history-state").and_downcast::<gtk::DropDown>() else {
        return;
    };
    let Some(operation) = find(&root, "history-operation").and_downcast::<gtk::DropDown>() else {
        return;
    };
    if u.running.borrow().is_none()
        && let Some(active) = find(&root, "history-active")
    {
        active.set_visible(false);
    }
    let m = u.data();
    if m.history.is_empty() {
        if list.first_child().is_none() {
            label(list, "Comece revisando scripts ou grupos.").set_widget_name("history-empty");
        }
        return;
    }
    if let Some(empty) = find(list.upcast_ref(), "history-empty") {
        list.remove(&empty);
    }
    let newest = list
        .first_child()
        .and_then(|c| Id::parse_str(&c.widget_name()).ok());
    let missing = m
        .history
        .iter()
        .position(|r| Some(r.id) == newest)
        .unwrap_or(m.history.len());
    for r in m.history[..missing].iter().rev() {
        let c = u.filterable_card(list);
        c.set_widget_name(&r.id.to_string());
        list.reorder_child_after(&c, None::<&gtk::Widget>);
        heading(&c, &summary(r));
        let names = r
            .results
            .iter()
            .map(|o| historical_name(&m, o))
            .collect::<Vec<_>>()
            .join(", ");
        let operations = OPERATION_FILTERS
            .iter()
            .copied()
            .filter(|op| history_matches(r, *op))
            .map(operation_label)
            .collect::<Vec<_>>()
            .join(", ");
        if !operations.is_empty() {
            label(&c, &operations);
        }
        label(&c, &names);
        let side = u.details(&c, "Abrir execução");
        side.identify(&summary(r));
        let ui = u.clone();
        let id = r.id;
        button(
            side.actions(),
            "Ampliar resultado",
            cb!(u=>if let Some(run)=u.data().history.iter().find(|r|r.id==id){result(&u,run.clone())}),
        );
        side.connect_map(move |side| {
            if side.first_child().is_none() {
                run_details(&ui, side, id);
            }
        });
        let state = r.status;
        let matches = OPERATION_FILTERS.map(|op| history_matches(r, op));
        let names = names.to_lowercase();
        let query = e.downgrade();
        let state_filter = filter.downgrade();
        let operation_filter = operation.downgrade();
        let refresh = move || {
            let (Some(filter), Some(e), Some(operation)) = (
                state_filter.upgrade(),
                query.upgrade(),
                operation_filter.upgrade(),
            ) else {
                return;
            };
            let state_matches = filter.selected() == 0
                || filter
                    .selected_item()
                    .and_downcast::<gtk::StringObject>()
                    .is_some_and(|s| s.string() == status(state));
            let operation_matches = operation.selected() == 0
                || matches
                    .get(operation.selected().saturating_sub(1) as usize)
                    .copied()
                    .unwrap_or(false);
            c.set_visible(
                state_matches && operation_matches && names.contains(&e.text().to_lowercase()),
            );
        };
        refresh();
        let f = refresh.clone();
        filter.connect_selected_notify(move |_| f());
        let f = refresh.clone();
        operation.connect_selected_notify(move |_| f());
        e.connect_changed(move |_| refresh());
    }
}
fn run_details(u: &Ui, side: &Panel, id: Id) {
    let m = u.data();
    let Some(run) = m.history.iter().find(|r| r.id == id) else {
        return;
    };

    for (i, step) in run.results.iter().enumerate() {
        step_info(u, side, &m, step);
        let view = area(side, "Saída", &step.log, false);
        button(side, "Copiar saída", cb!(view=>copy(&text(&view))));
        button(
            side,
            "Ver saída completa",
            cb!(u=>{
                if let Some(out)=u.data().history.iter().find(|r|r.id==id).and_then(|r|r.results.get(i)){
                    full_log(&u,out);
                }
            }),
        );
    }
}
fn full_log(u: &Ui, o: &Outcome) {
    let b = u.page("Log da execução", "");
    b.identify(&historical_name(&u.data(), o));
    let view = area(&b, "Saída ampliada", &o.log, false);
    button(b.actions(), "Copiar saída", cb!(view=>copy(&text(&view))));
    view.grab_focus();
}
fn step_info(u: &Ui, c: &Panel, m: &Model, o: &Outcome) -> Option<Id> {
    heading(c, &historical_name(m, o));
    let active = m.scripts.iter().find(|s| s.id == o.script);
    let current = active.is_some_and(|s| s.head.id == o.revision);
    let known = m
        .revisions
        .get(&o.revision)
        .is_some_and(|v| v.0 == o.script);
    label(
        c,
        &format!(
            "{} · {} · {} · {} · {} · código {}",
            o.revision,
            if o.operation == Operation::Install && o.invocation == Invocation::NoArguments {
                "Instalação tradicional"
            } else {
                operation_label(o.operation)
            },
            invocation_label(o.invocation),
            target(o.destination),
            status(o.status),
            o.code
                .map_or_else(|| "indisponível".into(), |v| v.to_string())
        ),
    );
    if matches!(o.status, Status::Failed | Status::TimedOut) {
        button(c, "Pedir correção à IA", cb!(u,o=>editor::repair(&u,&o)));
    }
    if !known && !current {
        label(c, "Script não identificado · log preservado.");
        return None;
    }
    if active.is_none() {
        label(c, "Script arquivado · fora da nova seleção.");
    } else if !current {
        label(c, "Versão anterior. A nova revisão usará a versão atual.");
    }
    let id = o.script;
    let revision = o.revision;
    button(
        c,
        "Ver versão",
        cb!(u=>editor::historical_version(&u,id,revision)),
    );
    active.map(|s| s.id)
}
pub fn result(u: &Ui, r: Run) {
    let b = u.page("Resultado", "");
    b.identify(&summary(&r));
    let m = u.data();
    let mut ids = vec![];
    if r.status != Status::Succeeded {
        label(
            &b,
            "Confira a saída e ajuste o script antes de revisar novamente.",
        );
    }
    for (i, o) in r.results.iter().enumerate() {
        let c = card(&b);
        heading(&c, &format!("{}. {}", i + 1, historical_name(&m, o)));
        label(
            &c,
            &format!(
                "{} · {} · {}",
                operation_label(o.operation),
                status(o.status),
                target(o.destination)
            ),
        );
        let side = u.details(&c, &format!("Detalhes do passo {}", i + 1));
        side.identify(&historical_name(&m, o));
        ids.extend(step_info(u, &side, &m, o));
        let view = area(&side, "Saída", &o.log, false);
        actions(side.actions(), |buttons| {
            button(buttons, "Ampliar saída", cb!(u,o=>full_log(&u,&o)));
            button(buttons, "Copiar saída", cb!(view=>copy(&text(&view))));
        });
    }
    u.show_first_detail();
    label(
        &b,
        "Uma execução anterior não comprova que o aplicativo continua instalado.",
    )
    .add_css_class("notice");
    let commands = row();
    if !ids.is_empty() {
        let individual = match r.results.as_slice() {
            [o] if o.operation != Operation::Install || o.invocation == Invocation::Install => {
                Some((o.script, o.operation))
            }
            _ => None,
        };
        let review_label = match individual.map(|(_, operation)| operation) {
            Some(Operation::Check) => "Revisar nova verificação",
            Some(Operation::Uninstall) => "Revisar nova desinstalação",
            _ => "Revisar novamente",
        };
        Command::Review.bind(button(
            &commands,
            review_label,
            cb!(u=>{
                if let Some((script, operation)) = individual {
                    let m = u.data();
                    if let Some(s) = m.scripts.iter().find(|s| s.id == script) {
                        plan_operation(&u, OperationRequest { script, operation, expected_revision: s.head.id });
                    }
                } else {
                    plan(&u, ids.clone());
                }
            }),
        ));
    }
    button(
        &commands,
        "Voltar ao histórico",
        cb!(u=>{
            if u.section.get()==4 {u.back()}else{u.go(4)}
        }),
    );
    wrap_actions(b.actions(), &commands);
}

#[cfg(test)]
fn fixture_run() -> Run {
    Run {
        id: Id::new_v4(),
        profile: Id::new_v4(),
        started_utc: 1,
        ended_utc: Some(3),
        status: Status::Succeeded,
        results: vec![Outcome {
            script: Id::new_v4(),
            revision: Id::new_v4(),
            destination: Destination::Direct,
            operation: Operation::Install,
            invocation: Invocation::NoArguments,
            status: Status::Succeeded,
            code: Some(0),
            log: String::new(),
        }],
    }
}

#[test]
fn single_step_summary() {
    let mut run = fixture_run();
    assert!(summary(&run).ends_with("Concluída · 1 passo · 2 s"));
    run.results.push(run.results[0].clone());
    assert!(summary(&run).ends_with("Concluída · 2 passos · 2 s"));
}

#[test]
fn history_operation_filter_includes_unbound_group_steps() {
    let mut run = fixture_run();
    let mut unbound = run.results[0].clone();
    unbound.script = Id::nil();
    unbound.revision = Id::new_v4();
    run.results.insert(0, unbound);
    let mut retired = run.results[1].clone();
    retired.operation = Operation::Uninstall;
    retired.invocation = Invocation::Uninstall;
    run.results.push(retired);

    assert!(history_matches(&run, Operation::Install));
    assert!(history_matches(&run, Operation::Uninstall));
    assert!(!history_matches(&run, Operation::Check));
    assert!(summary(&run).ends_with("3 passos · 2 s"));
    run.results.remove(1);
    assert!(history_matches(&run, Operation::Install));
}
