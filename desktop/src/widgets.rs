use super::*;
use gtk::accessible::Property;

pub fn col() -> Panel {
    Panel::new(gtk::Orientation::Vertical, 12)
}
pub fn row() -> Panel {
    Panel::new(gtk::Orientation::Horizontal, 8)
}
/// Ações conservam largura natural e passam para a linha seguinte quando necessário.
pub fn actions(parent: &Panel, build: impl FnOnce(&Panel)) {
    let items = row();
    build(&items);
    wrap_actions(parent, &items);
}
pub fn wrap_actions(parent: &Panel, items: &Panel) -> gtk::FlowBox {
    let flow = gtk::FlowBox::builder()
        .selection_mode(gtk::SelectionMode::None)
        .min_children_per_line(1)
        .max_children_per_line(12)
        .column_spacing(4)
        .row_spacing(4)
        .hexpand(false)
        .build();
    while let Some(w) = items.first_child() {
        items.remove(&w);
        flow.insert(&w, -1);
        if let Some(child) = w.parent() {
            child.set_focusable(false);
        }
    }
    parent.append(&flow);
    flow
}
pub fn card(parent: &Panel) -> Panel {
    let b = col();
    b.add_css_class("card");
    parent.append(&b);
    b
}
pub fn clear(b: &Panel) {
    while let Some(w) = b.first_child() {
        b.remove(&w)
    }
}
pub fn label(b: &Panel, s: &str) -> gtk::Label {
    let l = gtk::Label::new(Some(s));
    l.set_xalign(0.);
    l.set_wrap(true);
    l.set_wrap_mode(gtk::pango::WrapMode::WordChar);
    l.set_max_width_chars(60);
    b.append(&l);
    l
}
pub fn heading(b: &Panel, s: &str) {
    label(b, s).add_css_class("brand")
}
pub fn describe(w: &impl IsA<gtk::Widget>, s: &str) {
    let tip = help::hint(s);
    w.set_tooltip_text(Some(&tip));
    w.as_ref()
        .update_property(&[Property::Label(s), Property::Description(&tip)]);
}
pub fn button(b: &Panel, s: &str, f: impl Fn() + 'static) -> Button {
    let w = compact(s);
    w.connect_clicked(move |_| f());
    b.append(&w);
    w
}
pub fn compact(s: &str) -> Button {
    let w = Button::with_label(s);
    w.set_hexpand(false);
    w.set_valign(gtk::Align::Center);
    w.set_halign(gtk::Align::Start);
    if ["Excluir", "Arquivar", "Apagar", "Descartar", "Interromper"]
        .iter()
        .any(|v| s.starts_with(v))
    {
        w.add_css_class("destructive");
    }
    if s.chars().count() > 30
        && let Some(l) = w.child().and_downcast::<gtk::Label>()
    {
        l.set_wrap(true);
        l.set_wrap_mode(gtk::pango::WrapMode::WordChar);
        l.set_max_width_chars(42);
    }
    describe(&w, s);
    w
}
pub fn primary(b: &Panel, s: &str, f: impl Fn() + 'static) -> Button {
    let w = button(b, s, f);
    w.add_css_class("primary");
    w
}
pub fn entry(b: &Panel, s: &str, value: &str) -> Entry {
    let l = label(b, s);
    let w = Entry::new();
    w.set_text(value);
    if !matches!(
        s,
        "Descrição" | "Destino da cópia" | "Arquivo do perfil" | "Preferências e restrições"
    ) {
        w.set_halign(gtk::Align::Start);
        let width = if s.starts_with("Tempo máximo") {
            8
        } else if s.starts_with("Buscar") || s == "Pesquisar" {
            38
        } else {
            26
        };
        w.set_max_width_chars(width);
    }
    describe(&w, s);
    l.set_mnemonic_widget(Some(&w));
    b.append(&w);
    w
}
pub fn check(b: &Panel, s: &str, active: bool) -> gtk::CheckButton {
    let w = gtk::CheckButton::with_label(s);
    w.set_active(active);
    if let Some(l) = w.last_child().and_downcast::<gtk::Label>() {
        l.set_wrap(true);
        l.set_wrap_mode(gtk::pango::WrapMode::WordChar);
    }
    describe(&w, s);
    b.append(&w);
    w
}
pub fn choice(b: &Panel, s: &str, items: &[&str], i: usize) -> gtk::DropDown {
    let l = label(b, s);
    let w = gtk::DropDown::from_strings(items);
    w.set_selected(i as u32);
    w.set_halign(gtk::Align::Start);
    describe(&w, s);
    l.set_mnemonic_widget(Some(&w));
    b.append(&w);
    w
}
pub fn area(b: &Panel, s: &str, value: &str, editable: bool) -> gtk::TextView {
    let l = label(b, s);
    let w = gtk::TextView::builder()
        .editable(editable)
        .accepts_tab(false)
        .monospace(true)
        .wrap_mode(gtk::WrapMode::WordChar)
        .build();
    w.buffer().set_text(value);
    w.buffer().set_enable_undo(true);
    describe(&w, s);
    l.set_mnemonic_widget(Some(&w));
    let scroll = gtk::ScrolledWindow::builder()
        .child(&w)
        .min_content_height(match s {
            "Escrever código Bash" | "Código" | "Solicitação completa" => 280,
            "Saída ampliada" => 420,
            _ if editable => 154,
            _ => 110,
        })
        .hexpand(true)
        .build();
    b.append(&scroll);
    w
}
pub fn text(w: &gtk::TextView) -> String {
    let b = w.buffer();
    b.text(&b.start_iter(), &b.end_iter(), true).into()
}
pub fn copy(s: &str) {
    gtk::gdk::Display::default()
        .unwrap()
        .clipboard()
        .set_text(s)
}
pub fn count_label(n: usize, singular: &str) -> String {
    format!("{n} {singular}{}", if n == 1 { "" } else { "s" })
}
pub fn time(t: i64) -> String {
    glib::DateTime::from_unix_local(t)
        .and_then(|d| d.format("%d/%m/%Y %H:%M:%S"))
        .map(|s| s.to_string())
        .unwrap_or_else(|_| "Data desconhecida".into())
}
fn palette(t: Theme) -> &'static str {
    match t {
        Theme::Graphite => {
            "101216 1C2128 F3F6FA ADB5BF 81D6BA 10251E FF9B97 14171B 292F37 39414B E9B872"
        }
        Theme::Paper => {
            "EAE6DD FCFBF8 292824 68655F 174EAB FFFFFF A71F32 F4F1EA E5E0D6 CCC6BB 77511C"
        }
        Theme::Ocean => {
            "071B2A 15384C EEF8FF B0C8D5 E9B872 302313 FFAAA3 102A3B 101418 35586B E9B872"
        }
    }
}
pub fn theme(css: &gtk::CssProvider, t: Theme) {
    if gtk::Settings::default()
        .and_then(|s| s.gtk_theme_name())
        .is_some_and(|s| s.to_ascii_lowercase().contains("highcontrast"))
    {
        css.load_from_data("");
        return;
    }
    let colors = palette(t);
    let vars: String = [
        "bg", "surface", "fg", "muted", "accent", "on", "err", "context", "card", "line", "warn",
    ]
    .iter()
    .zip(colors.split_whitespace())
    .map(|(name, c)| format!("@define-color {name} #{c};\n"))
    .collect();
    css.load_from_data(&(vars + include_str!("style.css")));
}
pub fn host(h: &Host) -> String {
    format!(
        "{} {} · {}{}{}\n{}",
        h.distro,
        h.version,
        h.arch,
        if h.container { " · Em contêiner" } else { "" },
        if h.immutable { " · Imutável" } else { "" },
        h.managers.join(", ")
    )
}
pub fn target(d: Destination) -> &'static str {
    match d {
        Destination::Direct => "Ambiente atual",
        Destination::Distrobox => "Distrobox",
    }
}
pub fn status(s: Status) -> &'static str {
    match s {
        Status::Pending => "Pendente",
        Status::Running => "Em andamento",
        Status::Succeeded => "Concluída",
        Status::Failed => "Falhou",
        Status::Skipped => "Ignorada",
        Status::Cancelled => "Cancelada",
        Status::TimedOut => "Tempo esgotado",
        Status::Interrupted => "Interrompida",
    }
}
pub fn diff(old: &str, new: &str) -> String {
    use similar::{ChangeTag, TextDiff};
    TextDiff::from_lines(old, new)
        .iter_all_changes()
        .map(|c| {
            format!(
                "{} {}",
                match c.tag() {
                    ChangeTag::Delete => "- retirada",
                    ChangeTag::Insert => "+ adicionada",
                    _ => "  ",
                },
                c
            )
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    fn luminance(hex: &str) -> f64 {
        let channel = |i| {
            let c = u8::from_str_radix(&hex[i..i + 2], 16).unwrap() as f64 / 255.;
            if c <= 0.04045 {
                c / 12.92
            } else {
                ((c + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * channel(0) + 0.7152 * channel(2) + 0.0722 * channel(4)
    }
    #[test]
    fn contrast() {
        for theme in [Theme::Graphite, Theme::Paper, Theme::Ocean] {
            let l: Vec<_> = palette(theme).split_whitespace().map(luminance).collect();
            for (fg, bg) in [
                (2, 0),
                (2, 1),
                (3, 0),
                (3, 1),
                (4, 0),
                (4, 1),
                (5, 4),
                (6, 0),
                (6, 1),
                (2, 7),
                (2, 8),
                (4, 7),
                (4, 8),
                (10, 1),
                (10, 7),
            ] {
                let ratio = (l[fg].max(l[bg]) + 0.05) / (l[fg].min(l[bg]) + 0.05);
                assert!(ratio >= 4.5, "{theme:?} {fg}/{bg}: {ratio}");
            }
        }
    }
}
