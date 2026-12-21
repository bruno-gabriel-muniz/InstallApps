//! Interface GTK. Os callbacks capturam controles da página, nunca uma conexão.
use gtk::{ApplicationWindow, Box as Panel, Button, Entry, gio, glib, prelude::*};
use installapps_core::contracts::*;
use std::{
    cell::{Cell, RefCell},
    path::PathBuf,
    rc::Rc,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
};
macro_rules! cb {($($v:ident),+ => $e:expr)=>{{$(let $v=$v.clone();)+ move ||{ $e }}}}
mod build_info;
mod creation;
mod editor;
mod explore;
mod groups;
mod help;
mod lifecycle;
mod machine;
mod profiles;
mod request_style;
mod review;
mod shortcuts;
mod widgets;
mod workspace;
use shortcuts::Command;
use widgets::*;

const EXPLORE: usize = 7;
// Os índices preservam os atalhos já usados pelos perfis.
const MENU: [usize; 8] = [0, EXPLORE, 1, 2, 3, 4, 5, 6];
const NAV: [&str; 8] = [
    "Início",
    "Scripts",
    "Grupos",
    "Agentes",
    "Histórico",
    "Perfis e arquivos",
    "Preferências",
    "Explorar",
];
type Api = Arc<dyn InstallApps>;
#[derive(Clone)]
struct Model {
    snap: Snapshot,
    context: LocalContext,
    history: Vec<Run>,
    revisions: std::collections::HashMap<Id, (Id, usize, String)>,
    host: Host,
}
impl std::ops::Deref for Model {
    type Target = Library;
    fn deref(&self) -> &Library {
        &self.snap.data
    }
}
fn load(api: &Api, snap: Snapshot) -> Result<Model> {
    let id = snap.data.profile.id;
    let history = api.history(id)?;
    let wanted: std::collections::HashSet<_> = history
        .iter()
        .flat_map(|run| &run.results)
        .filter(|o| !o.script.is_nil())
        .map(|o| (o.script, o.revision))
        .collect();
    let mut revisions = std::collections::HashMap::new();
    let scripts: std::collections::HashSet<_> = wanted.iter().map(|(s, _)| *s).collect();
    for script in scripts {
        // Missing metadata must not block access to a run or its log.
        if let Ok(versions) = api.versions(id, script) {
            for (i, r) in versions.into_iter().rev().enumerate() {
                if r.script == script && wanted.contains(&(script, r.id)) {
                    revisions.insert(r.id, (script, i + 1, r.content.name));
                }
            }
        }
    }
    let model = Model {
        snap,
        context: api.context(id)?,
        history,
        revisions,
        host: api.detect()?,
    };
    if let Ok(dir) = installapps_infra::directory() {
        use std::io::Write;
        use std::os::unix::fs::OpenOptionsExt;
        if let Ok(mut f) = std::fs::File::options()
            .write(true)
            .truncate(true)
            .create(true)
            .mode(0o600)
            .open(dir.join("last"))
        {
            let _ = write!(f, "{id}");
        }
    }
    Ok(model)
}
struct Frame {
    details: workspace::Details,
    request: Option<Rc<RefCell<Vec<Fact>>>>,
    root: Panel,
    focus: Option<gtk::Widget>,
    dirty: Rc<Cell<bool>>,
    preparation: Rc<Cell<bool>>,
    save: Option<Button>,
    title: String,
}
struct Shell {
    win: ApplicationWindow,
    nav: Panel,
    nav_scroll: gtk::ScrolledWindow,
    body: Panel,
    slot: Panel,
    context_panel: Panel,
    foot: gtk::Label,
    message: gtk::Label,
    profile: Button,
    activity: Button,
    menu: Button,
    css: gtk::CssProvider,
    busy: gtk::Spinner,
    api: RefCell<Option<Api>>,
    model: RefCell<Option<Rc<Model>>>,
    frames: RefCell<Vec<Frame>>,
    epoch: Arc<std::sync::atomic::AtomicU64>,
    workers: glib::ThreadPool,
    planning: Arc<std::sync::Mutex<()>>,
    plan_query: Query,
    pending: Cell<usize>,
    section: Cell<usize>,
    running: RefCell<Option<review::Progress>>,
    closing: Cell<bool>,
    invite: Cell<bool>,
    cancel: RefCell<Option<Arc<AtomicBool>>>,
    queries: RefCell<Vec<std::sync::Weak<AtomicBool>>>,
}
#[derive(Clone)]
struct Ui(Rc<Shell>);
impl std::ops::Deref for Ui {
    type Target = Shell;
    fn deref(&self) -> &Shell {
        &self.0
    }
}

