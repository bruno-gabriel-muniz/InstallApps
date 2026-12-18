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
mod editor;
mod groups;
mod help;
mod machine;
mod profiles;
mod review;
mod widgets;
use widgets::*;

const NAV: [&str; 7] = [
    "Início",
    "Scripts",
    "Grupos",
    "Agentes",
    "Histórico",
    "Perfis e arquivos",
    "Preferências",
];
type Api = Arc<dyn InstallApps>;
#[derive(Clone)]
struct Model {
    snap: Snapshot,
    context: LocalContext,
    history: Vec<Run>,
    previous: std::collections::HashMap<Id, (Id, usize, String)>,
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
    let mut unmatched: std::collections::HashSet<_> = history
        .iter()
        .flat_map(|r| r.results.iter().map(|o| o.revision))
        .collect();
    let mut previous = std::collections::HashMap::new();
    for s in &snap.data.scripts {
        unmatched.remove(&s.head.id);
    }
    for s in &snap.data.scripts {
        if unmatched.is_empty() {
            break;
        }
        for (i, r) in api.versions(id, s.id)?.into_iter().rev().enumerate() {
            if unmatched.remove(&r.id) {
                previous.insert(r.id, (s.id, i + 1, r.content.name));
            }
        }
    }
    let model = Model {
        snap,
        context: api.context(id)?,
        history,
        previous,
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
    request: Option<Rc<RefCell<Vec<Fact>>>>,
    root: gtk::ScrolledWindow,
    focus: Option<gtk::Widget>,
    dirty: Rc<Cell<bool>>,
    save: Option<Button>,
    title: String,
}
struct Shell {
    win: ApplicationWindow,
    nav: Panel,
    body: Panel,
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
    pending: Cell<usize>,
    section: Cell<usize>,
    running: RefCell<Option<review::Progress>>,
    closing: Cell<bool>,
    invite: Cell<bool>,
    cancel: RefCell<Option<Arc<AtomicBool>>>,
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
    tracing_subscriber::fmt().init();
    let app = gtk::Application::builder()
        .application_id("io.github.installapps.InstallApps")
        .build();
    app.connect_activate(|app| {
        if let Some(w) = app.active_window() {
            w.present();
            return;
        }
        let b = gtk::Builder::from_string(include_str!("shell.ui"));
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
            menu: b.object("menu").unwrap(),
            body: b.object("body").unwrap(),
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
            pending: Cell::default(),
            section: Cell::default(),
            running: RefCell::default(),
            closing: Cell::default(),
            invite: Cell::new(true),
            cancel: RefCell::default(),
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
        u.nav.set_visible(false);
        let action = |name: &str, keys: &[&str], f: Box<dyn Fn()>| {
            let a = gio::SimpleAction::new(name, None);
            a.connect_activate(move |_, _| f());
            u.win.add_action(&a);
            u.win
                .application()
                .unwrap()
                .set_accels_for_action(&format!("win.{name}"), keys);
        };
        action("quit", &["<Control>q"], Box::new(cb!(u=>u.win.close())));
        action(
            "help",
            &["F1", "<Control>question", "<Control>slash"],
            Box::new(cb!(u=>help::show(&u))),
        );
        help.set_action_name(Some("win.help"));
        action("back", &["Escape", "<Alt>Left"], Box::new(cb!(u=>u.back())));
        action(
            "save",
            &["<Control>s"],
            Box::new(cb!(u=>{
            let w=u.frames.borrow().last().and_then(|f|f.save.clone());
            if let Some(w)=w.filter(|w|w.is_sensitive()){w.emit_clicked()}
            })),
        );
        action(
            "new",
            &["<Control>n"],
            Box::new(cb!(u=>{
            if u.model.borrow().is_some(){u.guard(cb!(u=>match u.section.get(){2=>groups::edit(&u,None),3=>profiles::agent(&u,None),5=>profiles::name(&u,None),_=>editor::edit(&u,None,None)}))}
            })),
        );
        action(
            "find",
            &["<Control>f"],
            Box::new(
                cb!(u=>if let Some(w)=find(&u.body.clone().upcast(),"search"){w.grab_focus();}),
            ),
        );
        for (i, name) in NAV.iter().enumerate() {
            let id = format!("page{i}");
            action(
                &id,
                &[&format!("<Alt>{}", i + 1)],
                Box::new(cb!(u=>if u.model.borrow().is_some(){u.go(i)})),
            );
            let w = Button::with_label(name);
            describe(&w, name);
            w.set_action_name(Some(&format!("win.{id}")));
            u.nav.append(&w);
        }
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
                for (i, n) in NAV.iter().enumerate() {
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
                let active = u.model.borrow().is_some();
                u.nav.set_visible(active && w.width() >= 860);
                u.menu.set_visible(active && w.width() < 860);
                glib::ControlFlow::Continue
            }
        });
        for (key, rev) in [("F6", false), ("<Shift>F6", true)] {
            action(
                if rev { "previous" } else { "next" },
                &[key],
                Box::new(cb!(u=>{
                let current=gtk::prelude::GtkWindowExt::focus(&u.win);
                let regions=[u.profile.clone().upcast::<gtk::Widget>(),u.nav.clone().upcast(),u.body.clone().upcast()];
                let i=regions.iter().position(|r|current.as_ref().is_some_and(|f|f==r||f.is_ancestor(r))).unwrap_or(0);
                for j in 1..=3{let r=&regions[(i+if rev{3-j}else{j})%3];if r.is_visible()&&(r.grab_focus()||r.child_focus(gtk::DirectionType::TabForward)){break}}
                })),
            );
        }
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
        if self
            .model
            .borrow()
            .as_ref()
            .is_some_and(|old| old.profile.id == m.profile.id && old.agents.len() < m.agents.len())
        {
            let mut names = vec!["Sem agente"];
            names.extend(m.agents.iter().map(|a| a.name.as_str()));
            let list = gtk::StringList::new(&names);
            for frame in self.frames.borrow().iter() {
                if let Some(w) = find(&frame.root.clone().upcast(), "agent-selection")
                    .and_downcast::<gtk::DropDown>()
                {
                    w.set_model(Some(&list));
                    w.set_selected(m.agents.len() as u32);
                }
            }
        }
        self.profile.set_visible(true);
        self.profile.set_label(&format!(
            "{}  ▾",
            m.profile.name.chars().take(20).collect::<String>()
        ));
        describe(&self.profile, "Perfil atual");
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
        self.epoch.fetch_add(1, Ordering::Release);
        self.pending.set(0);
        self.busy.stop();
    }
    fn task<T: Send + 'static>(
        &self,
        f: impl FnOnce(Api) -> Result<T> + Send + 'static,
        done: impl FnOnce(&Ui, T) + 'static,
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
            if u.epoch.load(Ordering::Acquire) != id {
                return;
            }
            u.pending.set(u.pending.get() - 1);
            if u.pending.get() == 0 {
                u.busy.stop();
            }
            match result {
                Ok(Ok(v)) => done(&u, v),
                Ok(Err(e)) => u.error(e),
                Err(_) => u.say("Operação interrompida. Tente novamente."),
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
            self.say("Aguarde a instalação ou interrompa antes de alterar ou trocar o perfil.");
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
        self.frames.borrow_mut().clear();
        clear(&self.body);
        self.section.set(i);
        if let Some(m) = self.model.borrow().as_ref() {
            theme(&self.css, m.settings.theme)
        }
        let mut w = self.nav.first_child();
        for n in 0..7 {
            let x = w.unwrap();
            if n == i {
                x.add_css_class("current")
            } else {
                x.remove_css_class("current")
            }
            w = x.next_sibling()
        }
        match i {
            0 => profiles::home(self),
            1 => editor::scripts(self, None),
            2 => groups::groups(self),
            3 => profiles::agents(self),
            4 => review::history(self),
            5 => profiles::profiles(self),
            _ => profiles::preferences(self),
        }
    }
    fn page(&self, title: &str, subtitle: &str) -> Panel {
        self.invalidate();
        self.say("");
        let u = self;
        let focus = gtk::prelude::GtkWindowExt::focus(&self.win);
        clear(&self.body);
        let root = gtk::ScrolledWindow::builder().vexpand(true).build();
        let b = col();
        b.set_margin_top(24);
        b.set_margin_bottom(24);
        b.set_margin_start(24);
        b.set_margin_end(24);
        root.set_child(Some(&b));
        self.body.append(&root);
        if !self.frames.borrow().is_empty() {
            button(&b, "Voltar", cb!(u=>u.back())).set_halign(gtk::Align::Start)
        }
        label(&b, title).add_css_class("title");
        label(&b, subtitle).add_css_class("muted");
        self.frames.borrow_mut().push(Frame {
            request: None,
            root,
            focus,
            dirty: Rc::default(),
            save: None,
            title: title.into(),
        });
        self.win.set_title(Some(&format!("{title} · InstallApps")));
        b
    }
    fn dirty(&self) -> bool {
        self.frames.borrow().iter().any(|f| f.dirty.get())
    }
    fn watch(&self, save: &Button) -> Rc<Cell<bool>> {
        let mut frames = self.frames.borrow_mut();
        let f = frames.last_mut().unwrap();
        f.save = Some(save.clone());
        watch(&f.root.clone().upcast(), &f.dirty);
        f.dirty.clone()
    }
    fn guard(&self, f: impl Fn() + 'static) {
        if !self.dirty() {
            f();
            return;
        }
        let u = self;
        let (d, b) = self.dialog("Alterações pendentes");
        label(
            &b,
            "Deseja sair da edição? Revise a proposta antes de salvar.",
        );
        button(&b, "Continuar editando", cb!(d=>d.close())).grab_focus();
        button(
            &b,
            "Descartar",
            cb!(u,d=>{d.close();for frame in u.frames.borrow().iter(){frame.dirty.set(false)} f()}),
        );
        if let Some(w) = self.frames.borrow().last().and_then(|f| f.save.clone()) {
            button(&b, "Salvar", cb!(d,w=>{d.close();w.emit_clicked()}));
        }
        d.present()
    }
    fn back(&self) {
        if self.frames.borrow().len() <= 1 {
            if self.model.borrow().is_some() && self.section.get() != 0 {
                self.go(0)
            }
            return;
        }
        let u = self;
        if self.frames.borrow().last().unwrap().dirty.get() {
            let flags: Vec<_> = self.frames.borrow().iter().map(|f| f.dirty.get()).collect();
            self.guard(cb!(u=>{u.pop();for (f,v) in u.frames.borrow().iter().zip(&flags){f.dirty.set(*v)}}))
        } else {
            self.pop()
        }
    }
    fn pop(&self) {
        self.invalidate();
        self.say("");
        let mut frames = self.frames.borrow_mut();
        let Some(f) = frames.pop() else { return };
        clear(&self.body);
        if let Some(parent) = frames.last() {
            self.body.append(&parent.root);
            self.win
                .set_title(Some(&format!("{} · InstallApps", parent.title)))
        }
        if let Some(w) = f.focus {
            w.grab_focus();
        }
    }
    fn dialog(&self, title: &str) -> (gtk::Window, Panel) {
        let d = gtk::Window::builder()
            .transient_for(&self.win)
            .modal(true)
            .title(title)
            .default_width(480)
            .default_height(360)
            .destroy_with_parent(true)
            .build();
        let b = col();
        for side in ["margin-start", "margin-end", "margin-top", "margin-bottom"] {
            b.set_property(side, 20i32)
        }
        let scroll = gtk::ScrolledWindow::builder().child(&b).build();
        d.set_child(Some(&scroll));
        heading(&b, title);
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
        button(&b, "Cancelar", cb!(d=>d.close())).grab_focus();
        primary(&b, verb, cb!(d=>{d.close();f()}));
        d.present()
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
