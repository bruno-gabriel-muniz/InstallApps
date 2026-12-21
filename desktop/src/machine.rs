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
pub(super) fn experience(level: Experience) -> &'static str {
    LEVELS[level as usize]
}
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
        draft: (Id, BoxSelection),
        done: impl FnOnce(&Ui, ExecutionSite) + 'static,
    ) {
        let id = u.data().profile.id;
        self.label.set_text("Verificando ambiente…");
        let current = self.requests.next();
        let probe = self.clone();
        u.task(
            move |api| Ok(api.resolve_draft(id, draft.0, dest, &draft.1)),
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
                        u.open_details(1);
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
    let id = u.data().profile.id;
    let item = item.clone();
    let current = probe.requests.next();
    label.set_text("Verificando caixa e ferramentas…");
    u.task(
        move |api| {
            Ok((|| {
                let site = api.resolve(id, Destination::Distrobox, Some(&item))?;
                let facts = api.collect_site(id, &site, &[Field::SiteTools])?;
                Ok((site, facts))
            })())
        },
        move |u, result| {
            if !current() {
                return;
            }
            match result {
                Ok((site, facts)) => label.set_text(&format!(
                    "Interior verificado de {name} · {}\n{}\nConsulta local em {}",
                    host(&site.system),
                    facts[0].value,
                    time(glib::real_time() / 1_000_000)
                )),
                Err(e) => {
                    label.set_text("Caixa pendente de verificação.");
                    u.error(e)
                }
            }
        },
    );
}
pub fn show(u: &Ui) {
    form(u, None)
}
pub fn from_editor(u: &Ui, dest: &gtk::DropDown) {
    form(u, Some(dest.clone()))
}
fn form(u: &Ui, editor: Option<gtk::DropDown>) {
    let m = u.data();
    let id = m.profile.id;
    let g = m.snap.generation;
    let ctx = &m.context;
    let b = u.page(
        "Minha máquina",
        "Os dados deste perfil ficam neste computador. Detectar não envia nada à IA.",
    );
    heading(&b, "Ambiente do InstallApps");
    let current = card(&b);
    label(&current, &host(&m.host));
    let commands = row();
    let detect = compact("Detectar neste computador");
    commands.append(&detect);
    let system = u.details(&commands, "Computador e sistema");
    wrap_actions(&b, &commands);
    label(
        &system,
        "Preencha manualmente ou use a detecção seletiva. Deixe em branco se não souber.",
    );
    let choices = col();
    system.append(&choices);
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
    let level = choice(&b, "Nível técnico", &LEVELS, ctx.experience as usize);
    heading(&choices, "Como prefere instalar?");
    let pref = entry(&choices, "Preferências e restrições", &ctx.preferences);
    label(
        &choices,
        "Evite segredos. Exemplo: Uso Bazzite, prefiro evitar mudanças no sistema e preciso de atalhos no menu.",
    );
    let strategy = choice(
        &choices,
        "Destino padrão",
        &[
            "Preferir Distrobox quando viável",
            "Ambiente atual",
            "Perguntar sempre",
        ],
        ctx.strategy as usize,
    );
    heading(&b, "Distroboxes");
    let preferred = entry(
        &b,
        "Caixa preferida",
        ctx.preferred_box.as_deref().unwrap_or(""),
    );
    label(
        &b,
        "Nome manual não verifica o runtime. Inicie antes uma caixa Podman rootless. Não use dentro de outro contêiner.",
    );
    let target = u.details(&b, "Ambiente de execução");
    heading(&target, "Sistema atual");
    label(&target, &host(&m.host));
    heading(&target, "Caixa do perfil");
    label(
        &target,
        "O Distrobox pode compartilhar sua pasta pessoal. A preferência vale para scripts sem caixa exclusiva.",
    );
    let state = label(&b, "Interior da caixa ainda não verificado.");
    let summary = label(&target, "");
    state
        .bind_property("label", &summary, "label")
        .sync_create()
        .build();
    let apply = editor.map(|dest| {
        (
            dest,
            check(
                &target,
                "Usar Distrobox no rascunho ao salvar a preferência do perfil",
                false,
            ),
        )
    });
    let probe = Probe::new(&state);
    let reset = probe.clone();
    preferred.connect_changed(move |_| reset.reset("Interior da caixa ainda não verificado."));
    let boxes = col();
    let refresh_actions = row();
    for name in ["Buscar caixas locais", "Verificar novamente"] {
        let refresh = button(
            &refresh_actions,
            name,
            cb!(u,boxes,preferred,probe=>search_boxes(&u,&boxes,&preferred,&probe)),
        );
        if name == "Verificar novamente" {
            Command::Refresh.bind(refresh);
        }
    }
    button(
        &refresh_actions,
        "Criar caixa…",
        cb!(u,boxes,preferred,probe=>{
            let (boxes,preferred,probe)=(boxes.clone(),preferred.clone(),probe.clone());
            creation::open(&u,"Atualizar lista",move|u,_|search_boxes(u,&boxes,&preferred,&probe));
        }),
    );
    wrap_actions(&b, &refresh_actions);
    b.append(&boxes);
    heading(&b, "Dados locais");
    label(
        &b,
        "Os campos preenchidos ficam neste perfil, fora da cópia. Apagar não remove informações já compartilhadas ou incorporadas em textos.",
    );
    button(
        &b,
        "Apagar contexto local",
        cb!(u=>u.confirm("Apagar os dados locais, a caixa preferida e todos os vínculos por script? Os scripts permanecem.","Apagar",cb!(u=>u.update(move|a|a.save_context(id,g,None),|u|{u.context_changed();u.say("Contexto apagado.")})))),
    );
    let buttons = row();
    button(&buttons, "Pular", cb!(u=>u.back()));
    let save = primary(
        &buttons,
        "Salvar neste computador",
        cb!(u=>{
        let c=LocalContext{facts:inputs.iter().filter(|v|!v.e.text().is_empty()).map(|v|Fact{field:v.field,value:v.e.text().into(),detected_utc:v.stamp.get()}).collect(),
        experience:[Experience::Beginner,Experience::Intermediate,Experience::Advanced,Experience::Unspecified][level.selected() as usize],
        preferences:pref.text().into(),strategy:[Strategy::PreferDistrobox,Strategy::Direct,Strategy::Ask][strategy.selected() as usize],
        bindings:u.data().context.bindings.clone(),preferred_box:(!preferred.text().is_empty()).then(||preferred.text().into())};
        let dest=apply.as_ref().filter(|(_,toggle)|toggle.is_active()).map(|(dest,_)|dest.clone());
        if dest.is_some() && c.preferred_box.is_none() {
            u.say("Escolha uma caixa do perfil para usar Distrobox.");
            return;
        }
        u.update(move|a|a.save_context(id,g,Some(c)),move |u|{
            u.context_changed();
            if let Some(dest)=dest {dest.set_selected(2)}
            u.say("Dados locais salvos. Escolha separadamente o que incluir no pedido.")
        })
        }),
    );
    wrap_actions(b.actions(), &buttons);
    u.watch(&save);
}
fn collect(u: &Ui, inputs: Vec<Input>) {
    let b=u.page("Detectar neste computador","Escolha as fontes para adaptar as orientações de instalação. A consulta não altera o perfil.");
    b.set_spacing(8);
    let controls = row();
    let list = col();
    list.set_spacing(4);
    let marks: Vec<_> = FIELDS
        .iter()
        .map(|(_, title, source)| check(&list, &format!("{title} · {source}"), false))
        .collect();
    bulk(&controls, &marks, "Desmarcar tudo");
    wrap_actions(&b, &controls);
    b.append(&list);
    let side = u.split(&b, "Prévia da detecção");
    label(&side, NOTICE).add_css_class("notice");
    let results = col();
    let accept = side.actions().clone();
    let status = label(&side, "Marque os campos e use Detectar seleção.");
    side.append(&results);
    let requests = Requests::default();
    for mark in &marks {
        let reset = cb!(requests,results,status,accept=>{
            let _=requests.next();
            clear(&results);
            clear(&accept);
            status.set_text("Seleção alterada. Use Detectar seleção para atualizar a prévia.");
        });
        mark.connect_toggled(move |_| reset());
    }
    actions(b.actions(), |r| {
        button(r, "Cancelar", cb!(u=>u.pop()));
        primary(
            r,
            "Detectar seleção",
            cb!(u=>{
                let fields:Vec<_>=marks.iter().zip(FIELDS).filter(|(w,_)|w.is_active()).map(|(_,item)|item.0).collect();
                if fields.is_empty(){
                    u.say("Marque pelo menos um campo para detectar.");
                    return;
                }
                u.say("");
                clear(&results);
            clear(&accept);
                status.set_text("Consultando os campos selecionados…");
                u.open_details(0);
                let accept=accept.clone();
                let current=requests.next();
                let (out,info,inputs)=(results.clone(),status.clone(),inputs.clone());
                u.task(move|a|Ok((a.collect(&fields),fields)),move|u,(facts,fields)|{
                    if !current(){return}
                    match facts {
                        Ok(facts)=>{
                            info.set_text("Marque os valores que deseja levar ao formulário. Salve em Minha máquina para persistir.");
                            preview(u,&out,&accept,&inputs,&fields,&facts);
                        }
                        Err(e)=>{info.set_text(&e.message);u.error(e);}
                    }
                })
            }),
        );
    });
}
fn preview(u: &Ui, b: &Panel, accept: &Panel, inputs: &[Input], fields: &[Field], facts: &[Fact]) {
    let mut values = vec![];
    for input in inputs.iter().filter(|i| fields.contains(&i.field)) {
        let (_, title, source) = FIELDS.iter().find(|v| v.0 == input.field).unwrap();
        let Some(v) = facts.iter().find(|f| f.field == input.field) else {
            label(
                b,
                &format!("{title} · indisponível em {source}. Preencha manualmente."),
            );
            continue;
        };
        let c = card(b);
        let before = input.e.text();
        let w = check(
            &c,
            &format!(
                "{title} · anterior: {}",
                if before.is_empty() {
                    "sem valor"
                } else {
                    before.as_str()
                }
            ),
            false,
        );
        let e = entry(&c, "Valor detectado", &v.value);
        let date = v
            .detected_utc
            .map_or_else(|| "Data desconhecida".into(), time);
        label(&c, &format!("{source} · {date}")).add_css_class("muted");
        values.push((input.clone(), w, e, v.clone()))
    }
    if values.is_empty() {
        return;
    }
    primary(
        accept,
        "Usar selecionados no formulário",
        cb!(u=>{
            if !values.iter().any(|(_,w,_,_)|w.is_active()){
                u.say("Marque os valores que deseja usar.");
                return;
            }
            for (i,w,e,v) in &values{
                if w.is_active(){
                    i.e.set_text(&e.text());
                    if e.text()==v.value && let Some(t)=v.detected_utc {
                        i.stamp.set(Some(t));
                        i.origin.set_text(&format!("Detectado em {}",time(t)));
                    }
                }
            }
            u.pop();
            u.open_details(0);
        }),
    );
}
const SITE_FIELDS: [(Field, &str); 5] = [
    (Field::SiteOs, "Distribuição do destino"),
    (Field::SiteVersion, "Versão do destino"),
    (Field::SiteArch, "Arquitetura do destino"),
    (Field::SiteManagers, "Gerenciadores do destino"),
    (Field::SiteTools, "Ferramentas do destino"),
];

#[derive(Clone)]
pub(super) struct Sharing {
    pub profile: Id,
    pub script: Id,
    pub dest: Destination,
    pub selection: BoxSelection,
    pub request: Request,
    pub style: request_style::Style,
}
#[derive(Clone)]
pub(super) struct PreviewText {
    pub prompt: Prompt,
    pub source: Sharing,
    site: Option<ExecutionSite>,
    resolved: Vec<Fact>,
}
impl Sharing {
    fn prepare(self, api: &Api) -> Result<PreviewText> {
        let mut request = self.request.clone();
        let mut fields = vec![];
        request.context.retain(|f| {
            if SITE_FIELDS.iter().any(|(k, _)| *k == f.field) {
                fields.push(f.field);
                false
            } else {
                true
            }
        });
        let site = if fields.is_empty() || request.preamble.is_none() {
            None
        } else {
            let site = api.resolve_draft(self.profile, self.script, self.dest, &self.selection)?;
            request
                .context
                .extend(api.collect_site(self.profile, &site, &fields)?);
            Some(site)
        };
        let mut prompt = api.compose(&request)?;
        prompt.text = format!("{}\n\n{}", self.style.instruction(), prompt.text);
        Ok(PreviewText {
            prompt,
            source: self,
            resolved: request.context,
            site,
        })
    }
}
impl PreviewText {
    pub fn recheck(self, api: &Api) -> Result<Prompt> {
        let latest = self.source.prepare(api)?;
        if latest.prompt != self.prompt || latest.site != self.site {
            return Err(Failure {
                kind: Kind::Conflict,
                message: "O ambiente mudou. Volte à seleção e confira a solicitação atualizada."
                    .into(),
            });
        }
        Ok(latest.prompt)
    }
}

pub(super) fn share(
    u: &Ui,
    source: Sharing,
    values: Rc<RefCell<Vec<Fact>>>,
    done: impl Fn(&Ui, PreviewText, String) + 'static,
) {
    let request = &source.request;
    let dest = source.dest;
    let b = u.page(
        "2 de 4 · Compartilhamento",
        "Escolha o que incluir só neste pedido. Ao conferir, o aplicativo consulta apenas os campos do destino que você marcar.",
    );
    b.identify(&request.agent.name);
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
    fields.set_spacing(6);
    let ctx = &u.data().context;
    let mut facts = ctx.facts.clone();
    for (field, value) in [
        (
            Field::Experience,
            if ctx.experience == Experience::Unspecified {
                ""
            } else {
                experience(ctx.experience)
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
    let query = Query::default();
    if request.preamble.is_none() {
        values.borrow_mut().clear();
        label(
            &b,
            "Pré-prompt desligado. O pedido seguirá sem dados da máquina.",
        );
    } else {
        heading(&fields, "Máquina e preferências");
        for (field, name, _) in FIELDS.into_iter().chain([
            (Field::Experience, "Nível técnico", ""),
            (Field::Preferences, "Preferências", ""),
            (Field::Destination, "Destino", ""),
        ]) {
            if let Some(f) = facts.iter().find(|f| f.field == field).cloned() {
                let active = values.borrow().contains(&f);
                let w = check(&fields, &format!("{name} · {}", f.value), active);
                let state = values.clone();
                let output = summary.clone();
                let query = query.clone();
                w.connect_toggled(move |w| {
                    query.cancel();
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
        heading(&fields, "Ambiente de instalação");
        for (field, name) in SITE_FIELDS {
            let w = check(
                &fields,
                name,
                values.borrow().iter().any(|f| f.field == field),
            );
            let state = values.clone();
            let output = summary.clone();
            let query = query.clone();
            w.connect_toggled(move |w| {
                query.cancel();
                let mut chosen = state.borrow_mut();
                chosen.retain(|v| v.field != field);
                if w.is_active() {
                    chosen.push(Fact {
                        field,
                        value: "consultar ao conferir".into(),
                        detected_utc: None,
                    })
                }
                summarize(&output, &chosen);
            });
            marks.push(w);
        }
        bulk(&controls, &marks, "Limpar seleção");
        wrap_actions(&b, &controls);
    }
    summarize(&summary, &values.borrow());
    b.append(&fields);

    let done = Rc::new(done);
    let advance = cb!(u,values,query=>{
        let token = query.start(&u);
        let mut submitted_source = source.clone();
        submitted_source.request.context = values.borrow().clone();
        let next = done.clone();
        let query = query.clone();

        u.task(move |api| Ok(submitted_source.prepare(&api)), move |u, result| {
            if query.finish(&token) {
                match result {
                    Ok(p) => {
                        let caption = description(&p.resolved);
                        next(u, p, caption);
                    }
                    Err(e) => u.error(e),
                }
            }
        });
    });
    let actions = row();
    primary(&actions, "Conferir solicitação", advance.clone());
    button(&actions, "Continuar sem dados", move || {
        for w in &marks {
            w.set_active(false)
        }
        advance();
    });
    wrap_actions(b.actions(), &actions);
}
fn summarize(label: &gtk::Label, chosen: &[Fact]) {
    label.set_text(&description(chosen));
}
fn description(chosen: &[Fact]) -> String {
    let mut lines = vec![count_label(chosen.len(), "campo")];
    for f in chosen {
        let name = FIELDS.iter().find(|item| item.0 == f.field).map_or(
            match f.field {
                Field::Experience => "Nível técnico",
                Field::Preferences => "Preferências",
                _ => SITE_FIELDS
                    .iter()
                    .find(|v| v.0 == f.field)
                    .map_or("Destino", |v| v.1),
            },
            |item| item.1,
        );
        lines.push(format!("{name} · {}", f.value));
    }
    lines.join("\n")
}
fn bulk(parent: &Panel, marks: &[gtk::CheckButton], clear_label: &str) {
    for (name, active) in [("Selecionar tudo", true), (clear_label, false)] {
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