fn main() {
    if build_info::cli() {
        return;
    }
    // Permite conferir o binário no host sem abrir perfis ou exigir um display.
    if std::env::args_os().nth(1).as_deref() == Some(std::ffi::OsStr::new("--check-runtime")) {
        if let Some(reason) = gtk::check_version(4, 8, 0) {
            eprintln!("GTK 4.8+ · {reason}");
            std::process::exit(1);
        }
        if let Some(path) = std::env::args_os().nth(2)
            && gio::DesktopAppInfo::from_filename(path).is_none()
        {
            eprintln!("O GIO não conseguiu carregar o lançador.");
            std::process::exit(1);
        }
        println!(
            "InstallApps {} · {}",
            env!("CARGO_PKG_VERSION"),
            std::env::consts::ARCH
        );
        return;
    }
    let _maintenance = match build_info::session_lock() {
        Ok(lock) => lock,
        Err(_) => {
            eprintln!(
                "A sessão de manutenção do InstallApps está bloqueada. Tente novamente após a verificação ou atualização."
            );
            std::process::exit(1);
        }
    };
    if std::env::var_os("INSTALLAPPS_FLATPAK_DEBUG").as_deref() == Some(std::ffi::OsStr::new("1")) {
        use tracing_subscriber::{filter::Targets, prelude::*};
        tracing_subscriber::registry()
            .with(tracing_subscriber::fmt::layer().with_filter(
                Targets::new().with_target("installapps_infra::flatpak", tracing::Level::DEBUG),
            ))
            .init();
    } else {
        tracing_subscriber::fmt().init();
    }
    let app = gtk::Application::builder()
        .application_id("io.github.installapps.InstallApps")
        .build();
    app.connect_activate(|app| {
        if let Some(w) = app.active_window() {
            w.present();
            return;
        }
        let b = gtk::Builder::from_string(include_str!("shell.ui"));
        let logo: gtk::Image = b.object("logo").unwrap();
        let loader = gtk::gdk_pixbuf::PixbufLoader::new();
        loader.set_size(72, 72);
        if loader
            .write(include_bytes!(
                "../../data/io.github.installapps.InstallApps.svg"
            ))
            .is_ok()
            && loader.close().is_ok()
        {
            logo.set_from_pixbuf(loader.pixbuf().as_ref());
        }
        let root: Panel = b.object("root").unwrap();
        let win = ApplicationWindow::builder()
            .application(app)
            .title("InstallApps")
            .icon_name("io.github.installapps.InstallApps")
            .default_width(1180)
            .default_height(760)
            .child(&root)
            .build();
        win.set_size_request(640, 480);
        let css = gtk::CssProvider::new();
        gtk::style_context_add_provider_for_display(
            &gtk::prelude::WidgetExt::display(&win),
            &css,
            gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
        );
        theme(&css, Theme::Graphite);
        let u = Ui(Rc::new(Shell {
            win,
            css,
            nav: b.object("nav").unwrap(),
            nav_scroll: b.object("nav_scroll").unwrap(),
            menu: b.object("menu").unwrap(),
            slot: b.object("slot").unwrap(),
            body: b.object("body").unwrap(),
            context_panel: b.object("context_panel").unwrap(),
            foot: b.object("foot").unwrap(),
            message: b.object("message").unwrap(),
            profile: b.object("profile").unwrap(),
            activity: b.object("activity").unwrap(),
            busy: b.object("busy").unwrap(),
            api: RefCell::default(),
            model: RefCell::default(),
            frames: RefCell::default(),
            epoch: Arc::default(),
            workers: glib::ThreadPool::shared(Some(4)).expect("Workers GLib"),
            planning: Arc::default(),
            plan_query: Query::default(),
            pending: Cell::default(),
            section: Cell::default(),
            running: RefCell::default(),
            closing: Cell::default(),
            invite: Cell::new(true),
            cancel: RefCell::default(),
            queries: RefCell::default(),
        }));
        u.setup(b.object("help").unwrap());
        u.win.present();
        u.boot();
    });
    app.run();
}

