use super::*;
use gtk::FileChooserAction;

pub fn welcome(u: &Ui, available: Vec<Profile>) {
    let b = u.page(
        "Onde você quer começar?",
        "Seu perfil fica neste computador. Você pode levá-lo em um arquivo.",
    );
    b.root.set_halign(gtk::Align::Center);
    b.root.add_css_class("welcome");
    b.root.set_size_request(440, -1);
    let n = entry(&b, "Nome do perfil", "");
    n.grab_focus();
    let commands = row();
    primary(
        &commands,
        "Criar perfil",
        cb!(u=>{let name=n.text().to_string();u.update(move|a|a.create(&name),|u|u.reset(0))}),
    );
    button(&commands, "Importar arquivo", cb!(u=>import(&u)));
    wrap_actions(b.actions(), &commands);
    for p in available {
        button(
            &b,
            &format!("Abrir perfil existente · {}", p.name),
            cb!(u=>u.update(move|a|a.open(p.id),|u|u.reset(0))),
        );
    }
    button(&b, "Como funciona?", cb!(u=>help::show(&u)));
}
pub fn menu(u: &Ui) {
    let (d, b) = u.dialog("Perfil atual");
    label(&b, &u.data().profile.name);
    button(&b, "Minha máquina", cb!(d,u=>{d.close();machine::show(&u)}));
    button(&b, "Perfis e arquivos", cb!(d,u=>{d.close();u.go(5)}));
    label(&b, machine::NOTICE);
    d.present()
}
pub fn home(u: &Ui) {
    let m = u.data();
    let b = u.page(
        "O que você quer instalar?",
        "Crie uma versão, organize a sequência e confira cada passo antes de executar.",
    );
    Command::New.bind(primary(
        b.actions(),
        "Criar script",
        cb!(u=>editor::edit(&u,None,None)),
    ));
    let c = card(&b);
    heading(
        &c,
        &format!(
            "{} {} · {}{}",
            m.host.distro,
            m.host.version,
            m.host.arch,
            if m.host.container {
                " · Em contêiner"
            } else {
                ""
            }
        ),
    );
    let actions = row();

    button(&actions, "Minha máquina", cb!(u=>machine::show(&u)));
    let environment = u.details(&actions, "Detalhes do ambiente");
    wrap_actions(&c, &actions);
    label(&environment, &host(&m.host));
    label(
        &environment,
        "Ambiente atual executa no sistema em que você abriu o InstallApps. A caixa é verificada separadamente.",
    );
    button(&environment, "Entender ambiente", cb!(u=>help::show(&u)));
    if u.invite.replace(false) && m.context.facts.is_empty() {
        let i = card(&b);
        label(
            &i,
            "Quer adaptar as sugestões de instalação a este computador?",
        );
        let r = row();

        button(&r, "Configurar", cb!(u=>machine::show(&u)));
        let weak = i.downgrade();
        button(&r, "Agora não", move || {
            if let Some(i) = weak.upgrade() {
                i.set_visible(false)
            }
        });
        wrap_actions(&i, &r);
    }
    if m.scripts.is_empty() {
        let c = card(&b);
        heading(
            &c,
            "1. Crie um script · 2. Monte um grupo · 3. Revise e instale",
        );
        button(
            &c,
            "Experimentar exemplo",
            cb!(u=>editor::edit(&u,None,Some(editor::example()))),
        );
    }
    if !m.scripts.is_empty() {
        heading(&b, "Scripts recentes");
        let mut recent: Vec<_> = m.scripts.iter().collect();
        recent.sort_by_key(|s| std::cmp::Reverse(s.head.created_utc));
        for script in recent.into_iter().take(3) {
            let s = script.clone();
            button(
                &b,
                &format!("Editar · {}", s.head.content.name),
                cb!(u=>editor::edit(&u,Some(s.clone()),None)),
            );
        }
    }
    let mut groups = m.groups.clone();
    groups.sort_by_key(|g| {
        (
            m.history
                .iter()
                .position(|r| r.results.iter().any(|o| g.scripts.contains(&o.script)))
                .unwrap_or(usize::MAX),
            g.name.clone(),
        )
    });
    if !groups.is_empty() {
        heading(&b, "Grupos recentes");
    }
    for g in groups.into_iter().take(3) {
        let c = card(&b);
        label(
            &c,
            &format!("{} · {}", g.name, count_label(g.scripts.len(), "script")),
        );
        button(
            &c,
            "Revisar instalação",
            cb!(u=>review::plan(&u,g.scripts.clone())),
        );
    }
    button(&b, "Organizar grupos", cb!(u=>u.go(2)));
    heading(&b, "Última execução");
    if let Some(r) = m.history.first().cloned() {
        label(&b, status(r.status));
        button(&b, "Ver detalhes", cb!(u=>review::result(&u,r.clone())));
    } else {
        label(&b, "Nenhuma instalação iniciada.");
    }
    button(&b, "Consultar histórico", cb!(u=>u.go(4)));
}
pub fn name(u: &Ui, p: Option<Profile>) {
    let b = u.context_form(
        if p.is_some() {
            "Renomear perfil"
        } else {
            "Criar perfil"
        },
        "Use um nome único neste computador.",
    );
    let e = entry(&b, "Nome do perfil", p.as_ref().map_or("", |p| &p.name));
    e.grab_focus();
    b.identify_entry(&e);
    let commands = row();
    button(&commands, "Cancelar", cb!(u=>u.back()));
    let save = primary(
        &commands,
        if p.is_some() { "Renomear" } else { "Criar" },
        cb!(u=>{
            let n=e.text().to_string();
            let id=p.as_ref().map(|p|p.id);
            u.update(move|a|match id{Some(id)=>a.apply(id,a.open(id)?.generation,Change::Rename(n)),None=>a.create(&n)},|u|u.reset(0));
        }),
    );
    wrap_actions(b.actions(), &commands);
    u.watch(&save);
}
pub fn profiles(u: &Ui) {
    let b = u.page(
        "Perfis e arquivos",
        "A cópia é manual. Alterações futuras não são sincronizadas.",
    );
    let m = u.data();
    heading(&b, "Perfil ativo");
    let active = card(&b);
    heading(&active, &format!("{} · Ativo", m.profile.name));
    let controls = row();
    let profile = &m.profile;
    Command::Rename.bind(button(
        &controls,
        "Renomear",
        cb!(u,profile=>name(&u,Some(profile.clone()))),
    ));
    let side = u.details(&controls, "Detalhes do perfil");
    wrap_actions(&active, &controls);
    actions(b.actions(), |r| {
        Command::New.bind(primary(r, "Criar perfil", cb!(u=>name(&u,None))));
        button(r, "Importar", cb!(u=>import(&u)));
        button(r, "Exportar perfil ativo", cb!(u=>export(&u)));
    });
    button(&b, "Minha máquina", cb!(u=>machine::show(&u)));
    side.identify(&m.profile.name);
    label(
        &side,
        &format!(
            "{} · {} · {}",
            count_label(m.scripts.len(), "script"),
            count_label(m.groups.len(), "grupo"),
            count_label(m.agents.len(), "agente")
        ),
    );
    label(&side, &host(&m.host));
    label(
        &side,
        &format!(
            "Caixa preferida · {}",
            m.context.preferred_box.as_deref().unwrap_or("Nenhuma")
        ),
    );
    label(
        &side,
        "Viajam preferências, agentes, grupos e scripts ativos com versões. Contexto, caixa, arquivados, resultados e logs ficam aqui.",
    );
    u.task(
        |a| a.profiles(),
        move |u, profiles| {
            if profiles.len() > 1 {
                heading(&b, "Outros perfis");
            }
            for p in profiles.into_iter().filter(|p| p.id != u.data().profile.id) {
                let c = card(&b);
                heading(&c, &p.name);
                actions(&c, |r| {
                    button(
                        r,
                        "Abrir",
                        cb!(u=>u.update(move|a|a.open(p.id),|u|u.reset(0))),
                    );
                    Command::Rename.bind(button(r, "Renomear", cb!(u=>name(&u,Some(p.clone())))));
                });
            }
        },
    )
}
fn choose(u: &Ui, b: &Panel, save: bool) -> Entry {
    let path = entry(
        b,
        if save {
            "Destino da cópia"
        } else {
            "Arquivo do perfil"
        },
        "",
    );
    let s = if save {
        "Escolher destino"
    } else {
        "Escolher arquivo"
    };
    button(
        b,
        s,
        cb!(u,path=>{
        let chooser=gtk::FileChooserNative::new(Some(s),Some(&u.win),if save{FileChooserAction::Save}else{FileChooserAction::Open},Some("Selecionar"),Some("Cancelar"));
        if save{chooser.set_current_name("perfil.installapps.json")}
        let e=path.clone();
        chooser.connect_response(move|c,r|{if r==gtk::ResponseType::Accept&&let Some(p)=c.file().and_then(|f|f.path()){e.set_text(&p.to_string_lossy())}});
        chooser.show();
        }),
    );
    path
}
fn export(u: &Ui) {
    let b=u.context_form("Exportar perfil ativo","A cópia não é criptografada. Revise segredos em texto livre e Bash. Use um novo nome .installapps.json.");
    let m = u.data();
    b.identify(&m.profile.name);
    label(
        &b,
        &format!(
            "{} · {} · {}. Versões ativas e preferências incluídas. Contexto local, caixas, histórico e logs ficam aqui.",
            count_label(m.scripts.len(), "script"),
            count_label(m.groups.len(), "grupo"),
            count_label(m.agents.len(), "agente")
        ),
    );
    let path = choose(u, &b, true);
    path.grab_focus();
    let commands = row();
    button(&commands, "Cancelar", cb!(u=>u.back()));
    let id = u.data().profile.id;
    primary(
        &commands,
        "Salvar cópia",
        cb!(u=>{
        let p=PathBuf::from(path.text().as_str());
        u.task(move|a|{a.export(id,&p)?;Ok(p)},|u,p|{u.pop();u.say(&format!("Cópia salva em {}",p.display()))})
        }),
    );
    wrap_actions(b.actions(), &commands);
}
fn import(u: &Ui) {
    let b = u.context_form(
        "Importar perfil",
        "Escolha um arquivo .installapps.json. A cópia terá novas identidades e exigirá revisão.",
    );
    let path = choose(u, &b, false);
    path.grab_focus();
    let details = col();
    let commands = row();
    button(&commands, "Cancelar", cb!(u=>u.back()));
    let confirm = col();
    let preview = button(
        &commands,
        "Conferir arquivo",
        cb!(u,path,details,confirm=>{
        clear(&details);
        clear(&confirm);
        let confirm=confirm.clone();
        let p=PathBuf::from(path.text().as_str());
        let out=details.clone();let current=path.clone();
        u.task(move|a|Ok((a.preview(&p)?,p,a.profiles()?)),move|u,(v,p,profiles)|{
        if current.text().as_str()!=p.to_string_lossy(){return}
        label(&out,&format!("{} · {} · {} · {}\nSHA-256 {}\n{}",v.name,count_label(v.scripts,"script"),count_label(v.groups,"grupo"),count_label(v.agents,"agente"),v.sha256,v.warnings.join("\n")));
        let mut i=1;
        let n=loop{let n=format!("{} (cópia {i})",v.name.chars().take(65).collect::<String>());if !profiles.iter().any(|p|p.name.to_lowercase()==n.to_lowercase()){break n}i+=1};
        let name=entry(&out,"Nome da cópia",&n);
        primary(&confirm,"Importar como novo perfil",cb!(u=>{
        let n=name.text().to_string();let p=p.clone();let h=v.sha256.clone();
        u.update(move|a|a.import(&p,&h,&n), imported)
        }));
        });
        }),
    );
    path.connect_changed({
        let out = details.clone();
        let confirm = confirm.clone();
        move |_| {
            clear(&out);
            clear(&confirm);
        }
    });
    path.connect_activate(move |_| preview.emit_clicked());
    b.append(&details);
    wrap_actions(b.actions(), &commands);
    b.actions().append(&confirm);
}
fn imported(u: &Ui) {
    u.reset(0);
    u.say("Cópia criada. Revise os scripts e escolha o destino local.");
    let data = u.data();
    let profile = data.profile.id;
    let generation = data.snap.generation;
    let revisions: Vec<_> = data.scripts.iter().map(|s| (s.id, s.head.id)).collect();
    u.task(
        move |api| {
            Ok(revisions.into_iter().find_map(|(script, revision)| {
                api.capabilities(profile, script, revision)
                    .ok()
                    .filter(lifecycle::pending)
                    .map(|_| script)
            }))
        },
        move |u, pending| {
            if u.data().snap.generation != generation {
                return;
            }
            if let Some(script) = pending {
                u.reset_to(1, Some(script));
                if let Some(opener) = find(u.body.upcast_ref(), &format!("script-details-{script}"))
                    .and_downcast::<Button>()
                {
                    opener.emit_clicked();
                }
                u.say("Cópia criada. Há capacidades aguardando conferência local.");
            }
        },
    );
}
pub fn agents(u: &Ui) {
    let b = u.page(
        "Agentes",
        "No modo manual, copie a solicitação e cole a resposta. O Ollama é opcional.",
    );
    Command::New.bind(primary(&b.header, "Novo agente", cb!(u=>agent(&u,None))));
    let m = u.data();
    for a in m.agents.clone() {
        let c = card(&b);
        heading(
            &c,
            &format!(
                "{} · {}{} · {}",
                a.name,
                provider(&a),
                if m.settings.default_agent == Some(a.id) {
                    " · Padrão"
                } else {
                    ""
                },
                count_label(
                    m.scripts.iter().filter(|s| s.agent == Some(a.id)).count(),
                    "script"
                )
            ),
        );
        Command::Rename.bind(button(
            &c,
            "Editar agente",
            cb!(u=>agent(&u,Some(a.clone()))),
        ));
    }
    let side = u.details(&b, "Instruções do perfil");
    let state = label(&side, "");
    let content = area(&side, "Pré-prompt", &m.settings.preamble, false);
    let ui = u.clone();
    side.connect_map(move |_| {
        let m = ui.data();
        state.set_text(if m.settings.use_preamble {
            "Pré-prompt ativado"
        } else {
            "Pré-prompt desativado"
        });
        content.buffer().set_text(&m.settings.preamble);
    });
    button(
        &side,
        "Configurar pré-prompt",
        cb!(u=>{ preferences(&u); u.open_details(0) }),
    );
}
fn finish_agent(u: &Ui) {
    u.pop();
    if u.frames
        .borrow()
        .last()
        .is_some_and(|f| f.title == "Agentes")
    {
        if u.frames.borrow().len() == 1 {
            u.reset(3);
        } else {
            u.pop();
            agents(u);
        }
    }
}
pub fn provider(a: &Agent) -> String {
    match &a.provider {
        Provider::Manual => "Manual".into(),
        Provider::Ollama { model } => format!("Ollama · {model}"),
    }
}
pub fn agent(u: &Ui, a: Option<Agent>) {
    let m = u.data();
    let b = u.context_form(
        if a.is_some() {
            "Editar agente"
        } else {
            "Novo agente"
        },
        "Manual usa cópia e colagem. O Ollama usa somente http://127.0.0.1:11434.",
    );
    let id = a.as_ref().map_or_else(Id::new_v4, |a| a.id);
    let n = entry(&b, "Nome do agente", a.as_ref().map_or("", |a| &a.name));
    n.grab_focus();
    b.identify_entry(&n);
    let model = match a.as_ref().map(|a| &a.provider) {
        Some(Provider::Ollama { model }) => model.as_str(),
        _ => "",
    };
    let kind = choice(
        &b,
        "Tipo",
        &["Manual", "Ollama"],
        usize::from(!model.is_empty()),
    );
    let area = col();
    b.append(&area);
    area.set_visible(kind.selected() == 1);
    let fields = area.clone();
    kind.connect_selected_notify(move |w| fields.set_visible(w.selected() == 1));
    label(&area, "Endereço local · http://127.0.0.1:11434");
    let model = entry(&area, "Modelo", model);
    let get = Rc::new(move || Agent {
        id,
        name: n.text().into(),
        provider: if kind.selected() == 0 {
            Provider::Manual
        } else {
            Provider::Ollama {
                model: model.text().into(),
            }
        },
    });
    button(
        &area,
        "Testar conexão",
        cb!(u,get=>{let a=get();u.task(move|api|api.probe(&a),|u,_|u.say("Modelo disponível."))}),
    );
    let default = check(
        &b,
        "Definir como padrão",
        m.settings.default_agent == Some(id),
    );
    let save = primary(
        b.actions(),
        "Salvar agente",
        cb!(u=>{
        let a=get();let id=m.profile.id;let g=m.snap.generation;let make=default.is_active();
        u.update(move|api|{
        let aid=a.id;
        let s=api.apply(id,g,Change::PutAgent(a))?;
        let mut prefs=s.data.settings.clone();
        if make{prefs.default_agent=Some(aid)}else if prefs.default_agent==Some(aid){prefs.default_agent=None}
        if prefs==s.data.settings{Ok(s)}else{api.apply(id,s.generation,Change::Preferences(prefs))}
        },|u|{finish_agent(u);u.say("Agente salvo.")})
        }),
    );
    if let Some(a) = a {
        let count = u
            .data()
            .scripts
            .iter()
            .filter(|s| s.agent == Some(a.id))
            .count();
        button(
            &b,
            "Excluir agente",
            cb!(u=>u.confirm(&format!("Excluir {} remove o padrão e {} vínculos. Versões permanecem.",a.name,count),"Excluir",cb!(u=>u.change(Change::RemoveAgent(id),finish_agent)))),
        );
    }
    u.watch(&save);
}
pub fn agents_list(b: &Panel, m: &Model, current: Option<Id>) -> gtk::DropDown {
    let mut list = vec!["Sem agente"];
    list.extend(m.agents.iter().map(|a| a.name.as_str()));
    let w = choice(
        b,
        "Agente",
        &list,
        m.agents
            .iter()
            .position(|a| Some(a.id) == current)
            .map_or(0, |i| i + 1),
    );
    w.set_widget_name("agent-selection");
    w
}
pub fn selected(m: &Model, w: &gtk::DropDown) -> Option<Agent> {
    m.agents
        .get((w.selected() as usize).wrapping_sub(1))
        .cloned()
}
pub(super) fn restore_preamble(u: &Ui, panel: &Panel, p: &gtk::TextView) {
    button(
        panel,
        "Restaurar texto original",
        cb!(u,p=>{
            let standard = request_style::MODEL.trim_end();
            let current = text(&p);
            if current == standard {
                u.say("O pré-prompt já usa o texto padrão desta versão.");
                return;
            }
            let (dialog, panel) = u.dialog("Revisar atualização do pré-prompt");
            label(&panel, "Confira o texto atual e o padrão desta versão. O texto atual só será substituído neste formulário após confirmar.");
            area(&panel, "Texto atual do pré-prompt", &current, false);
            area(&panel, "Texto padrão desta versão", standard, false);
            dialog_actions(&dialog, &panel, "Cancelar", |actions| {
                primary(actions, "Usar texto padrão", cb!(dialog,p=>{
                    p.buffer().set_text(standard);
                    dialog.close();
                    p.grab_focus();
                }));
            });
            dialog.present();
        }),
    );
}
pub fn preferences(u: &Ui) {
    let m = u.data();
    let s = &m.settings;
    let b = u.page(
        "Preferências",
        "Estas escolhas valem para novos planos e solicitações.",
    );
    let nested = u.frames.borrow().len() > 1;
    let finish = move |u: &Ui| {
        if nested { u.pop() } else { u.reset(6) }
    };
    heading(&b, "Aparência");
    let preview = theme_choices(&b, &u.css, s.theme);
    heading(&b, "Assistência de IA");
    attribute(
        &b,
        "Nível técnico",
        machine::experience(m.context.experience),
    );
    label(
        &b,
        "Indica sua familiaridade e é compartilhado somente quando selecionado para o pedido.",
    );
    button(&b, "Editar em Minha máquina", cb!(u=>machine::show(&u)));
    attribute(&b, "Nível da resposta", "Resumida, Guiada ou Técnica");
    label(
        &b,
        "Escolha temporária e independente em cada pedido. Avisos essenciais aparecem em qualquer nível.",
    );
    let categories = row();
    let side = u.details(&categories, "Personalizar pré-prompt");
    let a = agents_list(&side, &m, s.default_agent);
    let on = check(&side, "Usar pré-prompt por padrão", s.use_preamble);
    let notice = label(&side, "Não será enviado");
    notice.set_visible(!s.use_preamble);
    on.connect_toggled(move |w| notice.set_visible(!w.is_active()));
    let p = area(&side, "Texto do pré-prompt", &s.preamble, true);
    restore_preamble(u, &side, &p);
    let execution = u.details(&categories, "Limites de execução");
    label(
        &execution,
        "Cada script tem seu próprio prazo. Use de 10 a 7200 segundos.",
    );
    let shortcuts = u.details(&categories, "Atalhos");
    label(&shortcuts, shortcuts::GUIDE);
    let privacy = u.details(&categories, "Privacidade");
    label(&privacy, machine::NOTICE);
    label(
        &privacy,
        "O arquivo de perfil não inclui os dados da máquina nem os logs. Confira segredos nos textos livres antes de exportar.",
    );
    let about = u.details(&categories, "Sobre e atualizações");
    label(
        &about,
        &format!(
            "InstallApps {} · {} · {} · licença MIT",
            crate::build_info::VERSION,
            std::env::consts::ARCH,
            crate::build_info::FORMAT,
        ),
    );
    label(
        &about,
        &format!("Compilação {}", crate::build_info::identifier()),
    );
    let links = row();
    links.append(&gtk::LinkButton::with_label(
        crate::build_info::REPOSITORY,
        "Projeto no GitHub",
    ));
    links.append(&gtk::LinkButton::with_label(
        &format!("{}/releases", crate::build_info::REPOSITORY),
        "Consultar versões e alterações",
    ));
    wrap_actions(&about, &links);
    button(
        &about,
        "Ver diagnóstico",
        cb!(u=>{
            let (dialog, panel) = u.dialog("Diagnóstico do InstallApps");
            area(&panel, "Instalação e compilação", &crate::build_info::diagnosis(false), false);
            dialog_actions(&dialog, &panel, "Fechar", |actions| {
                button(actions, "Copiar diagnóstico sanitizado", cb!(u,dialog=>{
                    dialog.clipboard().set_text(&crate::build_info::diagnosis(true));
                    u.say("Diagnóstico sanitizado copiado.");
                }));
            });
            dialog.present();
        }),
    );
    wrap_actions(&b, &categories);
    let secs = entry(
        &execution,
        "Tempo máximo por script em segundos",
        &s.timeout_secs.to_string(),
    );
    for panel in [&execution, &privacy] {
        button(
            panel,
            "Minha máquina e destino padrão",
            cb!(u=>machine::show(&u)),
        );
    }
    let commands = row();
    button(
        &commands,
        "Cancelar alterações",
        cb!(u=>{
            theme(&u.css,u.data().settings.theme);
            finish(&u);
        }),
    );
    let save = primary(
        &commands,
        "Salvar preferências",
        cb!(u=>{
        let timeout_secs=secs.text().parse().unwrap_or(0);
        if !(10..=7200).contains(&timeout_secs) {
            u.open_details(1);
            secs.grab_focus();
            u.say("Informe um tempo de 10 a 7200 segundos.");
            return;
        }
        let settings=Settings{theme:preview.get(),default_agent:selected(&u.data(),&a).map(|a|a.id),use_preamble:on.is_active(),preamble:text(&p),timeout_secs};
        u.change(Change::Preferences(settings),move|u|{finish(u);u.say("Preferências salvas.")})
        }),
    );
    wrap_actions(b.actions(), &commands);
    u.watch(&save);
}
