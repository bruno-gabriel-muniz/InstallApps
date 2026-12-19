use super::*;

// Se um worker terminar depois que o usuário sair, o resultado descartado
// também revoga o plano. A revogação pode aguardar a trava da fachada.
struct Pending {
    api: Api,
    plan: BoxPlan,
    consumed: Cell<bool>,
}
impl Drop for Pending {
    fn drop(&mut self) {
        if !self.consumed.get() {
            let api = self.api.clone();
            let (p, id) = (self.plan.profile, self.plan.id);
            std::thread::spawn(move || {
                let _ = api.discard_box_plan(p, id);
            });
        }
    }
}
type ReturnTo = Rc<dyn Fn(&Ui, BoxInfo)>;

// Referências documentadas no guia de destinos. Tags não identificam a
// imagem de forma imutável e nunca são submetidas a plan_box.
struct Image {
    name: &'static str,
    version: &'static str,
    source: &'static str,
    reference: &'static str,
}
impl Image {
    fn title(&self) -> String {
        format!("{} {}", self.name, self.version)
    }
    fn matches(&self, query: &str) -> bool {
        let text = explore::normalize(&format!(
            "{} {} {}",
            self.title(),
            self.source,
            self.reference
        ));
        query.split_whitespace().all(|word| text.contains(word))
    }
}
const IMAGES: &[(&str, &[Image])] = &[
    (
        "Imagens da distribuição",
        &[
            Image {
                name: "Ubuntu",
                version: "24.04 LTS",
                source: "Docker Official Image · Canonical",
                reference: "docker.io/library/ubuntu:24.04",
            },
            Image {
                name: "Ubuntu",
                version: "22.04 LTS",
                source: "Docker Official Image · Canonical",
                reference: "docker.io/library/ubuntu:22.04",
            },
        ],
    ),
    (
        "Variantes para contêineres",
        &[Image {
            name: "Ubuntu Toolbox",
            version: "24.04",
            source: "Toolbx · quay.io",
            reference: "quay.io/toolbx/ubuntu-toolbox:24.04",
        }],
    ),
    (
        "Comunidade",
        &[
            Image {
                name: "Debian Toolbox",
                version: "13",
                source: "Comunidade · toolbx-images",
                reference: "quay.io/toolbx-images/debian-toolbox:13",
            },
            Image {
                name: "Debian Toolbox",
                version: "12",
                source: "Comunidade · toolbx-images",
                reference: "quay.io/toolbx-images/debian-toolbox:12",
            },
        ],
    ),
];

pub(super) fn open(u: &Ui, action: &'static str, done: impl Fn(&Ui, BoxInfo) + 'static) {
    let done: ReturnTo = Rc::new(done);
    let page = u.page("Criar ambiente", "");
    page.set_margin_top(24);
    let name = entry(&page, "Nome da caixa", "");
    name.set_margin_bottom(16);
    heading(&page, "Distribuição e versão");
    let search = explore::search_field(&page, "Buscar distribuição e versão");
    search.set_margin_bottom(24);
    let list = col();
    page.append(&list);
    let mut sections = vec![];
    for (group, images) in IMAGES {
        let title = label(&list, group);
        title.add_css_class("brand");
        if !sections.is_empty() {
            title.set_margin_top(24);
        }
        let mut items = vec![];
        for image in *images {
            let (button, side) = u.result(&list, &image.title(), image.source);
            details(u, &side, &button, &name, image, action, done.clone());
            items.push((button, image));
        }
        sections.push((title, items));
    }
    let empty = label(
        &page,
        "Nenhuma distribuição encontrada. Confira o nome ou insira uma referência manual.",
    );
    empty.set_visible(false);
    explore::navigate(&search, &list);
    search.connect_changed({
        let u = u.clone();
        move |field| {
            u.clear_selection();
            let query = explore::normalize(&field.text());
            let mut any = false;
            for (heading, items) in &sections {
                let mut found = false;
                for (button, image) in items {
                    let visible = image.matches(&query);
                    button.set_visible(visible);
                    found |= visible;
                }
                heading.set_visible(found);
                any |= found;
            }
            empty.set_visible(!any);
        }
    });
    page.actions().set_margin_start(12);
    button(
        page.actions(),
        "Inserir referência manual",
        cb!(u,name=>manual(&u,&name,action,done.clone())),
    )
    .set_height_request(44);
    name.grab_focus();
}

