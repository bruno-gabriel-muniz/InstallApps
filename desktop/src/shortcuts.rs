//! Comandos da janela. Os atalhos de edição ficam a cargo do GTK.
use super::*;

pub(super) fn install(u: &Ui, help: Button) {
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
    for (i, name) in NAV.iter().enumerate() {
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

    action(
        "new",
        &["<Control>n"],
        Box::new(cb!(u=>{
        if u.model.borrow().is_some(){u.guard(cb!(u=>match u.section.get(){2=>groups::edit(&u,None),3=>profiles::agent(&u,None),5=>profiles::name(&u,None),_=>editor::edit(&u,None,None)}))}
        })),
    );
    action("back", &["<Alt>Left"], Box::new(cb!(u=>u.back())));
    action(
        "escape",
        &["Escape"],
        Box::new(cb!(u=>{
            if u.context_panel.is_visible(){u.close_details()}else{u.back()}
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
            if let Some(w)=find(u.body.upcast_ref(),"search"){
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
