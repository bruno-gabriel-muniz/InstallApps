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
    let boxes = col();
    for name in ["Buscar caixas locais", "Verificar novamente"] {
        button(
            &b,
            name,
            cb!(u,boxes,preferred=>{
            let out=boxes.clone();let e=preferred.clone();
            u.task(|a|a.boxes(),move|_,list|{
            clear(&out);
            if list.is_empty(){label(&out,"Nenhuma caixa encontrada.");}
            for item in list{
            let entry=e.clone();
            button(&out,&format!("{} · {}",item.name,if item.running{"Ativa"}else{"Parada"}),move||entry.set_text(&item.name));
            }
            })
            }),
        );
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
pub fn share(u: &Ui, a: Agent, dest: Destination, values: Rc<RefCell<Vec<Fact>>>) {
    let (d, b) = u.dialog("Dados para esta solicitação");
    label(
        &b,
        &format!(
            "{} · {}\n{}\nAtenção ao histórico da área de transferência.",
            a.name,
            profiles::provider(&a),
            NOTICE
        ),
    );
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
    let marks: Vec<_> = facts
        .into_iter()
        .map(|f| {
            let name = FIELDS.iter().find(|e| e.0 == f.field).map_or(
                match f.field {
                    Field::Experience => "Nível",
                    Field::Preferences => "Preferências",
                    _ => "Destino",
                },
                |v| v.1,
            );
            let w = check(&b, &format!("{name} · {}", f.value), false);
            (f, w)
        })
        .collect();
    button(
        &b,
        "Continuar sem dados",
        cb!(d,values=>{values.borrow_mut().clear();d.close()}),
    );
    primary(
        &b,
        "Incluir na prévia",
        cb!(d=>{values.replace(marks.iter().filter(|(_,w)|w.is_active()).map(|(v,_)|v.clone()).collect());d.close()}),
    );
    d.present()
}