fn details(
    u: &Ui,
    side: &workspace::Page,
    selected: &Button,
    name: &Entry,
    image: &Image,
    action: &'static str,
    done: ReturnTo,
) {
    side.set_margin_top(24);
    side.set_spacing(22);
    heading(side, "Imagem selecionada");
    for (name, value) in [
        ("Distribuição", image.name),
        ("Versão", image.version),
        ("Publicação", image.source),
        ("Runtime", "Podman local"),
    ] {
        attribute(side, name, value);
    }
    heading(side, "Origem");
    let reference = image.reference;
    label(side, reference).add_css_class("image-reference");
    let verify = compact("Verificar imagem");
    side.append(&verify);
    let feedback = label(side, "Imagem não verificada.");
    feedback.add_css_class("notice");
    let advanced = gtk::Expander::new(Some("Informações avançadas"));
    advanced.set_halign(gtk::Align::Start);
    advanced.add_css_class("image-advanced");
    describe(&advanced, "Informações avançadas");
    let body = col();
    let full_reference = label(&body, reference);
    full_reference.set_selectable(true);
    button(
        &body,
        "Copiar referência",
        cb!(full_reference=>copy(&full_reference.text())),
    );
    advanced.connect_expanded_notify(move |advanced| {
        // A navegação por Tab do GTK pode atravessar o filho sem GtkRoot
        // quando o expansor está fechado.
        advanced.set_child(advanced.is_expanded().then_some(&body));
    });
    side.append(&advanced);
    label(
        side,
        "A caixa compartilha sua pasta pessoal. Após a criação, ficará parada.",
    )
    .add_css_class("notice");
    let review = compact("Revisar criação");
    review.add_css_class("primary");
    review.set_sensitive(false);
    side.actions().set_margin_start(12);
    side.actions().append(&review);
    let cancel = compact("Cancelar consulta da imagem");
    cancel.set_visible(false);
    side.actions().append(&cancel);
    let form = Form {
        name: name.clone(),
        image: Entry::new(),
        review: review.downgrade(),
        cancel: compact("Cancelar criação"),
        result: col(),
        feedback,
        action,
        done,
        return_steps: 1,
        lock_during_creation: [
            u.frames
                .borrow()
                .last()
                .unwrap()
                .root
                .clone()
                .upcast::<gtk::Widget>(),
            side.header.clone().upcast(),
            verify.clone().upcast(),
        ]
        .iter()
        .map(gtk::Widget::downgrade)
        .collect(),
    };
    form.cancel.set_visible(false);
    side.actions().append(&form.cancel);
    side.actions().append(&form.result);
    form.connect_cancel(u);
    let query = Query::default();
    let reset = Rc::new({
        let (verify, cancel, review) = (verify.downgrade(), cancel.downgrade(), review.downgrade());
        let feedback = form.feedback.clone();
        let pinned = form.image.clone();
        let full_reference = full_reference.clone();
        let query = query.clone();
        move |message: &str| {
            query.cancel();
            pinned.set_text("");
            full_reference.set_text(reference);
            feedback.set_text(message);
            if let (Some(verify), Some(cancel), Some(review)) =
                (verify.upgrade(), cancel.upgrade(), review.upgrade())
            {
                verify.set_label("Verificar imagem");
                verify.set_sensitive(true);
                cancel.set_visible(false);
                review.set_sensitive(false);
            }
        }
    });
    selected.connect_css_classes_notify({
        let reset = reset.clone();
        move |w| {
            if !w.has_css_class("selected") {
                reset("Imagem não verificada.");
            }
        }
    });
    name.connect_changed({
        let reset = reset.clone();
        move |_| reset("Imagem não verificada.")
    });
    side.root.connect_map({
        let reset = reset.clone();
        let query = query.clone();
        move |_| {
            if query.interrupted() {
                reset("Consulta interrompida. Verifique novamente.");
            }
        }
    });
    cancel.connect_clicked({
        let reset = reset.clone();
        let verify = verify.downgrade();
        move |_| {
            reset("Consulta cancelada. Verifique novamente.");
            if let Some(verify) = verify.upgrade() {
                verify.grab_focus();
            }
        }
    });
    let profile = u.data().profile.id;
    verify.connect_clicked({
        let u = u.clone();
        let query = query.clone();
        let feedback = form.feedback.clone();
        let pinned = form.image.clone();
        let review = review.downgrade();
        let cancel = cancel.downgrade();
        move |verify| {
            let token = query.start(&u);
            let worker = token.clone();
            pinned.set_text("");
            full_reference.set_text(reference);
            feedback.set_text("Verificando digest e arquitetura…");
            verify.set_sensitive(false);
            if let Some(review) = review.upgrade() {
                review.set_sensitive(false);
            }
            if let Some(cancel) = cancel.upgrade() {
                cancel.set_visible(true);
                cancel.grab_focus();
            }
            let verify = verify.downgrade();
            let (query, feedback, pinned, full_reference, review, cancel) = (
                query.clone(),
                feedback.clone(),
                pinned.clone(),
                full_reference.clone(),
                review.clone(),
                cancel.clone(),
            );
            u.task(
                move |api| Ok(api.verify_image(profile, reference, &worker)),
                move |_, result| {
                    if !query.finish(&token) {
                        return;
                    }
                    if let Some(cancel) = cancel.upgrade() {
                        cancel.set_visible(false);
                    }
                    if let Some(verify) = verify.upgrade() {
                        verify.set_sensitive(true);
                        verify.grab_focus();
                    }
                    match result {
                        Ok(image) => {
                            pinned.set_text(&image.pinned);
                            full_reference.set_text(&image.pinned);
                            feedback
                                .set_text(&format!("Imagem verificada · Linux / {}", image.arch));
                            if let Some(verify) = verify.upgrade() {
                                verify.set_label("Verificar novamente");
                            }
                            if let Some(review) = review.upgrade() {
                                review.set_sensitive(true);
                            }
                        }
                        Err(e) => feedback.set_text(&format!(
                            "Falha ao verificar imagem. {} Tente novamente.",
                            e.message
                        )),
                    }
                },
            );
        }
    });
    review.connect_clicked({
        let u = u.clone();
        move |review| {
            if form.image.text().is_empty() {
                return;
            }
            let token = query.start(&u);
            review.set_sensitive(false);
            let form = form.clone();
            let query = query.clone();
            let verify = verify.downgrade();
            if let Some(verify) = verify.upgrade() {
                verify.set_sensitive(false);
            }
            let worker = token.clone();
            form.clone().plan(&u, profile, worker, move |u, pending| {
                if !query.finish(&token) {
                    return;
                }
                if let Some(verify) = verify.upgrade() {
                    verify.set_sensitive(true);
                }
                if let Some(review) = form.review.upgrade() {
                    review.set_sensitive(true);
                    review.grab_focus();
                }
                match pending {
                    Ok(p) => form.confirm(u, p),
                    Err(e) => form.feedback.set_text(&e.message),
                }
            });
        }
    });
}

