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
    let blocked = p.steps.iter().any(|s| !s.check.blockers.is_empty());
    let w = primary(
        &b,
        "Confirmar instalação…",
        cb!(u=>{
        let (d,b)=u.dialog("Confirmar instalação");
        label(&b,&format!("{steps} · {}\n{RISK}\nO aplicativo não é uma sandbox.",destinations.join(", ")));
        let mark=check(&b,"Revisei os scripts e autorizo esta execução",false);
        button(&b,"Voltar",cb!(d=>d.close())).grab_focus();
        let run=primary(&b,"Executar agora",cb!(u,d,p,mark=>if mark.is_active(){d.close();start(&u,p.clone())}));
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
fn start(u: &Ui, p: Plan) {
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
fn revision(m: &Model, id: Id) -> Option<&Script> {
    m.scripts
        .iter()
        .find(|s| s.head.id == id || m.previous.get(&id).is_some_and(|old| old.0 == s.id))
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
    for r in m.history.clone() {
        let c = card(&b);
        heading(&c, &summary(&r));
        let names = r
            .results
            .iter()
            .filter_map(|o| revision(&m, o.revision))
            .map(|s| s.head.content.name.clone())
            .collect::<Vec<_>>()
            .join(", ");
        label(&c, &names);
        button(&c, "Abrir execução", cb!(u,r=>result(&u,r.clone())));
        let refresh = cb!(filter,e=>{let s=filter.selected_item().and_downcast::<gtk::StringObject>().unwrap();c.set_visible((filter.selected()==0||s.string()==status(r.status))&&names.to_lowercase().contains(&e.text().to_lowercase()))});
        let f = refresh.clone();
        filter.connect_selected_notify(move |_| f());
        e.connect_changed(move |_| refresh());
    }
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
        if let Some(s) = revision(&m, o.revision) {
            let id = s.id;
            ids.push(id);
            heading(&c, &format!("{}. {}", i + 1, s.head.content.name));
            if let Some((_, number, name)) = m.previous.get(&o.revision) {
                label(
                    &c,
                    &format!(
                        "Versão anterior {number} · {name}. A nova revisão usará a versão atual."
                    ),
                );
            }
            button(&c, "Ver versão", cb!(u=>editor::versions(&u,id)));
        } else {
            label(&c, "Versão arquivada · omitida da nova seleção.");
        }
        label(
            &c,
            &format!(
                "{} · {} · {} · código {}",
                o.revision,
                target(o.destination),
                status(o.status),
                o.code
                    .map_or_else(|| "indisponível".into(), |v| v.to_string())
            ),
        );
        area(&c, "Saída", &o.log, false);
        button(&c, "Copiar saída", cb!(o=>copy(&o.log)));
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
