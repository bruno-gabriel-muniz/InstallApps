//! Comandos da janela. Os atalhos de edição ficam a cargo do GTK.
use super::*;

pub const GUIDE: &str = "Alt+1…7 abre as seções de Início a Preferências. Alt+8 abre Explorar. Ctrl+, abre Preferências. F1 e Ctrl+/ ou Ctrl+? abrem esta ajuda. Ctrl+F busca. Tab e Shift+Tab percorrem controles. F6 e Shift+F6 alternam áreas. Esc fecha o painel ou volta. Alt+← volta. Enter ativa e Espaço marca. Ctrl+N cria, Ctrl+S salva, F2 edita o nome do item em foco e F5 atualiza. Ctrl+Enter revisa a seleção. Ctrl+Shift+A abre o pedido à IA. Ctrl+Shift+P alterna detalhes. Alt+↑ e Alt+↓ ordenam a fila. Ctrl+A seleciona tudo. Ctrl+C, Ctrl+X e Ctrl+V copiam, recortam e colam. Ctrl+Z desfaz e Ctrl+Shift+Z refaz (Ctrl+Y quando aceito pelo campo). Ctrl+Q sai.";

// Nenhum comando deste catálogo aceita um botão de confirmação ou execução.
#[derive(Clone, Copy)]
pub enum Command {
    New,
    Review,
    Ask,
    Rename,
    Refresh,
}
impl Command {
    fn binding(self) -> (&'static str, &'static str, &'static str) {
        match self {
            Self::New => ("new", "<Control>n", "Ctrl+N"),
            Self::Review => ("review", "<Control>Return", "Ctrl+Enter"),
            Self::Ask => ("ask", "<Control><Shift>a", "Ctrl+Shift+A"),
            Self::Rename => ("rename", "F2", "F2"),
            Self::Refresh => ("refresh", "F5", "F5"),
        }
    }
    pub fn bind(self, w: Button) {
        let (name, _, key) = self.binding();
        w.set_widget_name(name);
        let tip = w.tooltip_text().unwrap_or_default();
        if !tip.contains(key) {
            w.set_tooltip_text(Some(&format!("{key} · {tip}")));
        }
    }
    pub fn bind_editor_review(w: Button) {
        Self::Review.bind(w.clone());
        w.set_widget_name("editor-review");
    }
    fn invoke(self, u: &Ui) {
        let root = u.body.clone().upcast();
        let scope = if matches!(self, Self::Rename) {
            let mut node = gtk::prelude::GtkWindowExt::focus(&u.win);
            loop {
                let Some(w) = node else { return };
                if w.has_css_class("card") && w.is_ancestor(&root) {
                    break w;
                }
                node = w.parent();
            }
        } else {
            root
        };
        let name = self.binding().0;
        let central = || find(&scope, name).and_downcast::<Button>();
        let contextual = || {
            u.frames
                .borrow()
                .last()?
                .details
                .control(name)
                .and_downcast::<Button>()
        };
        let active = |button: &Button| button.is_sensitive() && button.is_mapped();
        let focus_in_context = gtk::prelude::GtkWindowExt::focus(&u.win)
            .is_some_and(|w| w.is_ancestor(&u.context_panel));
        let button = if matches!(self, Self::Review) && focus_in_context {
            contextual()
                .filter(active)
                .or_else(|| central().filter(active))
        } else {
            central()
                .filter(active)
                .or_else(|| contextual().filter(active))
        };
        let editor_review = || {
            if !matches!(self, Self::Review) {
                return None;
            }
            u.frames
                .borrow()
                .last()?
                .details
                .control("editor-review")
                .and_downcast::<Button>()
                .filter(|w| w.get_visible() && w.is_sensitive())
        };
        if let Some(button) = button.or_else(editor_review) {
            button.emit_clicked();
        } else if matches!(self, Self::Refresh)
            && u.section.get() != 6
            && u.frames.borrow().len() == 1
            && u.model.borrow().is_some()
            && !u.dirty()
            && u.running.borrow().is_none()
        {
            let profile = u.data().profile.id;
            u.update(move |a| a.open(profile), |u| u.reset(u.section.get()));
        }
    }
}