fn manual(u: &Ui, original: &Entry, action: &'static str, done: ReturnTo) {
    let profile = u.data().profile.id;
    let page=u.page("Referência manual","Confira a imagem e o digest com o fornecedor. A revisão local não verifica a origem on-line.");
    let name = entry(&page, "Nome da caixa", "");
    original
        .bind_property("text", &name, "text")
        .bidirectional()
        .sync_create()
        .build();
    page.identify_entry(&name);
    let image = entry(&page, "Imagem fixada por digest", "");
    label(
        &page,
        "Use uma imagem no formato registro/repositório@sha256:<64 hex> com o digest publicado pelo fornecedor.",
    );
    button(&page, "Copiar referência", cb!(image=>copy(&image.text())));
    let side = u.split(&page, "Resumo da criação");
    label(&side, "Podman local · sem privilégios administrativos");
    label(
        &side,
        "A caixa compartilha sua pasta pessoal. A criação não inicia a caixa e não instala o aplicativo.",
    );
    let review = compact("Revisar criação");
    let form = Form {
        name,
        image,
        review: review.downgrade(),
        cancel: compact("Cancelar criação"),
        result: col(),
        feedback: label(
            &side,
            "Revise para consultar o armazenamento local e verificar o nome.",
        ),
        action,
        done,
        return_steps: 2,
        lock_during_creation: vec![],
    };
    review.add_css_class("primary");
    page.actions().append(&review);
    form.cancel.set_visible(false);
    page.actions().append(&form.cancel);
    page.actions().append(&form.result);
    form.connect_cancel(u);
    for entry in [&form.name, &form.image] {
        let (name, image, feedback) = (
            form.name.downgrade(),
            form.image.downgrade(),
            form.feedback.clone(),
        );
        entry.connect_changed(move |_| {
            if let (Some(name), Some(image)) = (name.upgrade(), image.upgrade()) {
                feedback.set_text(&format!("{}\n{}", name.text(), image.text()));
            }
        });
    }
    form.name.grab_focus();
    let u = u.clone();
    review.connect_clicked(move |_| form.review(&u, profile));
}