impl Ui {
    /// Descarta apenas a conferência e a proposta que dependiam do contexto anterior.
    fn context_changed(&self) {
        self.pop();
        for frame in self.frames.borrow().iter() {
            if let Some(origin) =
                find(frame.root.upcast_ref(), "target-origin").and_downcast::<gtk::Label>()
            {
                origin.set_text("Configuração local alterada. Verifique novamente o destino.");
            }
        }
        let request = self
            .frames
            .borrow()
            .iter()
            .enumerate()
            .rev()
            .find_map(|(i, f)| f.request.as_ref().map(|r| (i, r.clone())));
        if let Some((index, values)) = request {
            values.borrow_mut().clear();
            while self.frames.borrow().len() > index + 1 {
                self.pop();
            }
        }
    }
    fn setup(&self, help: Button) {
        let u = self;
        u.activity.set_visible(false);
        u.profile.set_visible(false);
        u.menu.set_visible(false);
        u.nav_scroll.set_visible(false);
        shortcuts::install(u, help);
        let bottom = label(&u.nav, env!("CARGO_PKG_VERSION"));
        bottom.set_vexpand(true);
        bottom.set_valign(gtk::Align::End);
        bottom.add_css_class("muted");
        u.profile.connect_clicked({
            let u = u.clone();
            move |_| profiles::menu(&u)
        });
        u.menu.connect_clicked({
            let u = u.clone();
            move |_| {
                let (d, b) = u.dialog("Menu");
                for i in MENU {
                    let n = NAV[i];
                    button(&b, n, cb!(d,u=>{d.close();u.go(i)}));
                }
                d.present()
            }
        });
        u.activity.connect_clicked({
            let u = u.clone();
            move |_| review::active(&u)
        });
        u.win.connect_focus_widget_notify({
            let u = u.clone();
            move |w| {
                let mut current = gtk::prelude::GtkWindowExt::focus(w);
                while let Some(x) = current {
                    if let Some(t) = x.tooltip_text() {
                        u.foot.set_text(&t);
                        return;
                    }
                    current = x.parent()
                }
            }
        });
        u.win.connect_close_request({
            let u = u.clone();
            move |_| {
                if u.running.borrow().is_some() {
                    review::cancel(&u, true);
                    return glib::Propagation::Stop;
                }
                if u.dirty() {
                    u.guard(cb!(u=>u.win.close()));
                    return glib::Propagation::Stop;
                }
                u.invalidate();
                glib::Propagation::Proceed
            }
        });
        u.win.add_tick_callback({
            let u = u.clone();
            move |w, _| {
                u.layout(w.width(), false);
                glib::ControlFlow::Continue
            }
        });
    }
    fn boot(&self) {
        self.busy.start();
        let u = self.clone();
        let (tx, rx) = async_channel::bounded(1);
        std::thread::spawn(move || {
            let start = || -> Result<_> {
                let dir = installapps_infra::directory()?;
                let api: Api = Arc::new(installapps_infra::connect(&dir)?);
                let last = std::fs::read_to_string(dir.join("last"))
                    .ok()
                    .and_then(|s| s.parse().ok())
                    .and_then(|id| api.open(id).ok())
                    .and_then(|s| load(&api, s).ok());
                let available = api.profiles()?;
                Ok((api, last, available))
            };
            let _ = tx.send_blocking(start());
        });
        glib::spawn_future_local(async move {
            u.busy.stop();
            match rx.recv().await.unwrap() {
                Ok((api, last, available)) => {
                    u.api.replace(Some(api));
                    if let Some(m) = last {
                        u.install(m);
                        u.reset(0)
                    } else {
                        profiles::welcome(&u, available)
                    }
                }
                Err(e) => {
                    u.error(e);
                    button(
                        &u.body,
                        "Tentar novamente",
                        cb!(u=>{clear(&u.body);u.boot()}),
                    );
                }
            }
        });
    }
    fn api(&self) -> Api {
        self.api.borrow().as_ref().unwrap().clone()
    }
    fn data(&self) -> Rc<Model> {
        self.model.borrow().as_ref().unwrap().clone()
    }
    fn install(&self, m: Model) {
        if let Some(old) = self.model.borrow().as_ref()
            && old.profile.id == m.profile.id
            && old.agents != m.agents
        {
            let mut names = vec!["Sem agente"];
            names.extend(m.agents.iter().map(|a| a.name.as_str()));
            let list = gtk::StringList::new(&names);
            for frame in self.frames.borrow().iter() {
                if let Some(w) = find(&frame.root.clone().upcast(), "agent-selection")
                    .and_downcast::<gtk::DropDown>()
                {
                    let previous = profiles::selected(old, &w);
                    let index = if old.agents.len() < m.agents.len() {
                        m.agents.len()
                    } else {
                        previous
                            .and_then(|agent| m.agents.iter().position(|a| a.id == agent.id))
                            .map_or(0, |i| i + 1)
                    };
                    w.set_model(Some(&list));
                    w.set_selected(index as u32);
                }
            }
        }
        if self.running.borrow().is_none()
            && self
                .model
                .borrow()
                .as_ref()
                .is_some_and(|old| old.profile.id != m.profile.id)
        {
            self.activity.set_visible(false);
        }
        self.profile.set_visible(true);
        self.profile.set_label(&format!(
            "{}  ▾",
            m.profile.name.chars().take(20).collect::<String>()
        ));
        describe(&self.profile, "Perfil atual");
        if let Some(text) = self.profile.child().and_downcast::<gtk::Label>() {
            text.set_ellipsize(gtk::pango::EllipsizeMode::End);
            text.set_max_width_chars(20);
        }
        self.nav
            .last_child()
            .unwrap()
            .downcast::<gtk::Label>()
            .unwrap()
            .set_text(&format!("{}\n{}", m.host.distro, env!("CARGO_PKG_VERSION")));
        theme(&self.css, m.settings.theme);
        self.model.replace(Some(Rc::new(m)));
    }
    fn say(&self, s: &str) {
        self.message.set_visible(!s.is_empty());
        self.message.remove_css_class("error");
        self.message.set_text(s)
    }
    fn error(&self, e: Failure) {
        self.say(&e.message);
        self.message.add_css_class("error")
    }
    fn invalidate(&self) {
        if let Some(c) = self.cancel.take() {
            c.store(true, Ordering::Release)
        }
        for token in self.queries.take().into_iter().filter_map(|c| c.upgrade()) {
            token.store(true, Ordering::Release);
        }
        self.epoch.fetch_add(1, Ordering::Release);
        self.pending.set(0);
        self.busy.stop();
    }
    fn task<T: Send + 'static>(
        &self,
        f: impl FnOnce(Api) -> Result<T> + Send + 'static,
        done: impl FnOnce(&Ui, T) + 'static,
    ) {
        self.task_delivery(f, move |u, v, current| {
            if current {
                done(u, v);
            }
        })
    }
    // A persisted change can update the profile even after leaving its page.
    // The caller uses current to avoid presenting an obsolete page or message.
    fn task_delivery<T: Send + 'static>(
        &self,
        f: impl FnOnce(Api) -> Result<T> + Send + 'static,
        done: impl FnOnce(&Ui, T, bool) + 'static,
    ) {
        let api = self.api();
        let u = self.clone();
        let epoch = self.epoch.clone();
        let id = epoch.load(Ordering::Acquire);
        let (tx, rx) = async_channel::bounded(1);
        self.pending.set(self.pending.get() + 1);
        self.busy.start();
        // As verificações de uma lista grande não devem iniciar um processo
        // por linha em paralelo. A fila também deixa de consultar páginas antigas.
        let _handle = self.workers.push(move || {
            if epoch.load(Ordering::Acquire) == id {
                let _ = tx.send_blocking(f(api));
            }
        });
        glib::spawn_future_local(async move {
            let result = rx.recv().await;
            let current = u.epoch.load(Ordering::Acquire) == id;
            if current {
                u.pending.set(u.pending.get() - 1);
                if u.pending.get() == 0 {
                    u.busy.stop();
                }
            }
            match result {
                Ok(Ok(v)) => done(&u, v, current),
                Ok(Err(e)) if current => u.error(e),
                Err(_) if current => u.say("Operação interrompida. Tente novamente."),
                _ => {}
            }
        });
    }
    fn change(&self, c: Change, done: impl FnOnce(&Ui) + 'static) {
        let m = self.data();
        let (id, g) = (m.profile.id, m.snap.generation);
        self.update(move |a| a.apply(id, g, c), done)
    }
    fn update(
        &self,
        f: impl FnOnce(&Api) -> Result<Snapshot> + Send + 'static,
        done: impl FnOnce(&Ui) + 'static,
    ) {
        if self.running.borrow().is_some() {
            self.say("Aguarde a execução ou interrompa antes de alterar ou trocar o perfil.");
            return;
        }
        self.task(
            move |api| load(&api, f(&api)?),
            move |u, m| {
                u.install(m);
                done(u)
            },
        )
    }
    fn go(&self, i: usize) {
        let u = self;
        u.guard(cb!(u=>u.reset(i)))
    }
    fn reset(&self, i: usize) {
        self.reset_to(i, None)
    }
    fn reset_to(&self, i: usize, script: Option<Id>) {
        // Ao desmontar uma página, o GTK pode deixar o foco no viewport removido.
        self.profile.grab_focus();
        self.frames.borrow_mut().clear();
        clear(&self.body);
        self.section.set(i);
        if let Some(m) = self.model.borrow().as_ref() {
            theme(&self.css, m.settings.theme)
        }
        let mut w = self.nav.first_child();
        for n in MENU {
            let x = w.unwrap();
            x.update_state(&[gtk::accessible::State::Selected(Some(n == i))]);
            if n == i {
                x.add_css_class("current")
            } else {
                x.remove_css_class("current")
            }
            w = x.next_sibling()
        }
        match i {
            0 => profiles::home(self),
            1 => editor::scripts(self, script),
            2 => groups::groups(self),
            3 => profiles::agents(self),
            4 => review::history(self),
            5 => profiles::profiles(self),
            EXPLORE => explore::show(self),
            _ => profiles::preferences(self),
        }
        if script.is_none() && i != EXPLORE {
            self.body.child_focus(gtk::DirectionType::TabForward);
        }
    }
    fn page(&self, title: &str, subtitle: &str) -> workspace::Page {
        self.invalidate();
        self.say("");
        let u = self;
        let focus = gtk::prelude::GtkWindowExt::focus(&self.win);
        clear(&self.body);
        self.detach_details();
        let b = workspace::Page::new(title);
        let root = b.root.clone();
        self.body.append(&root);
        if !self.frames.borrow().is_empty() {
            let back = button(&b.header, "Voltar", cb!(u=>u.back()));
            b.header.reorder_child_after(&back, None::<&gtk::Widget>);
            back.grab_focus();
        }
        if !subtitle.is_empty() {
            label(&b, subtitle).add_css_class("muted");
        }
        self.frames.borrow_mut().push(Frame {
            details: Default::default(),
            request: None,
            root,
            focus,
            dirty: Rc::default(),
            preparation: Rc::default(),
            save: None,
            title: title.into(),
        });
        self.win.set_title(Some(&format!("{title} · InstallApps")));
        let window = self.win.clone();
        let page = b.root.clone();
        glib::idle_add_local_once(move || {
            if page.is_mapped() && gtk::prelude::GtkWindowExt::focus(&window).is_none() {
                page.child_focus(gtk::DirectionType::TabForward);
            }
        });
        b
    }
    fn dirty(&self) -> bool {
        self.frames
            .borrow()
            .iter()
            .any(|f| f.dirty.get() || f.preparation.get())
    }
    fn watch(&self, save: &Button) -> Rc<Cell<bool>> {
        let mut frames = self.frames.borrow_mut();
        let f = frames.last_mut().unwrap();
        f.save = Some(save.clone());
        if !f.details.form {
            watch(f.root.upcast_ref(), &f.dirty);
        }
        f.details.watch(&f.dirty);
        f.dirty.clone()
    }
    fn watch_text(&self, view: &gtk::TextView) {
        let frames = self.frames.borrow();
        watch(view.upcast_ref(), &frames.last().unwrap().dirty);
    }
    fn guard(&self, f: impl Fn() + 'static) {
        if !self.dirty() {
            f();
            return;
        }
        let u = self;
        self.confirm_discard(cb!(u=>{
            for frame in u.frames.borrow().iter() {
                frame.dirty.set(false);
                frame.preparation.set(false);
            }
            f()
        }));
    }
    fn confirm_discard(&self, discard: impl Fn() + 'static) {
        let (d, b) = self.dialog("Alterações pendentes");
        label(&b, "Se sair agora, você perderá as alterações pendentes.");
        dialog_actions(&d, &b, "Continuar editando", |r| {
            button(r, "Descartar", cb!(d=>{d.close();discard()}));
            if let Some(w) = self.frames.borrow().last().and_then(|f| f.save.clone()) {
                button(r, "Salvar", cb!(d,w=>{d.close();w.emit_clicked()}));
            }
        });
        d.present()
    }
    fn back(&self) {
        if self.frames.borrow().len() <= 1 {
            if self.model.borrow().is_some() && self.section.get() != 0 {
                self.go(0)
            }
            return;
        }
        self.back_steps(1);
    }
    /// Protege somente os quadros que vão sair. Preserva as edições anteriores.
    fn back_steps(&self, count: usize) {
        let u = self;
        let leave = cb!(u=>for _ in 0..count {u.pop()});
        if self
            .frames
            .borrow()
            .iter()
            .rev()
            .take(count)
            .any(|f| f.dirty.get() || f.preparation.get())
        {
            self.confirm_discard(leave)
        } else {
            leave()
        }
    }
    fn pop(&self) {
        self.invalidate();
        self.say("");
        let mut frames = self.frames.borrow_mut();
        let Some(f) = frames.pop() else { return };
        self.detach_details();
        clear(&self.body);
        if let Some(parent) = frames.last() {
            if f.details.form {
                parent.root.set_sensitive(true);
            }
            self.body.append(&parent.root);
            self.win
                .set_title(Some(&format!("{} · InstallApps", parent.title)))
        }
        drop(frames);
        self.restore_details();
        if let Some(w) = f.focus {
            if w.is_ancestor(&self.context_panel) {
                self.layout(self.win.width(), true);
            }
            w.grab_focus();
        }
    }
    fn dialog(&self, title: &str) -> (gtk::Window, workspace::Page) {
        let d = gtk::Window::builder()
            .transient_for(&self.win)
            .modal(true)
            .title(title)
            .default_width(480)
            .default_height(360)
            .destroy_with_parent(true)
            .build();
        let b = workspace::Page::new(title);
        d.set_child(Some(&b.root));
        let keys = gtk::EventControllerKey::new();
        keys.connect_key_pressed(|c, key, _, _| {
            if key == gtk::gdk::Key::Escape {
                c.widget()
                    .unwrap()
                    .downcast::<gtk::Window>()
                    .unwrap()
                    .close();
                glib::Propagation::Stop
            } else {
                glib::Propagation::Proceed
            }
        });
        d.add_controller(keys);
        let focus = gtk::prelude::GtkWindowExt::focus(&self.win);
        d.connect_close_request(move |w| {
            w.set_child(None::<&gtk::Widget>);
            if let Some(f) = &focus {
                f.grab_focus();
            }
            glib::Propagation::Proceed
        });
        (d, b)
    }
    fn confirm(&self, s: &str, verb: &str, f: impl Fn() + 'static) {
        let (d, b) = self.dialog("Confirme a alteração");
        label(&b, s);
        dialog_actions(&d, &b, "Cancelar", |r| {
            primary(r, verb, cb!(d=>{d.close();f()}));
        });
        d.present()
    }
}

