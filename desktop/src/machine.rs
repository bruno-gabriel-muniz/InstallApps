use super::*;
pub const NOTICE: &str = "O InstallApps usa estes dados neste computador e não os envia a serviços de armazenamento externo. Detectar não envia nada à IA. Você escolhe o que salvar e o que incluir em cada pedido. Ao copiar e colar em outro serviço, os dados passam a seguir as regras dele.";
const FIELDS: [(Field, &str, &str); 12] = [
    (Field::Os, "Distribuição", "os-release"),
    (Field::Version, "Versão", "os-release"),
    (Field::Arch, "Arquitetura", "plataforma"),
    (Field::Cpu, "Família de CPU", "/proc/cpuinfo"),
    (Field::Ram, "Memória", "/proc/meminfo"),
    (Field::Gpu, "GPU", "DRM em /sys"),
    (Field::FreeSpace, "Espaço disponível", "volume pessoal"),
    (Field::Desktop, "Ambiente gráfico", "XDG_CURRENT_DESKTOP"),
    (Field::Managers, "Gerenciadores", "PATH restrito"),
    (Field::Immutable, "Sistema imutável", "OSTree e sistema"),
    (
        Field::Container,
        "Ambiente em contêiner",
        "marcadores locais",
    ),
    (
        Field::Distrobox,
        "Disponibilidade de Distrobox",
        "PATH restrito",
    ),
];
const LEVELS: [&str; 4] = ["Iniciante", "Intermediário", "Avançado", "Não informar"];
#[derive(Clone)]
struct Input {
    origin: gtk::Label,
    field: Field,
    e: Entry,
    stamp: Rc<Cell<Option<i64>>>,
}
/// Uma consulta repetida ou troca de destino substitui a anterior, inclusive A → B → A.
#[derive(Clone, Default)]
struct Requests(Rc<Cell<u64>>);

impl Requests {
    fn next(&self) -> impl Fn() -> bool + use<> {
        let ticket = self.0.get() + 1;
        self.0.set(ticket);
        let current = self.0.clone();
        move || current.get() == ticket
    }
}

#[test]
fn latest_destination_wins_even_after_switching_back() {
    let requests = Requests::default();
    let direct = requests.next();
    let container = requests.clone().next();
    let retry = requests.next();
    assert!(!direct() && !container() && retry());
}

#[derive(Clone)]
pub(super) struct Probe {
    requests: Requests,
    label: gtk::Label,
}
impl Probe {
    pub(super) fn new(label: &gtk::Label) -> Self {
        Self {
            requests: Requests::default(),
            label: label.clone(),
        }
    }
    pub(super) fn reset(&self, text: &str) {
        let _ = self.requests.next();
        self.label.set_text(text);
    }
    pub(super) fn verify(
        &self,
        u: &Ui,
        dest: Destination,
        selected: Option<BoxInfo>,
        done: impl FnOnce(&Ui, ExecutionSite) + 'static,
    ) {
        let id = u.data().profile.id;
        self.label.set_text("Verificando ambiente…");
        let current = self.requests.next();
        let probe = self.clone();
        u.task(
            move |api| {
                let resolve = || {
                    let item = match (dest, selected) {
                        (Destination::Distrobox, None) => {
                            let name = api.context(id)?.preferred_box.ok_or_else(|| Failure {
                                kind: Kind::Missing,
                                message: "Escolha uma caixa em Minha máquina.".into(),
                            })?;
                            Some(
                                api.boxes()?
                                    .into_iter()
                                    .find(|b| b.name == name)
                                    .ok_or_else(|| Failure {
                                        kind: Kind::Missing,
                                        message:
                                            "Caixa ausente. Atualize a seleção em Minha máquina."
                                                .into(),
                                    })?,
                            )
                        }
                        (_, item) => item,
                    };
                    api.resolve(id, dest, item.as_ref())
                };
                Ok(resolve())
            },
            move |u, result| {
                if !current() {
                    return;
                }
                match result {
                    Ok(site) => done(u, site),
                    Err(e) => {
                        probe
                            .label
                            .set_text(&format!("Verificação indisponível · {}", e.message));
                        u.error(e);
                    }
                }
            },
        );
    }
}
fn search_boxes(u: &Ui, boxes: &Panel, preferred: &Entry, probe: &Probe) {
    clear(boxes);
    probe.label.set_text("Buscando caixas…");
    let current = probe.requests.next();
    let (out, e, probe) = (boxes.clone(), preferred.clone(), probe.clone());
    u.task(
        |a| Ok(a.boxes()),
        move |u, list| {
            if !current() {
                return;
            }
            let list = match list {
                Ok(v) => v,
                Err(err) => {
                    probe.reset("Consulta indisponível.");
                    u.error(err);
                    return;
                }
            };
            probe.reset(if list.is_empty() {
                "Nenhuma caixa encontrada."
            } else if !e.text().is_empty() {
                "Caixa preferida ausente. Escolha outra caixa."
            } else {
                "Selecione uma caixa para verificar o ambiente interno."
            });
            for item in list {
                if item.name == e.text().as_str() {
                    verify_box(u, &probe, &item);
                }
                let state = if item.running { "Ativa" } else { "Parada" };
                button(
                    &out,
                    &format!("{} · {state}", item.name),
                    cb!(u,e,probe=>{
                        e.set_text(&item.name);
                        verify_box(&u,&probe,&item);
                    }),
                );
            }
        },
    )
}

