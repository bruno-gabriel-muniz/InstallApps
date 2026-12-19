use super::*;
type Queue = Rc<RefCell<Vec<Id>>>;
fn title(m: &Model, id: Id, groups: bool) -> String {
    if groups {
        m.groups.iter().find(|g| g.id == id).map(|g| g.name.clone())
    } else {
        m.scripts
            .iter()
            .find(|s| s.id == id)
            .map(|s| s.head.content.name.clone())
    }
    .unwrap_or_default()
}
fn draw(u: &Ui, b: &Panel, q: &Queue, groups: bool, dirty: &Rc<Cell<bool>>) {
    clear(b);
    let ids = q.borrow().clone();
    if ids.is_empty() {
        label(
            b,
            if groups {
                "Marque grupos para montar uma sequência."
            } else {
                "Adicione scripts disponíveis."
            },
        );
    }
    for (i, id) in ids.iter().enumerate() {
        let current = *id;
        let c = card(b);
        drag(&c, b, u, q, groups, dirty, i);
        heading(&c, &format!("{}. {}", i + 1, title(&u.data(), *id, groups)));
        let r = row();
        // GtkFlowBox não avança por Tab quando a primeira ação está desabilitada.
        c.append(&r);
        for (offset, name) in [
            (-1, "Subir"),
            (1, "Descer"),
            (
                0,
                if groups {
                    "Remover da seleção"
                } else {
                    "Retirar"
                },
            ),
        ] {
            let j = i.saturating_add_signed(offset);
            let weak = b.downgrade();
            let w = button(
                if groups && offset == 0 { &c } else { &r },
                name,
                cb!(u,q,dirty=>{
                if groups && offset==0 && let Some(mark)=find(&u.body.clone().upcast(),&format!("group-{current}")).and_downcast::<gtk::CheckButton>() {mark.grab_focus();mark.set_active(false);return}
                if offset==0{
                    let mark=u.frames.borrow().last().and_then(|f|f.details.control(&format!("member-{current}"))).and_downcast::<gtk::CheckButton>();
                    if let Some(mark)=mark{mark.set_active(false);}else{return;}
                }else{q.borrow_mut().swap(i,j);}
                dirty.set(true);
                if let Some(panel)=weak.upgrade(){
                draw(&u,&panel,&q,groups,&dirty);
                let pos=j.min(q.borrow().len().saturating_sub(1));
                if let Some(w)=find(&panel.upcast(),&format!("move{pos}")){w.grab_focus();}
                u.say(&format!("Sequência atualizada · posição {}",pos+1));
                }
                }),
            );
            if offset == 0 {
                w.set_widget_name(&format!("move{i}"))
            }
            if offset != 0 && (i == j || j >= ids.len()) {
                w.set_sensitive(false);
                w.set_label(if offset < 0 { "Primeiro" } else { "Último" })
            }
            if offset != 0 && w.is_sensitive() {
                let keys = gtk::EventControllerKey::new();
                let trigger = w.downgrade();
                let direction = if offset < 0 {
                    gtk::gdk::Key::Up
                } else {
                    gtk::gdk::Key::Down
                };
                keys.connect_key_pressed(move |_, key, _, mods| {
                    if mods.contains(gtk::gdk::ModifierType::ALT_MASK)
                        && key == direction
                        && let Some(button) = trigger.upgrade()
                    {
                        button.emit_clicked();
                        return glib::Propagation::Stop;
                    }
                    glib::Propagation::Proceed
                });
                c.add_controller(keys);
            }
        }
    }
    if groups && !ids.is_empty() {
        let m = u.data();
        let mut unique = std::collections::HashSet::new();
        let duplicate = ids
            .iter()
            .filter_map(|id| m.groups.iter().find(|g| g.id == *id))
            .flat_map(|g| g.scripts.iter())
            .filter(|id| !unique.insert(**id))
            .count();
        label(
            b,
            &format!(
                "{} · {}. Vale a primeira ocorrência.",
                count_label(unique.len(), "script"),
                count_label(duplicate, "duplicata")
            ),
        );
    }
}
pub fn groups(u: &Ui) {
    let b = u.page(
        "Grupos",
        "Marque um ou mais grupos. A fila segue a ordem de seleção.",
    );
    Command::New.bind(primary(&b.header, "Novo grupo", cb!(u=>edit(&u,None))));
    let search = entry(&b, "Pesquisar", "");
    search.set_widget_name("search");
    let q: Queue = Rc::default();
    let queue = col();
    let flag: Rc<Cell<bool>> = Rc::default();
    let m = u.data();
    if m.groups.is_empty() {
        label(&b, "Use Novo grupo para organizar seus scripts.");
    }
    for g in m.groups.clone() {
        let c = u.filterable_card(&b);
        let w = check(
            &c,
            &format!("{} · {}", g.name, count_label(g.scripts.len(), "script")),
            false,
        );
        let id = g.id;
        w.set_widget_name(&format!("group-{id}"));
        let names = g
            .scripts
            .iter()
            .map(|s| title(&m, *s, false))
            .collect::<Vec<_>>()
            .join(" → ");
        label(
            &c,
            if names.is_empty() {
                "Edite para adicionar scripts."
            } else {
                &names
            },
        );
        let r = row();
        Command::Rename.bind(button(
            &r,
            "Editar grupo",
            cb!(u,g=>edit(&u,Some(g.clone()))),
        ));
        let side = u.details(&r, "Detalhes do grupo");
        wrap_actions(&c, &r);
        side.identify(&g.name);
        label(
            &side,
            &format!(
                "{} s por script · o plano mantém a primeira ocorrência.",
                m.settings.timeout_secs
            ),
        );
        for (i, member) in g.scripts.iter().enumerate() {
            if let Some(script) = m.scripts.iter().find(|s| s.id == *member) {
                label(
                    &side,
                    &format!("{}. {}", i + 1, editor::details(&script.head.content)),
                );
            }
        }
        actions(side.actions(), |r| {
            button(r, "Editar ordem", cb!(u,g=>edit(&u,Some(g.clone()))));
            button(
                r,
                "Excluir grupo",
                cb!(u,g=>u.confirm(&format!("Excluir {}? Os scripts serão preservados.",g.name),"Excluir",cb!(u=>u.change(Change::RemoveGroup(id),|u|u.reset(2))))),
            );
        });
        let render = cb!(u,queue,q,flag=>draw(&u,&queue,&q,true,&flag));
        let order = q.clone();
        w.connect_toggled(move |w| {
            order.borrow_mut().retain(|x| *x != id);
            if w.is_active() {
                order.borrow_mut().push(id)
            }
            render()
        });
        search.connect_changed(move |e| {
            c.set_visible(g.name.to_lowercase().contains(&e.text().to_lowercase()))
        });
    }
    heading(&b, "Fila de grupos");
    b.append(&queue);
    draw(u, &queue, &q, true, &flag);
    Command::Review.bind(button(
        b.actions(),
        "Revisar instalação",
        cb!(u=>{
        let ids=q.borrow().iter().flat_map(|id|m.groups.iter().find(|g|g.id==*id).unwrap().scripts.clone()).collect();
        review::plan(&u,ids)
        }),
    ));
}
pub fn edit(u: &Ui, g: Option<Group>) {
    let b = u.page(
        "Organizar grupo",
        "Adicione cada script uma vez. Use Alt+↑, Alt+↓ ou arraste para ordenar.",
    );
    let n = entry(&b, "Nome do grupo", g.as_ref().map_or("", |g| &g.name));
    n.grab_focus();
    b.identify_entry(&n);
    let id = g.as_ref().map_or_else(Id::new_v4, |g| g.id);
    let q = Rc::new(RefCell::new(g.map_or_else(Vec::new, |g| g.scripts)));
    let commands = row();
    let save = primary(
        &commands,
        "Salvar grupo",
        cb!(u,q=>u.change(Change::PutGroup(Group{id,name:n.text().into(),scripts:q.borrow().clone()}),|u|u.reset(2))),
    );
    let dirty = u.watch(&save);
    let side = u.split(&b, "Selecionar scripts");
    let search = entry(&side, "Buscar", "");
    search.set_widget_name("search");
    heading(&b, "Ordem de instalação");
    let out = col();
    b.append(&out);
    draw(u, &out, &q, false, &dirty);
    if u.data().scripts.is_empty() {
        label(&side, "Crie um script para adicioná-lo ao grupo.");
    }
    for s in u.data().scripts.clone() {
        let id = s.id;
        let name = s.head.content.name;
        let member = check(
            &side,
            &format!("Incluir · {name}"),
            q.borrow().contains(&id),
        );
        member.set_widget_name(&format!("member-{id}"));
        let render = cb!(u,q,out,dirty=>{
            dirty.set(true);
            draw(&u,&out,&q,false,&dirty);
        });
        let order = q.clone();
        member.connect_toggled(move |w| {
            order.borrow_mut().retain(|v| *v != id);
            if w.is_active() {
                order.borrow_mut().push(id);
            }
            render();
        });
        search.connect_changed(move |e| {
            member.set_visible(name.to_lowercase().contains(&e.text().to_lowercase()))
        });
    }
    button(&commands, "Cancelar", cb!(u=>u.back()));
    wrap_actions(b.actions(), &commands);
}
pub fn add(u: &Ui, ids: Vec<Id>) {
    if ids.is_empty() {
        u.say("Marque pelo menos um script.");
        return;
    }
    let b = u.context_form(
        "Adicionar a grupo",
        "A primeira ocorrência de cada script é preservada.",
    );
    let m = u.data();
    let mut names = vec!["Criar grupo"];
    names.extend(m.groups.iter().map(|g| g.name.as_str()));
    let pick = choice(&b, "Grupo", &names, 0);
    let name = entry(&b, "Nome do novo grupo", "");
    name.grab_focus();
    let commands = row();
    button(&commands, "Cancelar", cb!(u=>u.back()));
    primary(
        &commands,
        "Adicionar ao fim",
        cb!(u=>{
        let mut group=m.groups.get((pick.selected() as usize).wrapping_sub(1)).cloned().unwrap_or_else(||Group{id:Id::new_v4(),name:name.text().into(),scripts:vec![]});
        let before=group.scripts.len();
        for id in &ids{if !group.scripts.contains(id){group.scripts.push(*id)}}
        let n=group.scripts.len()-before;let skipped=ids.len()-n;
        u.change(Change::PutGroup(group),move|u|{u.reset(2);u.say(&format!("{n} adicionados · {skipped} duplicados."))})
        }),
    );
    wrap_actions(b.actions(), &commands);
}
/// O arraste não transporta nomes nem caminhos. Aceita apenas itens da fila.
fn drag(c: &Panel, b: &Panel, u: &Ui, q: &Queue, groups: bool, dirty: &Rc<Cell<bool>>, i: usize) {
    let source = gtk::DragSource::new();
    source.set_actions(gtk::gdk::DragAction::MOVE);
    let id = q.borrow()[i].to_string();
    source
        .connect_prepare(move |_, _, _| Some(gtk::gdk::ContentProvider::for_value(&id.to_value())));
    c.add_controller(source);
    let target = gtk::DropTarget::new(String::static_type(), gtk::gdk::DragAction::MOVE);
    let panel = b.downgrade();
    let (u, q, dirty) = (u.clone(), q.clone(), dirty.clone());
    target.connect_drop(move |_, value, _, _| {
        let Some(id) = value
            .get::<String>()
            .ok()
            .and_then(|s| Id::parse_str(&s).ok())
        else {
            return false;
        };
        let Some(b) = panel.upgrade() else {
            return false;
        };
        if !relocate(&mut q.borrow_mut(), id, i) {
            return false;
        }
        dirty.set(true);
        draw(&u, &b, &q, groups, &dirty);
        if let Some(w) = find(&b.upcast(), &format!("move{i}")) {
            w.grab_focus();
        }
        u.say(&format!("Sequência atualizada · posição {}", i + 1));
        true
    });
    c.add_controller(target);
}
fn relocate(order: &mut Vec<Id>, id: Id, to: usize) -> bool {
    if to >= order.len() {
        return false;
    }
    let Some(from) = order.iter().position(|v| *v == id) else {
        return false;
    };
    order.remove(from);
    order.insert(to, id);
    true
}
#[test]
fn move_only_selected() {
    let mut order: Vec<_> = (1..=3).map(Id::from_u128).collect();
    assert!(!relocate(&mut order, Id::nil(), 1));
    assert!(relocate(&mut order, Id::from_u128(3), 0));
    assert_eq!(order, [3, 1, 2].map(Id::from_u128));
}