#[derive(Clone)]
struct Form {
    name: Entry,
    image: Entry,
    review: glib::WeakRef<Button>,
    cancel: Button,
    result: Panel,
    feedback: gtk::Label,
    action: &'static str,
    done: ReturnTo,
    return_steps: usize,
    lock_during_creation: Vec<glib::WeakRef<gtk::Widget>>,
}
impl Form {
    fn connect_cancel(&self, u: &Ui) {
        self.cancel.connect_clicked({
            let u = u.clone();
            move |_| {
                if let Some(c) = u.cancel.borrow().as_ref() {
                    c.store(true, Ordering::Release);
                    u.say("Cancelando. Aguarde a verificação do estado local.")
                }
            }
        });
    }
    fn editable(&self, enabled: bool) {
        self.name.set_sensitive(enabled);
        self.image.set_sensitive(enabled);
        if let Some(review) = self.review.upgrade() {
            review.set_visible(enabled);
            if enabled {
                review.grab_focus();
            }
        }
    }
    fn review(&self, u: &Ui, profile: Id) {
        self.editable(false);
        let form = self.clone();
        let token = Query::default().start(u);
        self.plan(u, profile, token, move |u, pending| {
            form.editable(true);
            match pending {
                Ok(p) => form.confirm(u, p),
                Err(e) => {
                    form.feedback
                        .set_text("Criação bloqueada. Confira os dados e revise novamente.");
                    u.error(e);
                    form.name.grab_focus();
                }
            }
        });
    }
    fn plan(
        &self,
        u: &Ui,
        profile: Id,
        token: Arc<AtomicBool>,
        done: impl FnOnce(&Ui, Result<Pending>) + 'static,
    ) {
        static BOX_PLANS: std::sync::Mutex<()> = std::sync::Mutex::new(());
        let spec = BoxSpec {
            name: self.name.text().into(),
            image: self.image.text().into(),
            runtime: "podman".into(),
        };
        u.task(
            move |api| {
                let _order = BOX_PLANS.lock().unwrap();
                if token.load(Ordering::Acquire) {
                    return Ok(Err(Failure {
                        kind: Kind::Cancelled,
                        message: "Revisão cancelada.".into(),
                    }));
                }
                Ok(api.plan_box(profile, spec).map(|plan| Pending {
                    api,
                    plan,
                    consumed: Cell::new(false),
                }))
            },
            done,
        );
    }
    fn confirm(&self, u: &Ui, pending: Pending) {
        let plan = &pending.plan;
        let space = plan.check.free_bytes.map_or(String::new(), |n| {
            format!(" · {:.1} GiB livres", n as f64 / 1073741824.)
        });
        let download = if plan.check.image_present {
            "Imagem local verificada"
        } else {
            "Será necessário baixar a imagem"
        };
        let summary = format!(
            "{} · {}\n{}\n{}{}\n{}\nA caixa ficará parada. Nenhum script será instalado.",
            plan.spec.name,
            plan.spec.runtime,
            plan.spec.image,
            download,
            space,
            plan.check.warnings.join("\n")
        );
        let (dialog, panel) = u.dialog("Confirmar criação de caixa");
        label(&panel, &summary);
        let form = self.clone();
        dialog_actions(&dialog, &panel, "Cancelar", |row| {
            primary(
                row,
                "Criar caixa parada",
                cb!(u,dialog=>{
                    if pending.consumed.replace(true){return}
                    let consent=BoxConsent{plan:pending.plan.id,digest:pending.plan.digest.clone()};
                    dialog.close();
                    form.create(&u,consent);
                }),
            );
        });
        dialog.present()
    }
    fn create(&self, u: &Ui, consent: BoxConsent) {
        self.editable(false);
        for control in self
            .lock_during_creation
            .iter()
            .filter_map(glib::WeakRef::upgrade)
        {
            control.set_sensitive(false);
        }
        self.cancel.set_visible(true);
        self.cancel.grab_focus();
        let token = Arc::new(AtomicBool::new(false));
        u.cancel.replace(Some(token.clone()));
        self.feedback.set_text("Criando caixa…");
        let form = self.clone();
        u.task(move|api|Ok(api.create_box(consent,&token)),move|u,response|{
            u.cancel.take();
            form.cancel.set_visible(false);
            match response{
                Err(e)=>{
                    for control in form.lock_during_creation.iter().filter_map(glib::WeakRef::upgrade) {
                        control.set_sensitive(true);
                    }
                    form.editable(true);
                    form.feedback.set_text(&e.message);
                    u.error(e);

                }
                Ok(info)=>{
                    let message=format!("{} criada parada. Inicialize manualmente antes de verificar ou executar.",info.name);
                    form.feedback.set_text(&message);
                    u.say(&message);
                    let done=form.done;
                    let steps = form.return_steps;
                    primary(&form.result,form.action,cb!(u=>{for _ in 0..steps {u.pop()} done(&u,info.clone())})).grab_focus();
                }
            }
        });
    }
}

#[test]
fn search_by_release_does_not_imply_an_immutable_reference() {
    let results = |query: &str| {
        IMAGES
            .iter()
            .flat_map(|(_, images)| images.iter())
            .filter(|i| i.matches(&explore::normalize(query)))
            .map(|i| i.reference)
            .collect::<Vec<_>>()
    };
    assert_eq!(
        results("ubuntu 24.04"),
        [
            "docker.io/library/ubuntu:24.04",
            "quay.io/toolbx/ubuntu-toolbox:24.04"
        ]
    );
    assert_eq!(
        results("DEBIAN 12"),
        ["quay.io/toolbx-images/debian-toolbox:12"]
    );
    assert!(results("Ubuntu 99.99").is_empty());
    assert!(results("").iter().all(|reference| !reference.contains('@')));
}
