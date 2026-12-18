use super::*;
use std::time::Instant;
const RISK: &str = "Estes scripts poderão alterar seus arquivos e acessar a rede. O InstallApps não desfaz essas alterações.";
pub struct Progress {
    cancel: Arc<AtomicBool>,
    panel: Panel,
    title: gtk::Label,
    log: gtk::TextView,
    bar: gtk::ProgressBar,
    paused: gtk::CheckButton,
    start: Instant,
}
pub fn plan(u: &Ui, ids: Vec<Id>) {
    let id = u.data().profile.id;
    u.task(
        move |a| {
            let p = a.plan(id, &ids)?;
            let mut versions = vec![];
            for step in &p.steps {
                versions.push(a.versions(id, step.revision.script)?)
            }
            Ok((p, versions, ids.len()))
        },
        |u, (p, versions, total)| show(u, p, versions, total),
    )
}
fn show(u: &Ui, p: Plan, versions: Vec<Vec<Revision>>, total: usize) {
    let n = p.steps.len();
    let steps = count_label(n, "passo");
    let duplicates = match total - n {
        0 => String::new(),
        1 => " · 1 duplicata removida".into(),
        count => format!(" · {count} duplicatas removidas"),
    };
    let ids: Vec<_> = p.steps.iter().map(|s| s.revision.script).collect();
    let b = u.page(
        "Revisar instalação",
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
        "Confira o impacto, operações de rede e como atualizar ou remover. Os avisos são heurísticos e não garantem segurança.",
    );
    let mut destinations = vec![];
    for (i, step) in p.steps.iter().enumerate() {
        let c = card(&b);
        let r = &step.revision;
        let destination = step.site.selected_box.as_ref().map_or_else(
            || "Ambiente atual".into(),
            |b| format!("Caixa {} · {}", b.name, step.site.system.distro),
        );
        if !destinations.contains(&destination) {
            destinations.push(destination.clone())
        }
        heading(
            &c,
            &format!(
                "{}. {} · versão {} · {}",
                i + 1,
                r.content.name,
                versions[i].len(),
                destination
            ),
        );
        label(&c, &editor::checks(&step.check));
        label(&c, &editor::details(&r.content));
        if let Some(old) = versions[i].get(1) {
            area(
                &c,
                "Diferenças desde a anterior",
                &diff(&old.content.bash, &r.content.bash),
                false,
            );
        }
        area(&c, "Código integral", &r.content.bash, false);
        label(&c, &r.sha256).set_selectable(true);
        let script = r.script;
        actions(&c, |buttons| {
            button(
                buttons,
                "Editar script",
                cb!(u=>{let s=u.data().scripts.iter().find(|s|s.id==script).cloned();u.pop();editor::edit(&u,s,None)}),
            );
            button(
                buttons,
                "Remover deste plano",
                cb!(u,ids=>{let mut list=ids.clone();list.remove(i);u.pop();if !list.is_empty(){plan(&u,list)}}),
            );
        });
    }
    Command::Refresh.bind(button(
        &b,
        "Verificar novamente",
        cb!(u,ids=>{u.pop();plan(&u,ids.clone())}),
    ));
    label(&b, RISK);
    let numbers: Vec<_> = versions.iter().map(Vec::len).collect();
    let blocked = p.steps.iter().any(|s| !s.check.blockers.is_empty());
    let w = primary(
        &b,
        "Confirmar instalação…",
        cb!(u=>{
        let (d,b)=u.dialog("Confirmar instalação");
        label(&b,&format!("{steps} · {}\n{RISK}\nO aplicativo não é uma sandbox.",destinations.join(", ")));
        let mark=check(&b,"Revisei os scripts e autorizo esta execução",false);
        button(&b,"Voltar",cb!(d=>d.close())).grab_focus();
        let run=primary(&b,"Executar agora",cb!(u,d,p,mark,numbers=>if mark.is_active(){d.close();start(&u,p.clone(),numbers.clone())}));
        run.set_sensitive(false);
        label(&b,"Marque a autorização para habilitar a execução.");
        mark.connect_toggled(move|w|run.set_sensitive(w.is_active()));
        d.present()
        }),
    );
    w.set_sensitive(!blocked);
    if blocked {
        label(&b, "Resolva os bloqueios e verifique novamente.");
    }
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
    let panel = col();
    let title = label(&panel, "Preparando…");
    let bar = gtk::ProgressBar::new();
    panel.append(&bar);
    let paused = check(&panel, "Pausar rolagem", false);
    let log = area(&panel, "Mostrar saída", "", false);
    button(&panel, "Copiar saída", cb!(log=>copy(&text(&log))));
    button(&panel, "Cancelar instalação", cb!(u=>cancel(&u,false)));
    let cancel = Arc::new(AtomicBool::new(false));
    u.running.replace(Some(Progress {
        panel,
        title,
        log,
        bar,
        paused,
        cancel: cancel.clone(),
        start: Instant::now(),
    }));
    u.activity.set_visible(true);
    u.activity.set_label("Instalação em andamento");
    active(u);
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
                        Event::Started(_) => pr.title.set_text(&format!(
                            "Etapa {} de {n} · {} · {} s",
                            done + 1,
                            p.steps[done].revision.content.name,
                            pr.start.elapsed().as_secs()
                        )),
                        Event::Output { text, .. } => {
                            log.insert(&mut log.end_iter(), &text);
                            if !pr.paused.is_active() {
                                pr.log
                                    .scroll_to_iter(&mut log.end_iter(), 0., false, 0., 1.);
                            }
                        }
                        Event::Finished(o) => {
                            done += 1;
                            pr.bar.set_fraction(done as f64 / n as f64);
                            log.insert(&mut log.end_iter(), &format!("\n{}\n", status(o.status)));
                        }
                    }
                }
                Update::End(r) => {
                    u.activity.set_visible(false);
                    u.running.take();
                    if u.closing.get() {
                        u.win.close();
                        return;
                    }
                    if on_progress(&u) {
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
                            u.install(m);
                            if u.frames.borrow().last().is_some_and(|f| {
                                f.title == "Grupos"
                                    || f.title == "Scripts"
                                    || f.title == "O que você quer instalar?"
                                    || f.title == "Resultado"
                            }) {
                                result(&u, run)
                            } else {
                                u.say(&format!(
                                    "Instalação {} · consulte Histórico.",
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
fn on_progress(u: &Ui) -> bool {
    u.frames
        .borrow()
        .last()
        .is_some_and(|f| f.title == "Instalação em andamento")
}
pub fn active(u: &Ui) {
    if on_progress(u) {
        return;
    }
    let Some(panel) = u.running.borrow().as_ref().map(|p| p.panel.clone()) else {
        return;
    };
    if let Some(parent) = panel.parent().and_downcast::<Panel>() {
        parent.remove(&panel)
    }
    let b = u.page(
        "Instalação em andamento",
        "Você pode navegar. Os logs locais podem conter dados pessoais.",
    );
    b.append(&panel);
}
pub fn cancel(u: &Ui, exit: bool) {
    let (d, b) = u.dialog("Cancelar instalação");
    label(
        &b,
        "Alterações já feitas permanecem. Processos fora do grupo podem continuar.",
    );
    button(&b, "Continuar instalação", cb!(d=>d.close())).grab_focus();
    button(
        &b,
        if exit {
            "Interromper e sair"
        } else {
            "Interromper"
        },
        cb!(u,d=>{d.close();if let Some(p)=u.running.borrow().as_ref(){u.closing.set(exit);p.cancel.store(true,Ordering::Release);u.say("Interrompendo…")}}),
    );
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
    let m = u.data();
    if u.running.borrow().is_some() {
        button(&b, "Instalação em andamento", cb!(u=>active(&u)));
    }
    if m.history.is_empty() {
        label(&b, "Comece revisando scripts ou grupos.");
    }
    for r in &m.history {
        let c = card(&b);
        heading(&c, &summary(r));
        let names = r
            .results
            .iter()
            .map(|o| historical_name(&m, o))
            .collect::<Vec<_>>()
            .join(", ");
        label(&c, &names);
        let side = u.details(&c, "Abrir execução");
        let ui = u.clone();
        let id = r.id;
        side.connect_map(move |side| {
            if side.first_child().is_none() {
                run_details(&ui, side, id);
            }
        });
        let state = r.status;
        let refresh = cb!(filter,e=>{let s=filter.selected_item().and_downcast::<gtk::StringObject>().unwrap();c.set_visible((filter.selected()==0||s.string()==status(state))&&names.to_lowercase().contains(&e.text().to_lowercase()))});
        let f = refresh.clone();
        filter.connect_selected_notify(move |_| f());
        e.connect_changed(move |_| refresh());
    }
}
fn run_details(u: &Ui, side: &Panel, id: Id) {
    let m = u.data();
    let Some(run) = m.history.iter().find(|r| r.id == id) else {
        return;
    };
    heading(side, &summary(run));
    button(
        side,
        "Ampliar resultado",
        cb!(u,run=>result(&u,run.clone())),
    );
    for (i, step) in run.results.iter().enumerate() {
        step_info(u, side, &m, step);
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
    let b = u.page("Log da execução", &historical_name(&u.data(), o));
    let view = area(&b, "Saída ampliada", &o.log, false);
    button(&b, "Copiar saída", cb!(view=>copy(&text(&view))));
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
            "{} · {} · {} · código {}",
            o.revision,
            target(o.destination),
            status(o.status),
            o.code
                .map_or_else(|| "indisponível".into(), |v| v.to_string())
        ),
    );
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
    let b = u.page("Resultado", &summary(&r));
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
        heading(&c, &format!("Passo {}", i + 1));
        ids.extend(step_info(u, &c, &m, o));
        let view = area(&c, "Saída", &o.log, false);
        actions(&c, |buttons| {
            button(buttons, "Ampliar saída", cb!(u,o=>full_log(&u,&o)));
            button(buttons, "Copiar saída", cb!(view=>copy(&text(&view))));
        });
    }
    if !ids.is_empty() {
        Command::Review.bind(button(
            &b,
            "Revisar novamente",
            cb!(u=>plan(&u,ids.clone())),
        ));
    }
    button(&b, "Voltar ao histórico", cb!(u=>u.go(4)));
}

#[test]
fn single_step_summary() {
    let mut run = Run {
        id: Id::new_v4(),
        profile: Id::new_v4(),
        started_utc: 1,
        ended_utc: Some(3),
        status: Status::Succeeded,
        results: vec![Outcome {
            script: Id::new_v4(),
            revision: Id::new_v4(),
            destination: Destination::Direct,
            status: Status::Succeeded,
            code: Some(0),
            log: String::new(),
        }],
    };
    assert!(summary(&run).ends_with("Concluída · 1 passo · 2 s"));
    run.results.push(run.results[0].clone());
    assert!(summary(&run).ends_with("Concluída · 2 passos · 2 s"));
}