fn verify_box(u: &Ui, probe: &Probe, item: &BoxInfo) {
    let label = probe.label.clone();
    let name = item.name.clone();
    probe.verify(
        u,
        Destination::Distrobox,
        Some(item.clone()),
        move |_, site| {
            label.set_text(&format!(
                "Interior verificado de {name} · {}",
                host(&site.system)
            ));
        },
    );
}
pub fn show(u: &Ui) {
    let m = u.data();
    let id = m.profile.id;
    let g = m.snap.generation;
    let ctx = &m.context;
    let b = u.page("Minha máquina", NOTICE);
    label(
        &b,
        "Preencher manualmente · Detectar só o que eu escolher · Pular. Deixe em branco se não souber. Respostas e scripts podem repetir dados.",
    );
    button(&b, "Pular", cb!(u=>u.back()));
    let detect = compact("Detectar neste computador");
    b.append(&detect);
    let system = u.details(&b, "Computador e sistema");
    let mut inputs = vec![];
    for (field, title, _) in FIELDS {
        let fact = ctx.facts.iter().find(|f| f.field == field);
        let c = col();
        system.append(&c);
        let e = entry(&c, title, fact.map_or("", |f| &f.value));
        e.set_placeholder_text(Some("Não sei"));
        let stamp = Rc::new(Cell::new(fact.and_then(|f| f.detected_utc)));
        let origin = label(
            &c,
            &stamp.get().map_or_else(
                || "Manual ou desconhecido".into(),
                |t| format!("Detectado em {}", time(t)),
            ),
        );
        let ts = stamp.clone();
        let manual = origin.clone();
        e.connect_changed(move |_| {
            ts.set(None);
            manual.set_text("Manual")
        });
        button(&c, "Limpar", cb!(e=>e.set_text("")));
        inputs.push(Input {
            field,
            e,
            stamp,
            origin,
        });
    }
    detect.connect_clicked({
        let f = cb!(u,inputs=>collect(&u,inputs.clone()));
        move |_| f()
    });
    heading(&b, "Como prefere instalar?");
    let level = choice(&b, "Nível técnico", &LEVELS, ctx.experience as usize);
    let pref = entry(&b, "Preferências e restrições", &ctx.preferences);
    label(
        &b,
        "Evite segredos. Exemplo: Uso Bazzite, prefiro evitar mudanças no sistema e preciso de atalhos no menu.",
    );
    let strategy = choice(
        &b,
        "Destino padrão",
        &[
            "Preferir Distrobox quando viável",
            "Ambiente atual",
            "Perguntar sempre",
        ],
        ctx.strategy as usize,
    );
    let preferred = entry(
        &b,
        "Caixa preferida",
        ctx.preferred_box.as_deref().unwrap_or(""),
    );
    label(
        &b,
        "Nome manual não verifica o runtime. Inicie antes uma caixa Podman rootless. Não use dentro de outro contêiner.",
    );
    label(&b, &format!("Sistema do InstallApps · {}", host(&m.host)));
    let state = label(&b, "Interior da caixa ainda não verificado.");
    let probe = Probe::new(&state);
    let reset = probe.clone();
    preferred.connect_changed(move |_| reset.reset("Interior da caixa ainda não verificado."));
    let boxes = col();
    for name in ["Buscar caixas locais", "Verificar novamente"] {
        let refresh = button(
            &b,
            name,
            cb!(u,boxes,preferred,probe=>search_boxes(&u,&boxes,&preferred,&probe)),
        );
        if name == "Verificar novamente" {
            Command::Refresh.bind(refresh);
        }
    }
    b.append(&boxes);
    heading(&b, "Dados locais");
    label(
        &b,
        "Os campos preenchidos ficam neste perfil, fora da cópia. Apagar não remove informações já compartilhadas ou incorporadas em textos.",
    );
    button(
        &b,
        "Apagar contexto local",
        cb!(u=>u.confirm("Apagar os dados deste computador? Os scripts permanecem.","Apagar",cb!(u=>u.update(move|a|a.save_context(id,g,None),|u|{u.context_changed();u.say("Contexto apagado.")})))),
    );
    button(&b, "Cancelar", cb!(u=>u.back()));
    let save = primary(
        &b,
        "Salvar neste computador",
        cb!(u=>{
        let c=LocalContext{facts:inputs.iter().filter(|v|!v.e.text().is_empty()).map(|v|Fact{field:v.field,value:v.e.text().into(),detected_utc:v.stamp.get()}).collect(),
        experience:[Experience::Beginner,Experience::Intermediate,Experience::Advanced,Experience::Unspecified][level.selected() as usize],
        preferences:pref.text().into(),strategy:[Strategy::PreferDistrobox,Strategy::Direct,Strategy::Ask][strategy.selected() as usize],
        preferred_box:(!preferred.text().is_empty()).then(||preferred.text().into())};
        u.update(move|a|a.save_context(id,g,Some(c)),|u|{u.context_changed();u.say("Dados locais salvos. Escolha separadamente o que incluir no pedido.")})
        }),
    );
    u.watch(&save);
}
fn collect(u: &Ui, inputs: Vec<Input>) {
    let (d, b) = u.dialog("Detectar dados");
    label(&b, NOTICE);
    label(
        &b,
        "Selecione o que consultar para adaptar a orientação. Nada será salvo agora.",
    );
    let mut marks = vec![];
    for (field, title, source) in FIELDS {
        marks.push((field, check(&b, &format!("{title} · {source}"), false)))
    }
    button(&b, "Cancelar", cb!(d=>d.close()));
    primary(
        &b,
        "Detectar seleção",
        cb!(u,d=>{
        let fields:Vec<_>=marks.iter().filter(|(_,w)|w.is_active()).map(|(f,_)|*f).collect();
        let inputs=inputs.clone();d.close();
        u.task(move|a|Ok((a.collect(&fields)?,fields)),move|u,(facts,fields)|{
        let (d,b)=u.dialog("Prévia da detecção");let mut values=vec![];
        for f in fields{
        let input=inputs.iter().find(|i|i.field==f).unwrap().clone();
        let title=FIELDS.iter().find(|v|v.0==f).unwrap().1;
        if let Some(v)=facts.iter().find(|v|v.field==f){
        let w=check(&b,&format!("{title} · anterior: {}",input.e.text()),false);
        let e=entry(&b,"Valor detectado",&v.value);values.push((input,w,e,v.clone()))
        }else{label(&b,&format!("{title} · indisponível. Preencha manualmente."));}
        }
        button(&b,"Cancelar",cb!(d=>d.close()));
        primary(&b,"Usar selecionados no formulário",cb!(d,u=>{
        for (i,w,e,v) in &values{if w.is_active(){i.e.set_text(&e.text());if e.text()==v.value{i.stamp.set(v.detected_utc);if let Some(t)=v.detected_utc{i.origin.set_text(&format!("Detectado em {}",time(t)))}}}}
        d.close();
        if !u.context_panel.is_visible(){u.toggle_details();}
        }));d.present()
        })
        }),
    );
    d.present()
}
pub(super) fn share(
    u: &Ui,
    mut request: Request,
    dest: Destination,
    values: Rc<RefCell<Vec<Fact>>>,
    done: impl Fn(&Ui, Prompt) + 'static,
) {
    let b = u.page(
        "2 de 4 · Compartilhamento",
        "Escolha o que incluir só neste pedido. Nada será coletado ou enviado nesta etapa.",
    );
    let side = u.split(&b, "Resumo da seleção");
    heading(
        &side,
        &format!(
            "{} · {}",
            request.agent.name,
            profiles::provider(&request.agent)
        ),
    );
    label(&side, NOTICE);
    label(
        &side,
        "O histórico da área de transferência pode guardar a cópia.",
    )
    .add_css_class("warning");
    let summary = label(&side, "Nenhum campo selecionado");
    let controls = row();
    let fields = col();
    let ctx = &u.data().context;
    let mut facts = ctx.facts.clone();
    for (field, value) in [
        (
            Field::Experience,
            if ctx.experience == Experience::Unspecified {
                ""
            } else {
                LEVELS[ctx.experience as usize]
            },
        ),
        (Field::Preferences, &ctx.preferences),
        (Field::Destination, target(dest)),
    ] {
        if !value.is_empty() {
            facts.push(Fact {
                field,
                value: value.into(),
                detected_utc: None,
            })
        }
    }
    facts.retain(|f| !f.value.trim().is_empty());
    let mut marks = vec![];
    if request.preamble.is_none() {
        values.borrow_mut().clear();
        label(
            &b,
            "Pré-prompt desligado. O pedido seguirá sem dados da máquina.",
        );
    } else {
        for (field, name, _) in FIELDS.into_iter().chain([
            (Field::Experience, "Nível", ""),
            (Field::Preferences, "Preferências", ""),
            (Field::Destination, "Destino", ""),
        ]) {
            if let Some(f) = facts.iter().find(|f| f.field == field).cloned() {
                let active = values.borrow().contains(&f);
                let w = check(&fields, &format!("{name} · {}", f.value), active);
                let state = values.clone();
                let output = summary.clone();
                w.connect_toggled(move |w| {
                    let mut chosen = state.borrow_mut();
                    chosen.retain(|v| v.field != field);
                    if w.is_active() {
                        chosen.push(f.clone())
                    }
                    summarize(&output, &chosen);
                });
                marks.push(w);
            } else {
                label(&fields, &format!("{name} · indisponível")).add_css_class("muted");
            }
        }
        bulk(&controls, &marks);
        wrap_actions(&b, &controls);
    }
    summarize(&summary, &values.borrow());
    b.append(&fields);
    request.context.clear();
    let done = Rc::new(done);
    let advance = cb!(u,values=>{
        let mut r=request.clone();
        r.context=values.borrow().clone();
        let next=done.clone();
        u.task(move|api|api.compose(&r),move|u,p|next(u,p));
    });
    let actions = row();
    primary(&actions, "Conferir solicitação", advance.clone());
    button(&actions, "Continuar sem dados", move || {
        for w in &marks {
            w.set_active(false)
        }
        advance();
    });
    let actions = wrap_actions(&b, &actions);
    b.reorder_child_after(&actions, fields.prev_sibling().as_ref());
}
fn summarize(label: &gtk::Label, chosen: &[Fact]) {
    let mut lines = vec![count_label(chosen.len(), "campo")];
    for f in chosen {
        let name = FIELDS.iter().find(|item| item.0 == f.field).map_or(
            match f.field {
                Field::Experience => "Nível",
                Field::Preferences => "Preferências",
                _ => "Destino",
            },
            |item| item.1,
        );
        lines.push(format!("{name} · {}", f.value));
    }
    label.set_text(&lines.join("\n"));
}
fn bulk(parent: &Panel, marks: &[gtk::CheckButton]) {
    for (name, active) in [("Selecionar tudo", true), ("Desmarcar tudo", false)] {
        let marks = marks.to_vec();
        button(parent, name, move || {
            for w in &marks {
                if w.is_sensitive() {
                    w.set_active(active)
                }
            }
        });
    }
}
