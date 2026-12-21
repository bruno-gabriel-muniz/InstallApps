//! Painéis pertencem ao quadro. Apenas o painel aberto é montado na janela.
use super::*;

/// Cada coluna tem uma única área rolável entre título e ações.
/// Os controles de navegação pertencem ao quadro, assim como o formulário.
#[derive(Clone)]
pub(super) struct Page {
    pub root: Panel,
    pub header: Panel,
    actions: Panel,
    content: Panel,
    scroll: gtk::ScrolledWindow,
    item: gtk::Label,
}
impl std::ops::Deref for Page {
    type Target = Panel;
    fn deref(&self) -> &Panel {
        &self.content
    }
}
impl Page {
    pub fn new(title: &str) -> Self {
        let root = col();
        root.set_spacing(0);
        let header = row();
        header.add_css_class("panel-header");
        let headings = col();
        headings.set_spacing(2);
        headings.set_hexpand(true);
        headings.set_valign(gtk::Align::Center);
        header.append(&headings);
        let text = label(&headings, title);
        text.add_css_class("title");
        text.set_lines(2);
        text.set_ellipsize(gtk::pango::EllipsizeMode::End);
        text.set_tooltip_text(Some(title));
        let item = label(&headings, "");
        item.add_css_class("muted");
        item.set_wrap(false);
        item.set_ellipsize(gtk::pango::EllipsizeMode::End);
        item.set_visible(false);
        root.append(&header);
        let content = col();
        for (edge, size) in [
            ("margin-start", 24),
            ("margin-end", 24),
            ("margin-top", 12),
            ("margin-bottom", 12),
        ] {
            content.set_property(edge, size);
        }
        let scroll = gtk::ScrolledWindow::builder()
            .hscrollbar_policy(gtk::PolicyType::External)
            .vexpand(true)
            .child(&content)
            .build();
        root.append(&scroll);
        let actions = col();
        actions.set_spacing(4);
        actions.set_visible(false);
        actions.add_css_class("panel-actions");
        root.append(&actions);
        Self {
            root,
            header,
            content,
            scroll,
            actions,
            item,
        }
    }
    pub(super) fn scroll(&self) -> gtk::Adjustment {
        self.scroll.vadjustment()
    }

    pub fn actions(&self) -> &Panel {
        self.actions.set_visible(true);
        &self.actions
    }
    pub fn identify(&self, name: &str) {
        self.item.set_text(name);
        self.item.set_tooltip_text(Some(name));
        self.item.set_visible(!name.is_empty());
    }
    pub fn identify_entry(&self, entry: &Entry) {
        self.identify(&entry.text());
        let item = self.item.clone();
        entry.connect_changed(move |e| {
            item.set_text(&e.text());
            item.set_tooltip_text(Some(&e.text()));
            item.set_visible(!e.text().is_empty());
        });
    }
}

#[derive(Default)]
pub(super) struct Details {
    pages: Vec<(Button, Page)>,
    selected: usize,
    open: bool,
    pub(super) form: bool,
}
impl Details {
    pub(super) fn control(&self, name: &str) -> Option<gtk::Widget> {
        let (_, page) = self.pages.get(self.selected)?;
        find(page.root.upcast_ref(), name)
    }
    pub(super) fn watch(&self, dirty: &Rc<Cell<bool>>) {
        for (_, page) in &self.pages {
            watch(page.root.upcast_ref(), dirty);
        }
    }
}