#[derive(Clone, Default)]
struct Query(Rc<RefCell<Option<Arc<AtomicBool>>>>);

impl Query {
    fn start(&self, u: &Ui) -> Arc<AtomicBool> {
        let token = self.replace();
        let mut queries = u.queries.borrow_mut();
        queries.retain(|c| c.strong_count() > 0);
        queries.push(Arc::downgrade(&token));
        token
    }
    fn replace(&self) -> Arc<AtomicBool> {
        self.cancel();
        let token = Arc::new(AtomicBool::new(false));
        self.0.replace(Some(token.clone()));
        token
    }
    fn cancel(&self) {
        if let Some(token) = self.0.take() {
            token.store(true, Ordering::Release);
        }
    }
    fn finish(&self, token: &Arc<AtomicBool>) -> bool {
        if self
            .0
            .borrow()
            .as_ref()
            .is_some_and(|c| Arc::ptr_eq(c, token))
        {
            self.0.take();
            !token.load(Ordering::Acquire)
        } else {
            false
        }
    }
    fn interrupted(&self) -> bool {
        self.0
            .borrow()
            .as_ref()
            .is_some_and(|c| c.load(Ordering::Acquire))
    }
}
fn find(w: &gtk::Widget, name: &str) -> Option<gtk::Widget> {
    if w.widget_name() == name {
        return Some(w.clone());
    }
    let mut child = w.first_child();
    while let Some(x) = child {
        if let Some(v) = find(&x, name) {
            return Some(v);
        }
        child = x.next_sibling()
    }
    None
}
fn watch(w: &gtk::Widget, flag: &Rc<Cell<bool>>) {
    let f = flag.clone();
    if let Some(x) = w.downcast_ref::<Entry>() {
        x.connect_changed(move |_| f.set(true));
        return;
    }
    if let Some(x) = w.downcast_ref::<gtk::TextView>() {
        x.buffer().connect_changed(move |_| f.set(true));
        return;
    }
    if let Some(x) = w.downcast_ref::<gtk::DropDown>() {
        x.connect_selected_notify(move |_| f.set(true));
        return;
    }
    if let Some(x) = w.downcast_ref::<gtk::CheckButton>() {
        x.connect_toggled(move |_| f.set(true));
        return;
    }
    let mut child = w.first_child();
    while let Some(x) = child {
        watch(&x, flag);
        child = x.next_sibling()
    }
}
