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

pub(super) fn open(u: &Ui, action: &'static str, done: impl Fn(&Ui, BoxInfo) + 'static) {
    let done: ReturnTo = Rc::new(done);
    let profile = u.data().profile.id;
    let page=u.page("Criar Distrobox","Crie uma caixa dedicada ou reutilize uma existente. Você decide depois se quer vinculá-la.");
    let name = entry(&page, "Nome da caixa", "");
    page.identify_entry(&name);
    let image = entry(&page, "Imagem fixada por digest", "");
    label(
        &page,
        "Use uma imagem no formato registro/repositório@sha256:<64 hex> com o digest publicado pelo fornecedor.",
    );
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
    };
    review.add_css_class("primary");
    page.actions().append(&review);
    form.cancel.set_visible(false);
    page.actions().append(&form.cancel);
    page.actions().append(&form.result);
    form.cancel.connect_clicked({
        let u = u.clone();
        move |_| {
            if let Some(c) = u.cancel.borrow().as_ref() {
                c.store(true, Ordering::Release);
                u.say("Cancelando. Aguarde a verificação do estado local.")
            }
        }
    });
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
}
impl Form {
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
        let spec = BoxSpec {
            name: self.name.text().into(),
            image: self.image.text().into(),
            runtime: "podman".into(),
        };
        self.editable(false);
        let form = self.clone();
        u.task(
            move |api| {
                Ok(api.plan_box(profile, spec).map(|plan| Pending {
                    api,
                    plan,
                    consumed: Cell::new(false),
                }))
            },
            move |u, pending| {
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
            },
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
        self.feedback.set_text(&summary);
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
                    form.editable(true);
                    form.feedback.set_text(&e.message);
                    u.error(e);

                }
                Ok(info)=>{
                    let message=format!("{} criada parada. Inicialize manualmente antes de verificar ou executar.",info.name);
                    form.feedback.set_text(&message);
                    u.say(&message);
                    let done=form.done;
                    primary(&form.result,form.action,cb!(u=>{u.pop();done(&u,info.clone())})).grab_focus();
                }
            }
        });
    }
}