impl Ui {
    pub(super) fn remove_results(&self, parent: &Panel, results: &[Button]) {
        if results.iter().any(|w| w.has_css_class("selected")) {
            self.clear_selection();
        }
        let mut frames = self.frames.borrow_mut();
        let details = &mut frames.last_mut().unwrap().details;
        details.pages.truncate(details.pages.len() - results.len());
        for item in results {
            parent.remove(item);
        }
    }
    pub(super) fn layout(&self, width: i32, open_panel: bool) {
        let active = self.model.borrow().is_some();
        // Ao reduzir a janela, mantenha o lado em edição. A outra coluna
        // continua montada para voltar com a mesma seleção e rolagem.
        let mounted = self.context_panel.get_visible();
        let compact = width < 1040
            && mounted
            && (open_panel
                || self.slot.get_visible()
                    && !gtk::prelude::GtkWindowExt::focus(&self.win)
                        .is_some_and(|w| w.is_ancestor(&self.body)));
        self.body.set_visible(!compact);
        self.slot
            .set_visible(compact || (width >= 1040 && (active || mounted)));
        if active {
            self.body.add_css_class("surface");
        }
        self.nav_scroll
            .set_visible(active && width >= 860 && !compact);
        self.menu
            .set_visible(active && !self.nav_scroll.is_visible());
    }

    /// Mantém os campos editáveis e a rolagem inclusive na volta de outra página.
    pub(super) fn details(&self, parent: &Panel, title: &str) -> Page {
        self.detail_control(parent, title).1
    }
    pub(super) fn result(&self, parent: &Panel, title: &str, subtitle: &str) -> (Button, Page) {
        let (opener, page) = self.detail_control(parent, title);
        opener.set_halign(gtk::Align::Fill);
        opener.add_css_class("result");
        let text = col();
        text.set_spacing(4);
        let name = label(&text, title);
        name.add_css_class("brand");
        label(&text, subtitle).add_css_class("muted");
        let card = row();
        text.set_hexpand(true);
        card.append(&text);
        let arrow = label(&card, "›");
        arrow.add_css_class("brand");
        opener.connect_css_classes_notify(move |w| {
            arrow.set_text(if w.has_css_class("selected") {
                "✓"
            } else {
                "›"
            });
        });
        opener.set_child(Some(&card));
        opener.update_relation(&[gtk::accessible::Relation::LabelledBy(&[name.upcast_ref()])]);
        (opener, page)
    }
    fn detail_control(&self, parent: &Panel, title: &str) -> (Button, Page) {
        let u = self;
        let index = self.frames.borrow().last().unwrap().details.pages.len();
        let opener = button(parent, title, cb!(u=>u.open_details(index)));
        opener.set_tooltip_text(Some(&format!("{title} · Ctrl+Shift+P alterna o painel")));
        let page = Page::new(title);
        button(&page.header, "Fechar", cb!(u=>u.close_details()));
        self.frames
            .borrow_mut()
            .last_mut()
            .unwrap()
            .details
            .pages
            .push((opener.clone(), page.clone()));
        (opener, page)
    }