pub(super) fn install(u: &Ui, help: Button) {
    use Command::*;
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
    action("help", &["F1"], Box::new(cb!(u=>help::show(&u))));
    action(
        "shortcuts",
        &["<Control>question", "<Control>slash"],
        Box::new(cb!(u=>help::shortcuts(&u))),
    );
    help.set_action_name(Some("win.help"));
    for i in MENU {
        let name = NAV[i];
        let id = format!("page{i}");
        action(
            &id,
            &[&format!("<Alt>{}", i + 1)],
            Box::new(cb!(u=>if u.model.borrow().is_some(){u.go(i)})),
        );
        let w = Button::with_label(name);
        if let Some(l) = w.child().and_downcast::<gtk::Label>() {
            l.set_xalign(0.);
        }
        describe(&w, name);
        w.set_action_name(Some(&format!("win.{id}")));
        u.nav.append(&w);
    }

    for cmd in [New, Review, Ask, Rename, Refresh] {
        let (name, key, _) = cmd.binding();
        action(name, &[key], Box::new(cb!(u=>cmd.invoke(&u))));
    }
    action("back", &["<Alt>Left"], Box::new(cb!(u=>u.back())));
    action(
        "escape",
        &["Escape"],
        Box::new(cb!(u=>{
            let mut node=gtk::prelude::GtkWindowExt::focus(&u.win);
            while let Some(w)=node {
                if w.widget_name()=="text-search" && let Some(btn)=find(&w,"close-search").and_downcast::<Button>(){
                    btn.emit_clicked();
                    return;
                }
                node=w.parent();
            }
            if u.context_panel.is_visible(){
                u.close_details();
                return;
            }
            if let Some(w)=find(u.body.upcast_ref(),"search").and_downcast::<Entry>()
                && w.has_css_class("catalog-search"){
                // A janela compacta pode ocultar uma ficha ainda selecionada.
                if u.context_panel.get_visible() {
                    u.close_details();
                    return;
                }
                if !w.text().is_empty(){
                    w.set_text("");
                    w.grab_focus();
                    return;
                }
            }
            u.back();
        })),
    );
    action(
        "preferences",
        &["<Control>comma"],
        Box::new(cb!(u=>if u.model.borrow().is_some(){u.go(6)})),
    );
    action(
        "advanced",
        &["<Control><Shift>p"],
        Box::new(cb!(u=>u.toggle_details())),
    );
    action(
        "find",
        &["<Control>f"],
        Box::new(cb!(u=>{
            if let Some(v)=gtk::prelude::GtkWindowExt::focus(&u.win).and_downcast::<gtk::TextView>(){
                find_text(&v);
            }else if u.context_panel.is_visible() && let Some(w)=find(u.context_panel.upcast_ref(),"search"){
                w.grab_focus();
            }else if let Some(w)=find(u.body.upcast_ref(),"search"){
                if !u.body.is_visible(){u.close_details()}
                w.grab_focus();
            }
        })),
    );
    action(
        "save",
        &["<Control>s"],
        Box::new(cb!(u=>{
            let w=u.frames.borrow().last().and_then(|f|f.save.clone());
            if let Some(w)=w.filter(|w|w.is_sensitive()){w.emit_clicked()}
        })),
    );
    for (key, reverse) in [("F6", false), ("<Shift>F6", true)] {
        action(
            if reverse { "previous" } else { "next" },
            &[key],
            Box::new(cb!(u=>cycle(&u,reverse))),
        );
    }
}
fn cycle(u: &Ui, reverse: bool) {
    let current = gtk::prelude::GtkWindowExt::focus(&u.win);
    let mut regions: Vec<&gtk::Widget> = vec![
        u.profile.upcast_ref(),
        u.nav.upcast_ref(),
        u.body.upcast_ref(),
        u.context_panel.upcast_ref(),
    ];
    if u.menu.is_visible() {
        regions[1] = u.menu.upcast_ref();
    }
    if reverse {
        regions.reverse();
    }
    let i = regions
        .iter()
        .position(|r| {
            current
                .as_ref()
                .is_some_and(|f| f == *r || f.is_ancestor(*r))
        })
        .unwrap_or(0);
    for r in regions.iter().cycle().skip(i + 1).take(regions.len()) {
        if r.is_visible() && (r.grab_focus() || r.child_focus(gtk::DirectionType::TabForward)) {
            break;
        }
    }
}