    /// Área complementar montada de início no desktop. Em janela estreita o
    /// mesmo botão alterna a página sem reconstruir o formulário.
    pub(super) fn split(&self, parent: &Panel, title: &str) -> Page {
        let panel = self.details(parent, title);
        if self.win.width() >= 1040 {
            let index = self.frames.borrow().last().unwrap().details.pages.len() - 1;
            self.mount_details(index, false);
        }
        panel
    }
    /// O quadro temporário compartilha a lista de origem, sem editar seus dados.
    pub(super) fn context_form(&self, title: &str, subtitle: &str) -> Page {
        if self.model.borrow().is_none() {
            let page = self.page(title, subtitle);
            page.set_halign(gtk::Align::Center);
            page.set_valign(gtk::Align::Center);
            page.add_css_class("card");
            return page;
        }
        let previous = self.frames.borrow().last().unwrap().root.clone();
        self.page(title, "");
        clear(&self.body);
        previous.set_sensitive(false);
        self.body.append(&previous);
        {
            let mut frames = self.frames.borrow_mut();
            let frame = frames.last_mut().unwrap();
            frame.root = previous;
            frame.details.form = true;
        }
        let panel = self.details(&col(), title);
        if !subtitle.is_empty() {
            label(&panel, subtitle).add_css_class("muted");
        }
        self.open_details(0);
        panel
    }
    pub(super) fn detach_details(&self) {
        self.context_panel.set_visible(false);
        clear(&self.context_panel);
        self.layout(self.win.width(), false);
    }
    /// Um filtro pode ocultar o item em detalhe sem alterar as marcas do lote.
    pub(super) fn filterable_card(&self, parent: &Panel) -> Panel {
        let item = card(parent);
        let u = self.clone();
        item.connect_visible_notify(move |card| {
            if card.get_visible() {
                return;
            }
            let selected = u.frames.borrow().last().is_some_and(|frame| {
                let d = &frame.details;
                d.open
                    && d.pages
                        .get(d.selected)
                        .is_some_and(|(w, _)| w.is_ancestor(card))
            });
            if selected {
                u.close_details();
            }
        });
        item
    }
    pub(super) fn close_details(&self) {
        if self.frames.borrow().last().is_some_and(|f| f.details.form) {
            self.back();
            return;
        }
        if let Some(w) = self.clear_selection().filter(|w| w.is_visible()) {
            w.grab_focus();
        }
    }
    /// A busca pode mudar com a ficha montada atrás da coluna compacta.
    /// Limpar a seleção nesse caso deve preservar o foco e o cursor no filtro.
    pub(super) fn clear_selection(&self) -> Option<Button> {
        let trigger = self.frames.borrow_mut().last_mut().and_then(|frame| {
            let d = &mut frame.details;
            if !d.open {
                return None;
            }
            d.open = false;
            if let Some((w, _)) = d.pages.get(d.selected) {
                highlight(w, false);
            }
            d.pages.get(d.selected).map(|(w, _)| w.clone())
        });
        if trigger.is_some() {
            self.detach_details();
        }
        trigger
    }
    pub(super) fn toggle_details(&self) {
        if self.context_panel.is_visible() {
            self.close_details();
        } else {
            let index = self.frames.borrow().last().and_then(|f| {
                let d = &f.details;
                d.pages
                    .iter()
                    .position(|(w, _)| w.has_focus())
                    .or_else(|| {
                        d.pages
                            .get(d.selected)
                            .filter(|(w, _)| w.is_visible())
                            .map(|_| d.selected)
                    })
                    .or_else(|| d.pages.iter().position(|(w, _)| w.is_visible()))
            });
            if let Some(i) = index {
                self.open_details(i);
            }
        }
    }
    pub(super) fn restore_details(&self) {
        let index = self
            .frames
            .borrow()
            .last()
            .and_then(|f| f.details.open.then_some(f.details.selected));
        if let Some(i) = index {
            self.mount_details(i, false);
        }
    }
    pub(super) fn show_first_detail(&self) {
        if self.win.width() >= 1040 {
            self.mount_details(0, false);
        }
    }
    pub(super) fn open_details(&self, index: usize) {
        self.mount_details(index, true)
    }
    fn mount_details(&self, index: usize, focus: bool) {
        let (trigger, page) = {
            let mut frames = self.frames.borrow_mut();
            let Some(frame) = frames.last_mut() else {
                return;
            };
            let d = &mut frame.details;
            let Some(pair) = d.pages.get(index).cloned() else {
                return;
            };
            if d.open
                && d.selected != index
                && let Some((w, _)) = d.pages.get(d.selected)
            {
                highlight(w, false);
            }
            d.open = true;
            d.selected = index;
            pair
        };
        let panel = &self.context_panel;
        clear(panel);
        highlight(&trigger, true);
        panel.append(&page.root);
        panel.set_visible(true);
        self.layout(self.win.width(), focus);
        if focus && !page.content.child_focus(gtk::DirectionType::TabForward) {
            page.header.child_focus(gtk::DirectionType::TabForward);
        }
    }
}

fn highlight(button: &Button, selected: bool) {
    button.update_state(&[gtk::accessible::State::Selected(Some(selected))]);
    let mut node = button.parent();
    while let Some(w) = node {
        if w.has_css_class("card") {
            if selected {
                w.add_css_class("active")
            } else {
                w.remove_css_class("active")
            }
            break;
        }
        node = w.parent();
    }
    if selected {
        button.add_css_class("selected")
    } else {
        button.remove_css_class("selected")
    }
}
