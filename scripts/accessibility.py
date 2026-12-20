"""Driver externo. Ações de teclado via X11 e observações via AT-SPI."""
import os
import signal
import subprocess
import time
import pyatspi as at
import gi
gi.require_version("Gdk","4.0")
from gi.repository import Gdk, GLib

desktop = at.Registry.getDesktop(0)
def nodes(root):
    yield root
    for w in root:
        if w is not None:
            yield from nodes(w)

def all_nodes():
    return list(nodes(desktop))

def wait(test, seconds=6):
    end = time.monotonic()+seconds
    while time.monotonic()<end:
        if app.poll() is not None:
            raise AssertionError("processo saiu")
        try:
            result = test()
            if result:
                return result
        except Exception as err:
            if isinstance(err, AssertionError):
                raise
        time.sleep(.02)
    dump()
    raise AssertionError("prazo esgotado")

def dump():
    print([(x.getRoleName(),x.name[:60],focus(x)) for x in all_nodes() if x.name or focus(x)],flush=True)

def focus(w):
    return w.getState().contains(at.STATE_FOCUSED)

def seen(name):
    return wait(lambda: next((w for w in all_nodes() if w.name==name),None))

def x(*args):
    subprocess.run(["xdotool",*args],check=True)

def key(name):
    x("key","--clearmodifiers",name)

def type_text(value):
    x("type","--delay","2","--",value)

def paste_text(clipboard,sample):
    clipboard.set(sample)
    key("ctrl+v")
    def pasted():
        while GLib.MainContext.default().iteration(False):
            pass
        return focused().queryText().getText(0,-1)==sample
    wait(pasted)

def launch():
    global app,window
    app=subprocess.Popen([os.environ["INSTALLAPPS_BIN"]],cwd=os.environ["XDG_RUNTIME_DIR"],start_new_session=True)
    wait(lambda: any(w.getRoleName()=="frame" for w in all_nodes()))
    def app_window():
        matches=subprocess.run(["xdotool","search","--onlyvisible","--name","InstallApps$"],
                               text=True,capture_output=True,check=False,timeout=2).stdout
        for candidate in matches.splitlines():
            pid=subprocess.run(["xdotool","getwindowpid",candidate], text=True,
                               capture_output=True,check=False,timeout=2).stdout.strip()
            if pid and os.getsid(int(pid))==app.pid:
                return candidate
    window=wait(app_window)

def stop_app(signum):
    try:
        os.killpg(app.pid,signum)
    except ProcessLookupError:
        pass
    app.wait(5)

def focused():
    return next((w for w in nodes(desktop) if focus(w)),None)

def go(name,root=None):
    for _ in range(70):
        w=wait(focused)
        if w.name==name and (root is None or any(w==candidate for candidate in nodes(root))):
            return w
        key("Tab")
        wait(lambda: not focus(w))
    dump()
    raise AssertionError("Sem foco em "+name)

def press(name,root=None):
    go(name,root)
    key("Return")

def mark(name):
    w=go(name)
    before=w.getState().contains(at.STATE_CHECKED)
    key("space")
    wait(lambda:w.getState().contains(at.STATE_CHECKED)!=before)

def columns():
    def bounds(name):
        return seen(name).queryComponent().getExtents(at.WINDOW_COORDS)
    main=bounds("Área principal")
    context=bounds("Área contextual")
    assert abs(main[2]-context[2])<=1 and main[2]>360, (main,context)
    assert main[0]==220 and context[0]-main[0]-main[2]==12, (main,context)
    assert main[1]==context[1] and main[3]==context[3],(main,context)
    return main,context

def in_column(name,index,role=None):
    def inside():
        widget=next((w for w in all_nodes() if w.name==name and (not role or w.getRoleName()==role)),None)
        if not widget:
            return False
        left,_,width,_=widget.queryComponent().getExtents(at.WINDOW_COORDS)
        x,_,size,_=columns()[index]
        return width>0 and x<=left and left+width<=x+size
    wait(inside)

def same_line(*names,root=desktop,role="push button"):
    def centers():
        controls=[w for w in nodes(root) if w.getRoleName()==role]
        return [y+h//2 for name in names for _,y,width,h in
                [next(w for w in controls if w.name==name).queryComponent().getExtents(at.WINDOW_COORDS)] if width>0]
    wait(lambda:len(centers())==len(names))
    points=centers()
    assert max(points)-min(points)<=1,(names,points)

def capture(window,name):
    gallery="docs/.gallery"
    os.makedirs(gallery,exist_ok=True)
    subprocess.run(["import","-window",window,os.path.join(gallery,name+".png")],check=True)

def dialog_screen(name,title,*actions):
    dialog=wait(lambda:next((w for w in all_nodes() if w.name==title and w.getRoleName()=="frame"),None))
    wait(lambda:any(focus(w) and w.name==actions[0] for w in nodes(dialog)))
    same_line(*actions,root=dialog)
    if os.getenv("CAPTURE"):
        time.sleep(.2)
        window=subprocess.check_output(["xdotool","search","--onlyvisible","--name","^"+title+"$"],text=True).splitlines()[0]
        capture(window,name)

def screen(name):
    if name != "S00" and "compact" not in name:
        columns()
    if name in {"inicio","S02-empty","S05","S13"}:
        assert seen("Área contextual").childCount==0,name
    if os.getenv("CAPTURE"):
        time.sleep(.24)
        capture(window,name)

def code_font():
    # GTK 4.14 não expõe GetCharacterExtents no adaptador de GtkTextView.
    from pathlib import Path
    gi.require_version("Gtk","4.0")
    from gi.repository import Gtk
    css=Gtk.CssProvider()
    css.load_from_data(Path("desktop/src/style.css").read_bytes())
    view=Gtk.TextView(monospace=True)
    Gtk.StyleContext.add_provider_for_display(view.get_display(),css,Gtk.STYLE_PROVIDER_PRIORITY_APPLICATION)
    narrow=view.create_pango_layout("iiii").get_pixel_size()[0]
    wide=view.create_pango_layout("WWWW").get_pixel_size()[0]
    Gtk.StyleContext.remove_provider_for_display(view.get_display(),css)
    assert narrow==wide and narrow>0,(narrow,wide)

def bounds(name,role=None,root=desktop):
    w=wait(lambda:next((w for w in nodes(root) if w.name==name and
                       (not role or w.getRoleName()==role)),None))
    return tuple(w.queryComponent().getExtents(at.WINDOW_COORDS))

def scroll_column(area,moving,fixed):
    left,top,width,height=bounds(area)
    initial={name:bounds(name,role,seen(area)) for name,role in fixed}
    before=bounds(moving)[1]
    # A borda livre evita capturar a roda em um GtkTextView interno.
    x("mousemove","--window",window,str(left+8),str(top+height//2))
    x("click","--repeat","8","--delay","30","5")
    wait(lambda:bounds(moving)[1]<before-20)
    for name,role in fixed:
        current=bounds(name,role,seen(area))
        assert initial[name]==current,(name,initial[name],current)
        a,b,w,h=current
        assert w>0 and h>0 and left<=a and a+w<=left+width and top<=b and b+h<=top+height,(area,name,current)

def editor_navigation(title):
    x("windowsize",window,"1040","540")
    wait(lambda:columns()[0][2]==394 and columns()[0][3]<430)
    actions=[(title,"label"),("Voltar","push button"),("Salvar versão","push button")]
    if title=="Editar script":
        actions.append(("Arquivar…","push button"))
    else:
        assert all(w.name!="Arquivar…" for w in all_nodes())
    scroll_column("Área principal","Nome",actions)
    scroll_column("Área contextual","Escrever código Bash",[("Editor Bash","label"),("Fechar","push button"),("Revisar instalação","push button")])
    x("windowsize",window,"1440","960")
    wait(lambda:columns()[0][2]==594)

def main():
    launch()
    code_font()
    seen("Criar perfil")
    screen("S00")
    assert wait(focused).name=="Nome do perfil"
    key("Tab")
    key("shift+Tab")
    type_text("Bruno")
    press("Criar perfil")
    seen("Criar script")
    wait(lambda:100 < seen("Criar script").queryComponent().getSize()[0] < 300)
    columns()
    x("windowsize",window,"1440","960")
    wait(lambda:columns()[0][2]==594)
    screen("inicio")
    key("ctrl+n")
    seen("Escrever código Bash")
    editor_navigation("Criar script")
    key("alt+Left")
    seen("Criar script")
    preferences_preview()
    key("alt+6")
    press("Minha máquina")
    press("Detectar neste computador")
    in_column("Selecionar tudo",0,"push button")
    press("Selecionar tudo")
    assert seen("Arquitetura · plataforma").getState().contains(at.STATE_CHECKED)
    press("Desmarcar tudo")
    assert not seen("Arquitetura · plataforma").getState().contains(at.STATE_CHECKED)
    mark("Arquitetura · plataforma")
    press("Detectar seleção")
    in_column("Valor detectado",1,"text")
    screen("S17-DETECT")
    press("Cancelar")
    press("Computador e sistema")
    assert go("Arquitetura").queryText().characterCount==0
    screen("S17")
    key("alt+4")
    press("Novo agente")
    seen("Nome do agente")
    go("Nome do agente")
    type_text("Meu chat")
    columns()
    screen("S08")
    mark("Definir como padrão")
    key("ctrl+s")
    seen("Agente salvo.")
    key("alt+2")
    press("Novo script")
    seen("Nome")
    go("Nome")
    type_text("Exemplo")
    press("Configurações de IA")
    press("Gerenciar agentes")
    seen("Editar agente")
    press("Editar agente")
    go("Nome do agente")
    key("ctrl+a")
    type_text("Meu chat")
    key("ctrl+s")
    seen("Agente salvo.")
    seen("Editar agente")
    key("alt+Left")
    field=go("Nome").queryText()
    assert field.getText(0,field.characterCount)=="Exemplo"
    select("Destino de execução",1)
    press("Pedir à IA")
    seen("Preparar solicitação")
    go("O que deseja instalar ou mudar?")
    type_text("Prepare o app de exemplo")
    screen("S04-A")
    press("Preparar solicitação")
    seen("0 campos")
    mark("Destino · Ambiente atual")
    press("Voltar")
    select("Destino do pedido",1)
    press("Preparar solicitação")
    seen("0 campos")
    seen("Destino · Distrobox")
    press("Voltar")
    select("Destino do pedido",-1)
    press("Preparar solicitação")
    seen("0 campos")
    screen("S04-B")
    press("Continuar sem dados")
    seen("Copiar solicitação")
    expected=go("Solicitação completa").queryText().getText(0,-1)
    seen("Pré-prompt incluído")
    screen("S04-C")
    press("Copiar solicitação")
    seen("Solicitação copiada. Atenção ao histórico da área de transferência.")
    clipboard=Gdk.Display.open(os.environ["DISPLAY"]).get_clipboard()
    copied=[]
    clipboard.read_text_async(None,lambda obj,result:copied.append(obj.read_text_finish(result)))
    def received():
        GLib.MainContext.default().iteration(False)
        return copied
    assert wait(received)==[expected]
    go("Colar ou digitar resposta")
    sample="printf '%s\\n' 'Exemplo concluído'"
    paste_text(clipboard,sample)
    key("alt+Left")
    seen("Continuar editando")
    assert not any(w.name=="Salvar" for w in all_nodes())
    press("Continuar editando")
    refocus()
    assert go("Colar ou digitar resposta").queryText().getText(0,-1)==sample
    mark("Tratar como Bash puro")
    press("Analisar resposta")
    seen("Usar no editor")
    screen("S04-D")
    press("Usar no editor")
    seen("Salvar versão")
    press("Informações técnicas")
    contains("Autoria: Meu chat · Base: nova")
    go("Escrever código Bash")
    key("ctrl+End")
    type_text("X")
    contains("Autoria: Meu chat + edição")
    key("ctrl+z")
    contains("Autoria: Meu chat · Base: nova")
    key("ctrl+f")
    wait(lambda:focused().name=="Buscar no texto")
    type_text("Exemplo")
    key("Return")
    key("Escape")
    wait(lambda:focused().name=="Escrever código Bash")
    editor=wait(focused)
    assert editor.name=="Escrever código Bash"
    content=editor.queryText()
    assert content.getText(*content.getSelection(0))=="Exemplo"
    assert content.getText(0,-1)==sample
    key("ctrl+s")
    seen("Adicionar a grupo")
    press("Detalhes do script")
    seen("Arquivar")
    key("ctrl+f")
    type_text("inexistente")
    seen("Nenhum script corresponde à busca.")
    assert seen("Área contextual").childCount==0
    assert wait(focused).name=="Buscar por nome ou descrição"
    seen("1 selecionado")
    key("ctrl+shift+p")
    assert not any(w.name=="Arquivar" for w in all_nodes())
    press("Limpar busca e filtros")
    seen("Exemplo · Meu chat")
    press("Limpar")
    seen("0 selecionados")
    in_column("Filtro de compatibilidade",0,"combo box")
    in_column("Filtrar por agente",0,"combo box")
    screen("S02-empty")
    x("windowsize",window,"1040","760")
    wait(lambda:columns()[0][2]==394)
    same_line("Filtro de compatibilidade","Filtrar por agente",role="combo box")
    x("windowsize",window,"1440","960")
    wait(lambda:columns()[0][2]==594)
    mark("Exemplo · Meu chat")
    press("Detalhes do script")
    seen("Arquivar")
    columns()
    screen("S02")
    key("Escape")
    wait(lambda:focused().name=="Detalhes do script")
    press("Adicionar a grupo")
    seen("Nome do novo grupo")
    go("Nome do novo grupo")
    type_text("Essenciais")
    screen("D03")
    press("Adicionar ao fim")
    seen("Essenciais · 1 script")
    x("windowfocus",window)
    key("Tab")
    mark("Essenciais · 1 script")
    press("Remover da seleção")
    wait(lambda:not seen("Essenciais · 1 script").getState().contains(at.STATE_CHECKED))
    mark("Essenciais · 1 script")
    press("Detalhes do grupo")
    seen("Editar ordem")
    columns()
    screen("S06")
    key("Escape")
    press("Revisar instalação")
    seen("Confirmar instalação…")
    in_column("Código integral",1,"text")
    in_column("Confirmar instalação…",0,"push button")
    screen("revisao")
    press("Confirmar instalação…")
    auth="Revisei os scripts e autorizo esta execução"
    seen(auth)
    assert not seen(auth).getState().contains(at.STATE_CHECKED)
    assert not button_named("Confirmar instalação").getState().contains(at.STATE_SENSITIVE)
    wait(lambda:focused().name=="Voltar")
    dialog_screen("D04","Confirmar instalação","Voltar","Confirmar instalação")
    mark(auth)
    press("Confirmar instalação")
    seen("Resultado")
    in_column("Saída",1,"text")
    wait(lambda:any("Exemplo concluído" in w.queryText().getText(0,-1) for w in all_nodes() if w.getRoleName()=="text"))
    screen("resultado")
    x("windowfocus",window)
    transfer()

def transfer():
    path=os.environ["HOME"]+"/bruno.installapps.json"
    key("alt+6")
    seen("Exportar perfil ativo")
    same_line("Criar perfil","Importar","Exportar perfil ativo")
    screen("S13")
    press("Renomear")
    in_column("Nome do perfil",1,"text")
    press("Cancelar")
    seen("Bruno  ▾")
    press("Criar perfil")
    go("Nome do perfil")
    same_line("Cancelar","Criar")
    screen("S13-create")
    press("Cancelar")
    seen("Bruno  ▾")
    press("Exportar perfil ativo")
    go("Destino da cópia")
    type_text(path)
    same_line("Cancelar","Salvar cópia")
    screen("S13-export")
    press("Salvar cópia")
    seen("Cópia salva em "+path)
    with open(path,"rb") as original:
        data=original.read()
    press("Exportar perfil ativo")
    go("Destino da cópia")
    type_text(path)
    press("Salvar cópia")
    contains("Escolha outro nome")
    with open(path,"rb") as original:
        assert original.read()==data
    key("Escape")
    bad=os.environ["HOME"]+"/bad.installapps.json"
    with open(bad,"w") as invalid:
        invalid.write("{")
    press("Importar")
    go("Arquivo do perfil")
    type_text(bad)
    press("Conferir arquivo")
    contains("Confira formato")
    key("Escape")
    press("Importar")
    go("Arquivo do perfil")
    type_text(path)
    press("Conferir arquivo")
    seen("Importar como novo perfil")
    go("Nome da cópia")
    key("ctrl+a")
    type_text("Copia")
    screen("S14")
    press("Importar como novo perfil")
    seen("Copia  ▾")
    key("alt+5")
    seen("Comece revisando scripts ou grupos.")
    key("alt+2")
    seen("Exemplo · Meu chat")
    key("ctrl+q")
    assert app.wait(5)==0
    launch()
    seen("Copia  ▾")
    key("alt+2")
    seen("Exemplo · Meu chat")
    inline_agent()
    print("Retorno do cadastro validado",flush=True)
    workspace()
    settings()
    privacy()
    model()
    versioning()
    sequence()
    key("ctrl+q")
    assert app.wait(5)==0
    launch()
    seen("Bruno  ▾")
    interruption()
    archived_history()
    blocked_and_timed_out()
    key("ctrl+q")
    assert app.wait(5)==0

def refocus():
    x("windowfocus",window)
    if not focused():
        key("Tab")

def contains(fragment):
    return wait(lambda:next((w for w in all_nodes() if fragment in w.name),None))

def select(name,steps,from_start=False):
    go(name)
    key("space")
    if from_start:
        key("Home")
    for _ in range(abs(steps)):
        key("Down" if steps>0 else "Up")
    key("Return")

def workspace():
    print("Painéis, foco, seleção e atalhos", flush=True)
    key("ctrl+f")
    wait(lambda:focused().name=="Buscar por nome ou descrição")
    key("ctrl+Return")
    contains("Selecione pelo menos")
    mark("Exemplo · Meu chat")
    key("ctrl+Return")
    seen("Confirmar instalação…")
    key("ctrl+Return")
    assert not any(w.name=="Confirmar instalação" and w.getRoleName()=="push button" for w in all_nodes())
    key("Escape")
    wait(lambda:not any(w.name=="Código integral" for w in all_nodes()))
    seen("Confirmar instalação…")
    key("Escape")
    seen("Adicionar a grupo")
    go("Exemplo · Meu chat")
    key("F2")
    seen("Editar script")
    assert not any(w.name=="Distribuições" for w in all_nodes())
    go("Escrever código Bash")
    key("F6")
    wait(lambda:focused().name=="Copia  ▾")
    key("shift+F6")
    wait(lambda:focused().name=="Fechar")
    press("Usar ambiente escolhido")
    contains("· verificado")
    go("Distribuições")
    key("ctrl+a")
    type_text("manual")
    wait(lambda:focused().queryText().characterCount==6)
    press("Usar ambiente escolhido")
    seen("Substituir")
    key("Escape")
    refocus()
    seen("Compatibilidade e requisitos")
    go("Comandos necessários")
    type_text("bash")
    seen("Escrever código Bash")
    field=go("Distribuições").queryText()
    value=field.getText(0,field.characterCount)
    assert value=="manual", repr(value)
    def separated():
        box=seen("Escolher caixa em Minha máquina").queryComponent().getExtents(at.WINDOW_COORDS)
        caption=seen("Escrever código Bash").queryComponent().getExtents(at.WINDOW_COORDS)
        main,right=columns()
        return main[0]<=box[0] and box[0]+box[2]<=main[0]+main[2] and right[0]<=caption[0] and caption[0]+caption[2]<=right[0]+right[2]
    wait(lambda:next(w for w in all_nodes() if w.getRoleName()=="frame").queryComponent().getSize()[0]==1180)
    wait(separated)
    for width,height in [(1440,960),(1366,768),(1600,900),(1920,1080),(1180,760)]:
        x("windowsize",window,str(width),str(height))
        wait(lambda:next(w for w in all_nodes() if w.getRoleName()=="frame").queryComponent().getSize()[0]==width)
        wait(separated)
        main,context=columns()
        assert context[0]+context[2]==width-20,(width,context)
        assert main[2]+context[2]==width-252
        print(f"{width}×{height} · {main[2]} + {context[2]} px",flush=True)
        fields=[bounds(n,"text") for n in ["Distribuições","Arquiteturas","Comandos necessários"]]
        assert all(a[0]==b[0] and a[2]==b[2] and a[1]+a[3]<b[1] for a,b in zip(fields,fields[1:])),fields
        same_line("Usar ambiente escolhido","Validar script")
        same_line("Salvar versão","Revisar instalação")
        same_line("Salvar versão","Arquivar…")
        for name in ["Usar ambiente escolhido","Salvar versão","Validar script","Arquivar…"]:
            in_column(name,0,"push button")
        in_column("Revisar instalação",1,"push button")
        if width==1440:
            screen("editor")
        else:
            screen("S03-"+str(width))
        assert seen("Fechar").queryComponent().getExtents(at.WINDOW_COORDS)[0] > width-420
    size(640,480)
    seen("Menu")
    field=go("Distribuições").queryText()
    assert field.getText(0,field.characterCount)=="manual",repr(field.getText(0,field.characterCount))
    wait(lambda:next(w for w in all_nodes() if w.getRoleName()=="frame").queryComponent().getSize()[0]==640)
    screen("S03-compact")
    x("windowsize",window,"1180","760")
    wait(lambda:next(w for w in all_nodes() if w.getRoleName()=="frame").queryComponent().getSize()[0]==1180)
    wait(separated)
    go("Nome")
    x("windowsize",window,"640","480")
    seen("Menu")
    assert wait(focused).name=="Nome"
    assert not any(w.name=="Escrever código Bash" for w in all_nodes())
    field=focused().queryText()
    assert field.getText(0,field.characterCount)=="Exemplo"
    key("F1")
    seen("Buscar na ajuda")
    key("Escape")
    wait(lambda:focused().name=="Nome")
    key("ctrl+shift+p")
    seen("Escrever código Bash")
    assert all(w.name!="Distribuições" for w in all_nodes())
    key("Escape")
    field=go("Distribuições").queryText()
    assert field.getText(0,field.characterCount)=="manual"
    x("windowsize",window,"1180","760")
    wait(lambda:next(w for w in all_nodes() if w.getRoleName()=="frame").queryComponent().getSize()[0]==1180)
    key("ctrl+shift+p")
    wait(separated)
    key("Escape")
    wait(lambda:focused().name=="Editor Bash")
    key("ctrl+shift+p")
    seen("Escrever código Bash")
    press("Fechar")
    press("Editor Bash")
    go("Escrever código Bash")
    key("ctrl+shift+a")
    seen("Preparar solicitação")
    key("alt+Left")
    seen("Salvar versão")
    key("alt+2")
    seen("Continuar editando")
    dialog_screen("D08","Alterações pendentes","Continuar editando","Descartar","Salvar")
    press("Descartar")
    refocus()
    seen("Adicionar a grupo")
    key("F5")
    seen("Novo script")
    select("Filtro de compatibilidade",1)
    seen("Filtros aplicados")
    press("Limpar busca e filtros")
    seen("Exemplo · Meu chat")

def preferences_preview():
    key("alt+7")
    seen("Salvar preferências")
    in_column("Limites de execução",0,"push button")
    assert not any(w.name=="Texto do pré-prompt" for w in all_nodes())
    assert seen("Grafite").getState().contains(at.STATE_CHECKED)
    key("ctrl+f")
    go("Grafite")
    key("Down")
    wait(lambda:seen("Papel").getState().contains(at.STATE_CHECKED))
    press("Limites de execução")
    in_column("Tempo máximo por script em segundos",1,"text")
    columns()
    screen("S15")
    press("Cancelar alterações")
    wait(lambda:seen("Grafite").getState().contains(at.STATE_CHECKED))
    press("Privacidade")
    contains("Detectar não envia nada")
    key("Escape")
    key("F1")
    press("Ambiente")
    in_column("Ambiente",0,"push button")
    contains("Distribuição é a variante")
    screen("S16")
    key("Escape")
    key("Escape")
    seen("Salvar preferências")
    press("Sobre e atualizações")
    seen("Consultar versões e alterações")
    contains("licença MIT")
    contains("Compilação ")
    press("Ver diagnóstico")
    seen("Diagnóstico do InstallApps")
    diagnosis=go("Instalação e compilação").queryText()
    assert "version=" in diagnosis.getText(0,diagnosis.characterCount)
    press("Copiar diagnóstico sanitizado")
    contains("Diagnóstico sanitizado copiado.")
    key("Escape")
    refocus()
    wait(lambda:focused().name=="Ver diagnóstico")
    key("Escape")


def theme_editor(name):
    x("windowsize",window,"1440","960")
    key("alt+2")
    press("Editar")
    in_column("Escrever código Bash",1,"text")
    screen("theme-"+name)
    editor_navigation("Editar script")
    key("alt+7")
    seen("Salvar preferências")

def settings():
    print("Ajuda, temas e proteção",flush=True)
    for layout in ["br","us"]:
        subprocess.run(["setxkbmap","-layout",layout,"-model","abnt2" if layout=="br" else "pc105"],check=True)
        key("ctrl+question")
        contains("Alt+1…7 abre")
        key("Escape")
        seen("Buscar na ajuda")
        key("Escape")
        seen("Adicionar a grupo")
    key("F1")
    seen("Buscar na ajuda")
    key("ctrl+f")
    type_text("Git")
    seen("Git e versões")
    key("Escape")
    seen("Adicionar a grupo")
    key("ctrl+slash")
    contains("Alt+1…7 abre")
    key("Escape")
    seen("Atalhos")
    key("Escape")
    key("ctrl+comma")
    seen("Salvar preferências")
    theme_editor("grafite")
    press("Limites de execução")
    go("Tempo máximo por script em segundos")
    key("ctrl+a")
    type_text("123")
    press("Personalizar pré-prompt")
    go("Texto do pré-prompt")
    key("Escape")
    press("Limites de execução")
    field=go("Tempo máximo por script em segundos").queryText()
    assert field.getText(0,field.characterCount)=="123"
    key("Escape")
    go("Grafite")
    key("Down")
    wait(lambda:seen("Papel").getState().contains(at.STATE_CHECKED))
    press("Personalizar pré-prompt")
    mark("Usar pré-prompt por padrão")
    key("ctrl+s")
    seen("Preferências salvas.")
    theme_editor("papel")
    press("Personalizar pré-prompt")
    go("Texto do pré-prompt")
    key("Escape")
    go("Papel")
    key("Down")
    wait(lambda:seen("Oceano").getState().contains(at.STATE_CHECKED))
    key("ctrl+s")
    seen("Preferências salvas.")
    theme_editor("oceano")
    x("windowsize",window,"700","520")
    seen("Menu")
    key("alt+2")
    seen("Novo script")
    key("ctrl+n")
    seen("Criar script")
    go("Nome")
    type_text("Pendente")
    key("ctrl+Return")
    seen("Salvar e revisar")
    key("Escape")
    refocus()
    seen("Editor Bash")
    key("ctrl+shift+p")
    seen("Escrever código Bash")
    assert not any(w.name=="Nome" for w in all_nodes())
    key("Escape")
    seen("Editor Bash")
    seen("Salvar versão")
    assert not any(w.name=="Revisar instalação" for w in all_nodes())
    press("Editor Bash")
    go("Escrever código Bash")
    type_text("true")
    key("ctrl+z")
    wait(lambda:focused().queryText().characterCount==0)
    key("ctrl+shift+z")
    wait(lambda:focused().queryText().getText(0,-1)=="true")
    key("Return")
    type_text("false")
    key("alt+3")
    seen("Continuar editando")
    key("Escape")
    refocus()
    seen("Revisar instalação")
    key("alt+3")
    press("Descartar")
    refocus()
    seen("Novo grupo")
    x("windowsize",window,"1180","760")

def privacy():
    print("Contexto local",flush=True)
    key("alt+1")
    press("Minha máquina")
    press("Pular")
    press("Minha máquina")
    press("Detectar neste computador")
    seen("Detectar seleção")
    mark("Arquitetura · plataforma")
    press("Detectar seleção")
    seen("Usar selecionados no formulário")
    mark(contains("Arquitetura · anterior").name)
    press("Usar selecionados no formulário")
    contains("Detectado em")
    refocus()
    go("Distribuição")
    type_text("SENTINELA")
    key("ctrl+s")
    contains("Dados locais salvos")
    key("alt+2")
    press("Editar")
    press("Pedir à IA")
    seen("Preparar solicitação")
    go("O que deseja instalar ou mudar?")
    type_text("Revisar")
    press("Preparar solicitação")
    contains("Pré-prompt desligado")
    assert not any(w.name=="Selecionar tudo" for w in all_nodes())
    press("Continuar sem dados")
    seen("Copiar solicitação")
    content=go("Solicitação completa").queryText().getText(0,-1)
    assert "Considere a máquina" not in content and "SENTINELA" not in content
    press("Ajustar pedido")
    press("Preparar solicitação")
    press("Continuar sem dados")
    press("Analisar resposta")
    contains("Resposta vazia ou inválida")
    go("Colar ou digitar resposta")
    type_text("Qual sistema?")
    press("Analisar resposta")
    contains("Esclarecimento · Qual sistema?")
    assert go("O que deseja instalar ou mudar?").queryText().getText(0,-1)=="Revisar"
    mark("Usar pré-prompt")
    press("Preparar solicitação")
    seen("0 campos")
    press("Selecionar tudo")
    contains("8 campos\nDistribuição · SENTINELA")
    assert seen("Ferramentas do destino").getState().contains(at.STATE_CHECKED)
    assert seen("Distribuição · SENTINELA").getState().contains(at.STATE_CHECKED)
    press("Limpar seleção")
    seen("0 campos")
    assert not seen("Ferramentas do destino").getState().contains(at.STATE_CHECKED)
    mark("Distribuição · SENTINELA")
    mark("Distribuição do destino")
    mark("Ferramentas do destino")
    screen("S04-B-selected")
    press("Conferir solicitação")
    press("Alterar seleção")
    assert seen("Distribuição · SENTINELA").getState().contains(at.STATE_CHECKED)
    press("Conferir solicitação")
    content=go("Solicitação completa").queryText().getText(0,-1)
    assert "SENTINELA" in content and "<<<DADOS" in content
    assert "SiteOs" in content and "presentes=bash" in content and "SiteArch" not in content
    press("Copia  ▾")
    press("Minha máquina")
    refocus()
    press("Apagar contexto local")
    press("Apagar")
    refocus()
    seen("Contexto apagado.")
    seen("Preparar solicitação")
    press("Preparar solicitação")
    seen("0 campos")
    press("Conferir solicitação")
    content=go("Solicitação completa").queryText().getText(0,-1)
    assert "SENTINELA" not in content
    key("alt+2")
    seen("Continuar editando")
    press("Descartar")
    refocus()
    seen("Adicionar a grupo")

def versioning():
    print("Edição da cópia, versões e original",flush=True)
    key("alt+2")
    press("Editar")
    go("Descrição")
    type_text("Na copia")
    key("ctrl+s")
    contains("Versão salva.")
    press("Detalhes do script")
    press("Versões")
    seen("Abrir versão 1")
    columns()
    assert not any(w.name=="Código" for w in all_nodes())
    contains("Versão 2")
    screen("S05")
    press("Abrir versão 1")
    seen("Diferenças para a atual")
    in_column("Copiar hash",0,"push button")
    screen("S05-D")
    press("Restaurar como nova versão")
    press("Restaurar")
    refocus()
    seen("Salvar versão")
    key("ctrl+s")
    contains("Versão salva.")
    key("alt+6")
    press("Abrir")
    seen("Bruno  ▾")
    key("alt+2")
    press("Detalhes do script")
    press("Versões")
    seen("Abrir versão 1")
    columns()
    assert not any(w.name=="Código" for w in all_nodes())
    press("Abrir versão 1")
    seen("Copiar código")
    contains("Versão 1")
    assert not any("Versão 2" in w.name for w in all_nodes())
    key("alt+2")
    press("Editar")
    go("Descrição")
    type_text("Nova versao")
    key("ctrl+s")
    contains("Versão salva.")
    key("alt+5")
    press("Abrir execução")
    seen("Ver versão")
    contains("Versão anterior")

def script(name,body):
    key("alt+2")
    press("Novo script")
    go("Nome")
    type_text(name)
    select("Destino de execução",1)
    go("Escrever código Bash")
    type_text(body)
    key("ctrl+s")
    contains("Versão salva.")

def button_named(name):
    return wait(lambda:next((w for w in all_nodes() if w.name==name and
                             w.getRoleName()=="push button"),None))

def execute():
    press("Confirmar instalação…")
    mark("Revisei os scripts e autorizo esta execução")
    press("Confirmar instalação")
    refocus()

def sequence():
    print("Ordenação, falha e cancelamento",flush=True)
    x("windowsize",window,"1440","960")
    script("Falha","exit 3")
    script("Espera",'echo "Aguardando"; echo $$ > "$HOME/fixture.pid"; exec sleep 6')
    key("alt+3")
    press("Novo grupo")
    go("Nome do grupo")
    type_text("Sequencia")
    mark("Incluir · Exemplo")
    press("Retirar")
    wait(lambda:not seen("Incluir · Exemplo").getState().contains(at.STATE_CHECKED))
    mark("Incluir · Exemplo")
    mark("Incluir · Espera")
    mark("Incluir · Falha")
    columns()
    same_line("Descer","Retirar")
    go("Nome do grupo")
    screen("S07")
    go("Subir")
    key("alt+Up")
    seen("1. Espera")
    key("alt+Down")
    seen("2. Espera")
    key("alt+Down")
    seen("2. Falha")
    key("ctrl+s")
    seen("Sequencia · 3 scripts")
    mark("Essenciais · 1 script")
    press("Remover da seleção")
    wait(lambda:not seen("Essenciais · 1 script").getState().contains(at.STATE_CHECKED))
    mark("Essenciais · 1 script")
    mark("Sequencia · 3 scripts")
    contains("3 scripts · 1 duplicata")
    press("Revisar instalação")
    contains("3 passos · 1 duplicata removida")
    press("Ver passo 2")
    assert "exit 3" in go("Código integral").queryText().getText(0,-1)
    execute()
    seen("Resultado")
    contains("Falhou")
    contains("Ignorada")
    press("Revisar novamente")
    seen("Confirmar instalação…")
    key("Escape")
    key("alt+2")
    mark("Espera · Meu chat")
    press("Revisar operação")
    execute()
    seen("Cancelar instalação")
    pid=waiting_process()
    in_column("Mostrar saída",1,"text")
    mark("Pausar rolagem")
    screen("S10")
    key("alt+5")
    seen("Buscar script")
    press("Instalando")
    wait(lambda:any(w.name=="Pausar rolagem" and w.getRoleName()=="check box" and w.getState().contains(at.STATE_CHECKED) for w in all_nodes()))
    press("Cancelar instalação")
    seen("Continuar instalação")
    dialog_screen("D05","Cancelar instalação","Continuar instalação","Interromper")
    press("Interromper")
    wait(lambda:not still_running(pid))
    refocus()
    seen("Resultado")
    contains("Cancelada")
    key("alt+5")
    press("Abrir execução")
    contains("Cancelada")
    in_column("Saída",1,"text")
    in_column("Abrir execução",0,"push button")
    screen("S12")
    key("ctrl+f")
    type_text("inexistente")
    wait(lambda:seen("Área contextual").childCount==0)
    assert wait(focused).name=="Buscar script"


def model():
    from http.server import BaseHTTPRequestHandler, HTTPServer
    import json
    import threading
    print("Modelo isolado e troca de agente",flush=True)
    prompts=[]
    class Handler(BaseHTTPRequestHandler):
        def do_POST(self):
            assert self.path=="/api/chat"
            body=json.loads(self.rfile.read(int(self.headers["Content-Length"])))
            assert body["stream"] is False and body["model"]=="local"
            prompts.append(body["messages"][0]["content"])
            reply={"message":{"content":"Texto\n```bash\nprintf teste"+str(len(prompts))+"\n```"}}
            self.send_response(200)
            self.end_headers()
            self.wfile.write(json.dumps(reply).encode())

    # O bind exclusivo deve ocorrer antes de configurar o agente.
    with HTTPServer(("127.0.0.1",11434),Handler) as server:
        worker=threading.Thread(target=server.serve_forever,daemon=True)
        worker.start()
        key("alt+4")
        press("Novo agente")
        go("Nome do agente")
        type_text("Modelo")
        select("Tipo",1)
        go("Modelo")
        type_text("local")
        key("ctrl+s")
        seen("Agente salvo.")
        key("alt+2")
        press("Detalhes do script")
        press("Trocar agente")
        go("Agente")
        key("space")
        key("End")
        key("Return")
        seen("Modelo")
        press("Aplicar")
        seen("Exemplo · Modelo")
        refocus()
        press("Editar")
        for i in [1,2]:
            press("Pedir à IA")
            go("O que deseja instalar ou mudar?")
            type_text("Modificar")
            press("Preparar solicitação")
            press("Conferir solicitação")
            expected=go("Solicitação completa").queryText().getText(0,-1)
            seen("Enviar ao modelo")
            assert len(prompts)==i-1
            press("Enviar ao modelo")
            seen("Diferenças")
            assert prompts[-1]==expected
            assert "Modificar" in prompts[-1] and "SENTINELA" not in prompts[-1]
            if i==1:
                press("Descartar proposta")
                assert "teste1" not in go("Escrever código Bash").queryText().getText(0,-1)
            else:
                go("Código completo")
                key("ctrl+End")
                type_text(" extra")
                key("alt+Left")
                seen("Continuar editando")
                assert not any(w.name=="Salvar" for w in all_nodes())
                press("Continuar editando")
                refocus()
                assert " extra" in go("Código completo").queryText().getText(0,-1)
                press("Ajustar pedido")
                press("Continuar editando")
                refocus()
                press("Usar no editor")
                press("Informações técnicas")
                contains("Autoria: Modelo + edição")
                assert "extra" in go("Escrever código Bash").queryText().getText(0,-1)
                assert "teste2" in go("Escrever código Bash").queryText().getText(0,-1)
        key("alt+2")
        press("Descartar")
        refocus()
        server.shutdown()
        worker.join(5)


def inline_agent():
    print("Cadastro dentro do pedido",flush=True)
    press("Novo script")
    go("Nome")
    type_text("Temporario")
    select("Destino de execução",1)
    press("Pedir à IA")
    press("Cadastrar agente")
    go("Nome do agente")
    type_text("Outro")
    key("ctrl+s")
    seen("Agente salvo.")
    seen("Outro")
    key("alt+2")
    press("Descartar")
    refocus()
    seen("Exemplo · Meu chat")

def still_running(pid):
    from pathlib import Path
    try:
        return Path("/proc",str(pid),"stat").read_text().split()[2]!="Z"
    except FileNotFoundError:
        return False

def waiting_process():
    from pathlib import Path
    marker=Path(os.environ["HOME"],"fixture.pid")
    pid=wait(lambda:int(marker.read_text()) if marker.exists() and marker.stat().st_size else None)
    marker.unlink()
    assert still_running(pid)
    return pid

def archived_history():
    print("Histórico arquivado após reinício",flush=True)
    key("alt+2")
    key("ctrl+f")
    type_text("Exemplo")
    press("Detalhes do script")
    press("Arquivar")
    press("Arquivar script")
    refocus()
    seen("Novo script")
    wait(lambda:not any(w.name=="Exemplo · Meu chat" for w in all_nodes()))
    key("ctrl+q")
    assert app.wait(5)==0
    launch()
    seen("Bruno  ▾")
    key("alt+5")
    key("ctrl+f")
    type_text("Exemplo")
    press("Abrir execução")
    contains("Script arquivado")
    contains("Exemplo · versão 1")
    press("Ver saída completa")
    assert "Exemplo concluído" in go("Saída ampliada").queryText().getText(0,-1)
    key("Escape")
    press("Ver versão")
    seen("Código")
    assert not any(w.name=="Restaurar como nova versão" for w in all_nodes())
    key("alt+2")
    seen("Novo script")
    assert not any(w.name=="Exemplo · Meu chat" for w in all_nodes())

def blocked_and_timed_out():
    print("Requisito ausente e prazo por passo",flush=True)
    key("alt+2")
    press("Novo script")
    go("Nome")
    type_text("Requisito")
    select("Destino de execução",1)
    go("Escrever código Bash")
    type_text("true")
    press("Compatibilidade e requisitos")
    go("Comandos necessários")
    type_text("installapps-requisito-inexistente")
    key("ctrl+s")
    contains("Versão salva.")
    press("Revisar operação")
    contains("Comando ausente")
    confirm=next(w for w in all_nodes() if w.name=="Confirmar instalação…" and w.getRoleName()=="push button")
    assert not confirm.getState().contains(at.STATE_SENSITIVE)
    key("ctrl+Return")
    assert not any(w.name=="Confirmar instalação" and w.getRoleName()=="push button" for w in all_nodes())
    key("alt+7")
    press("Limites de execução")
    go("Tempo máximo por script em segundos")
    key("ctrl+a")
    type_text("10")
    key("ctrl+s")
    seen("Preferências salvas.")
    script("Prazo","echo inicio; exec sleep 25")
    press("Revisar operação")
    execute()
    wait(lambda:any(w.name=="Resultado" for w in all_nodes()),seconds=20)
    contains("Tempo esgotado")
    key("alt+5")
    press("Abrir execução")
    contains("Tempo esgotado")
    assert "inicio" in go("Saída").queryText().getText(0,-1)

def interruption():
    print("Reabertura após interrupção",flush=True)
    os.environ["GDK_DPI_SCALE"]="1.25"
    key("alt+2")
    mark("Espera · Meu chat")
    press("Revisar operação")
    execute()
    pid=waiting_process()
    stop_app(signal.SIGKILL)
    launch()
    seen("Bruno  ▾")
    key("alt+5")
    contains("Interrompida")
    contains("Cancelada")
    wait(lambda:not still_running(pid),10)
    assert not os.path.exists(os.environ["HOME"]+"/fixture.pid")

def size(width,height):
    def current():
        return next(w for w in all_nodes() if w.getRoleName()=="frame").queryComponent().getSize()
    x("windowsize",window,str(width),str(height))
    try:
        wait(lambda:current()==(width,height))
    except AssertionError as err:
        raise AssertionError(((width,height),current())) from err

def matrix(state,theme,control,side=False,prefix="v03"):
    for width,height in [(1440,960),(1280,720),(1024,768),(800,600)]:
        size(width,height)
        if width>=1040:
            in_column(control,1 if side else 0,"push button")
        else:
            present="Área contextual" if side else "Área principal"
            absent="Área principal" if side else "Área contextual"
            wait(lambda:all(w.name!=absent for w in all_nodes()))
            left,top,w,h=bounds(present)
            a,b,c,d=bounds(control,"push button")
            assert left<=a and a+c<=left+w and c>0 and d>0,(control,(left,w),(a,c))
            if width<860:
                seen("Menu")
        if state!="01":
            area="Área contextual" if side else "Área principal"
            _,top,_,height_px=bounds(area)
            _,y,_,button_height=bounds(control,"push button")
            assert top<=y and y+button_height<=top+height_px,(area,control,width,height,y)
            assert top+height_px-y-button_height<24,(area,control,width,height,y)
        if os.getenv("CAPTURE"):
            time.sleep(.2)
            capture(window,f"{prefix}-{state}-{theme}-{width}")
    size(1440,960)

def compact_search(field,selected,query,result):
    key("ctrl+f")
    wait(lambda:focused().name==field)
    text=focused().queryText()
    original=text.getText(0,text.characterCount)
    size(800,600)
    wait(lambda:all(w.name!="Área contextual" for w in all_nodes()))
    key("Escape")
    wait(lambda:focused().name==selected)
    size(1440,960)
    assert seen("Área contextual").childCount==0
    key("ctrl+f")
    wait(lambda:focused().name==field)
    text=focused().queryText()
    assert text.getText(0,text.characterCount)==original
    key("Return")
    wait(lambda:seen("Área contextual").childCount>0)
    key("ctrl+f")
    wait(lambda:focused().name==field)
    size(800,600)
    wait(lambda:all(w.name!="Área contextual" for w in all_nodes()))
    key("ctrl+a")
    type_text(query)
    seen(result)
    size(1440,960)
    assert seen("Área contextual").childCount==0
    wait(lambda:focused().name==field)
    text=focused().queryText()
    assert text.getText(0,text.characterCount)==query

def gui_v03():
    launch()
    clipboard=Gdk.Display.open(os.environ["DISPLAY"]).get_clipboard()
    seen("Criar perfil")
    type_text("Bruno")
    press("Criar perfil")
    seen("Criar script")
    size(1440,960)
    key("alt+8")
    wait(lambda:focused().name=="Buscar aplicativos")
    wait(lambda:any("catálogo de pacotes" in w.name.casefold() for w in all_nodes()))
    type_text("a"*81)
    contains("até 80 caracteres")
    assert not any(w.name=="Criar a partir da pesquisa" for w in all_nodes())
    key("Escape")
    wait(lambda:focused().queryText().characterCount==0)
    script("YouTube no navegador","true")
    script("VS Code","printf exemplo")
    for previous,theme in [(None,"grafite"),("Grafite","papel"),("Papel","oceano")]:
        print("Explorar · "+theme,flush=True)
        if previous:
            key("alt+7")
            go(previous)
            key("Down")
            key("ctrl+s")
            seen("Preferências salvas.")
        key("alt+8")
        wait(lambda:focused().name=="Buscar aplicativos")
        type_text("Y")
        seen("YouTube no navegador")
        assert seen("Área contextual").childCount==0
        matrix("01",theme,"YouTube no navegador")
        key("ctrl+f")
        key("ctrl+a")
        type_text("VS Code")
        key("Down")
        wait(lambda:focused().name=="VS Code")
        key("Up")
        wait(lambda:focused().name=="Buscar aplicativos")
        key("Return")
        seen("Preparar instalação")
        assert not any(w.name=="Versão Git" for w in all_nodes())
        if theme=="grafite":
            press("Informações técnicas")
            contains("Versão Git")
            press("Informações técnicas")
            query_before=seen("Buscar aplicativos").queryText()
            query_before=query_before.getText(0,query_before.characterCount)
            press("Gerenciar script")
            seen("Operação individual")
            seen("Verificar instalação")
            seen("Desinstalar")
            key("Escape")
            wait(lambda:focused().name=="Gerenciar script")
            query_after=seen("Buscar aplicativos").queryText()
            actual=query_after.getText(0,query_after.characterCount)
            assert actual==query_before,(query_before,actual)
            key("Escape")
            wait(lambda:focused().name=="VS Code")
            key("Return")
        wait(lambda:focused().name=="Script da biblioteca")
        matrix("02",theme,"Preparar instalação",True)
        if theme=="grafite":
            press("Preparar instalação")
            seen("Confirmar instalação…")
            key("alt+Left")
            wait(lambda:focused().name=="Preparar instalação")
            key("Escape")
            wait(lambda:focused().name=="VS Code")
            key("Return")
            seen("Preparar instalação")
            compact_search("Buscar aplicativos","VS Code","YouTube","YouTube no navegador")
            key("Return")
            seen("Preparar instalação")
            key("Escape")
            wait(lambda:focused().name=="YouTube no navegador")
            key("Escape")
            wait(lambda:focused().name=="Buscar aplicativos" and focused().queryText().characterCount==0)
            select("Todas as fontes",1)
            key("ctrl+f")
            type_text("Novo")
            seen("Nenhum script da biblioteca corresponde à pesquisa.")
            assert not any(w.name=="Criar a partir da pesquisa" for w in all_nodes())
            select("Biblioteca",-1)
            select("Disponibilidade",2)
            press("Criar a partir da pesquisa")
            press("Preparar instalação")
            field=go("Nome").queryText()
            assert field.getText(0,field.characterCount)=="Novo",field.getText(0,field.characterCount)
            assert go("Escrever código Bash").queryText().characterCount==0
            key("alt+Left")
            wait(lambda:focused().name=="Preparar instalação")
            go("Escrever um script")
            key("Up")
            wait(lambda:focused().name=="Pedir à IA")
            press("Preparar instalação")
            goal=go("O que deseja instalar ou mudar?")
            assert goal.queryText().getText(0,-1)=="Instalar Novo"
            press("Preparar solicitação")
            contains("Escolha ou cadastre um agente.")
            key("alt+Left")
            seen("Criar script")
            key("alt+Left")
            wait(lambda:focused().name=="Preparar instalação")
        key("alt+2")
        press("Editar")
        seen("Arquivar…")
        seen("Bash · UTF-8")
        contains("O script será executado no ambiente atual.")
        if theme=="grafite":
            mark("Quebra visual")
            key("ctrl+Return")
            wait(lambda:any(w.name in {"Salvar e revisar","Confirmar instalação…"} for w in all_nodes()))
            assert not any(w.name=="Salvar e revisar" for w in all_nodes())
            seen("Confirmar instalação…")
            key("alt+Left")
            seen("Arquivar…")
            mark("Quebra visual")
        code=go("Escrever código Bash")
        key("ctrl+a")
        sample=("#!/usr/bin/env bash\nset -euo pipefail\n\n"
                "# Conferir o ambiente\n"
                "if command -v bash >/dev/null; then\n"
                "    printf '%s\\n' 'Bash disponível'\n"
                "else\n"
                "    exit 1\n"
                "fi\n\n"
                "# Exemplo de revisão\n"
                "printf '%s\\n' 'Concluído'")
        paste_text(clipboard,sample)
        assert not any(w.name=="Comandos necessários" for w in all_nodes())
        press("Compatibilidade e requisitos")
        go("Comandos necessários")
        type_text("installapps-comando-ausente")
        press("Compatibilidade e requisitos")
        press("Validar script")
        contains("Comando ausente: installapps-comando-ausente")
        command=go("Comandos necessários").queryText()
        assert command.getText(0,command.characterCount)=="installapps-comando-ausente"
        key("ctrl+a")
        type_text("bash")
        seen("Rascunho alterado")
        editor_navigation("Editar script")
        assert code.queryText().getText(0,-1)==sample
        go("Comandos necessários")
        matrix("04",theme,"Salvar versão")
        size(640,480)
        wait(lambda:focused().name=="Comandos necessários")
        key("ctrl+shift+p")
        seen("Escrever código Bash")
        key("Escape")
        wait(lambda:focused().name=="Editor Bash")
        size(1440,960)
        key("ctrl+Return")
        seen("Salvar e revisar")
        key("Escape")
        refocus()
        press("Arquivar…")
        press("Descartar")
        seen("Arquivar script")
        key("Escape")
        refocus()
        key("alt+2")
        press("Descartar")
        refocus()
        seen("VS Code · Sem agente")
        press("Novo script")
        go("Nome")
        type_text("Pendente")
        select("Destino de execução",2)
        contains("O script será executado no Distrobox.")
        go("Escrever código Bash")
        type_text("echo teste")
        press("Criar caixa…")
        go("Nome da caixa")
        type_text("desenvolvimento")
        key("ctrl+f")
        wait(lambda:focused().name=="Buscar distribuição e versão")
        type_text("Ubuntu")
        seen("Ubuntu Toolbox 24.04")
        assert not any("Debian Toolbox" in w.name for w in all_nodes())
        key("Return")
        seen("docker.io/library/ubuntu:24.04")
        contains("Imagem não verificada.")
        assert seen("Verificar imagem").getState().contains(at.STATE_SENSITIVE)
        assert not seen("Revisar criação").getState().contains(at.STATE_SENSITIVE)
        matrix("03",theme,"Revisar criação",True)
        if theme=="grafite":
            compact_search("Buscar distribuição e versão","Ubuntu 24.04 LTS","ubuntu","Ubuntu 24.04 LTS")
            key("Return")
            seen("docker.io/library/ubuntu:24.04")
        key("Escape")
        wait(lambda:focused().name=="Ubuntu 24.04 LTS")
        key("Down")
        key("Return")
        seen("docker.io/library/ubuntu:22.04")
        press("Informações avançadas")
        press("Copiar referência")
        key("ctrl+f")
        key("ctrl+a")
        key("ctrl+v")
        def copied_tag():
            text=focused().queryText()
            return text.getText(0,text.characterCount)=="docker.io/library/ubuntu:22.04"
        wait(copied_tag)
        assert not any(w.name=="docker.io/library/ubuntu:24.04" for w in all_nodes())
        key("ctrl+f")
        key("ctrl+a")
        type_text("ubuntu 99")
        contains("Nenhuma distribuição encontrada.")
        assert seen("Área contextual").childCount==0
        press("Inserir referência manual")
        field=go("Nome da caixa").queryText()
        assert field.getText(0,field.characterCount)=="desenvolvimento"
        key("alt+Left")
        wait(lambda:focused().name=="Inserir referência manual")
        key("alt+Left")
        wait(lambda:focused().name=="Criar caixa…")
        assert go("Escrever código Bash").queryText().getText(0,-1)=="echo teste"
        field=go("Nome").queryText()
        assert field.getText(0,field.characterCount)=="Pendente"
        key("alt+Left")
        press("Descartar")
        refocus()
        seen("Novo script")
    print("Explorar, métodos, editor e distribuições OK",flush=True)
    key("ctrl+q")
    assert app.wait(5)==0

def gui_v04():
    from pathlib import Path

    launch()
    clipboard=Gdk.Display.open(os.environ["DISPLAY"]).get_clipboard()
    seen("Criar perfil")
    type_text("Ciclo")
    press("Criar perfil")
    seen("Criar script")
    size(1440,960)
    root=Path(os.environ["HOME"])
    calls=root/"lifecycle-calls"
    allowed=root/"lifecycle-continue"
    operations=("Instalar","Verificar instalação","Desinstalar")
    check_option="Verificação com --check"
    uninstall_option="Desinstalação com --uninstall"
    acknowledgment="Conferi o código e as operações declaradas"

    def body(name):
        return f"""case "$#:${{1-}}" in
  0:|1:--install|1:--check|1:--uninstall) ;;
  *) exit 90 ;;
esac
printf '%s:%s:%s\\n' '{name}' "$#" "${{1-}}" >> "$HOME/lifecycle-calls"
if [ "${{1-}}" = --check ] && [ -f "$HOME/lifecycle-delay" ]; then
    for i in {{1..80}}; do
        [ ! -f "$HOME/lifecycle-continue" ] || break
        sleep 0.1
    done
fi
printf '%s\\n' "${{1:-traditional}}"
"""

    def create(name,prepare_check=False):
        key("alt+2")
        key("ctrl+n")
        seen("Criar script")
        go("Nome")
        type_text(name)
        select("Destino de execução",1)
        go("Escrever código Bash")
        paste_text(clipboard,body(name))
        if prepare_check:
            press("Operações disponíveis")
            radio("Script com operações padronizadas",
                  ("Script tradicional","Script com operações padronizadas"))
            mark(check_option)
            assert not any(w.name=="Declarar capacidades" for w in all_nodes())
        key("ctrl+s")
        if prepare_check:
            contains("Versão salva. Confira e declare as capacidades preparadas")
            seen("Script tradicional · instalação sem argumentos")
            assert seen(check_option).getState().contains(at.STATE_CHECKED)
            press("Declarar capacidades")
            contains("Declaração salva.")
            confirm(name)
        else:
            contains("Versão salva.")

    def find(name):
        key("alt+2")
        key("ctrl+f")
        wait(lambda:focused().name=="Buscar por nome ou descrição")
        key("ctrl+a")
        type_text(name)
        seen(name+" · Sem agente")
        if not any(w.name=="0 selecionados" for w in all_nodes()):
            press("Limpar")
            seen("0 selecionados")

    def detail(name):
        find(name)
        press("Detalhes do script")
        seen("Editar script")

    def options(*available,pending=False):
        if pending:
            seen("Operações padronizadas · aguardando conferência local")
        elif len(available)==1:
            seen("Script tradicional · instalação sem argumentos")
        else:
            seen("Operações padronizadas · conferidas neste perfil")
        side=seen("Área contextual")
        controls={w.name:w for w in nodes(side) if w.name in operations
                  and w.getRoleName() in {"check box","radio button"}}
        assert set(controls)==set(operations)
        visible={name for name,w in controls.items() if w.getState().contains(at.STATE_SENSITIVE)}
        assert visible==set(available),(visible,available)

    def radio(name,choices):
        buttons=[seen(choice) for choice in choices]
        index=next(i for i,w in enumerate(buttons) if w.getState().contains(at.STATE_CHECKED))
        wanted=choices.index(name)
        direction=1 if wanted>index else -1
        go(choices[index])
        for step in range(index+direction,wanted+direction,direction):
            key("Down" if direction==1 else "Up")
            next_button=buttons[step]
            wait(lambda:next_button.getState().contains(at.STATE_CHECKED))
        assert wait(focused).name==name

    def choose(operation):
        side=seen("Área contextual")
        available=tuple(name for name in operations if any(
            w.name==name and w.getRoleName() in {"check box","radio button"}
            and w.getState().contains(at.STATE_SENSITIVE) for w in nodes(side)))
        radio(operation,available)
        for name in operations:
            widget=next((w for w in nodes(side) if w.name==name),None)
            if widget is not None:
                assert widget.getState().contains(at.STATE_CHECKED)==(name==operation),name

    def review(operation):
        choose(operation)
        press("Revisar operação",seen("Área contextual"))
        seen("Código integral")

    def declare(name,check=False,uninstall=False):
        detail(name)
        press("Editar script")
        press("Operações disponíveis")
        seen("Script tradicional · instalação sem argumentos")
        radio("Script com operações padronizadas",
              ("Script tradicional","Script com operações padronizadas"))
        if check:
            mark(check_option)
        if uninstall:
            mark(uninstall_option)
        press("Declarar capacidades")
        contains("Declaração salva.")

    def confirm(name,cancel_first=False):
        press("Conferir capacidades")
        dialog_screen("v04-capacidades","Conferir capacidades","Cancelar","Confirmar capacidades")
        displayed=wait(lambda:next((w for w in all_nodes() if w.name=="Código Bash integral" and
                                    w.getRoleName()=="text"),None))
        assert displayed.queryText().getText(0,-1)==body(name)
        assert not seen("Confirmar capacidades").getState().contains(at.STATE_SENSITIVE)
        if cancel_first:
            key("Escape")
            refocus()
            wait(lambda:focused().name=="Conferir capacidades")
            press("Conferir capacidades")
            wait(lambda:focused().name=="Cancelar")
            assert not seen(acknowledgment).getState().contains(at.STATE_CHECKED)
        mark(acknowledgment)
        press("Confirmar capacidades")
        refocus()
        contains("Capacidades confirmadas neste perfil.")

    def wait_call(*expected):
        wait(lambda:calls.exists() and calls.read_text().splitlines()==list(expected))

    print("Ciclo de vida · declaração e argumentos",flush=True)
    for name in ("Tradicional","Completo","Apenas remover"):
        create(name)
    detail("Tradicional")
    options("Instalar")
    review("Instalar")
    execute()
    wait_call("Tradicional:0:")
    seen("Resultado")

    declare("Completo",check=True,uninstall=True)
    detail("Completo")
    options("Instalar",pending=True)
    confirm("Completo",cancel_first=True)
    detail("Completo")
    options(*operations)
    review("Instalar")
    execute()
    wait_call("Tradicional:0:","Completo:1:--install")
    seen("Resultado")

    create("Apenas verificar",prepare_check=True)
    detail("Apenas verificar")
    options("Instalar","Verificar instalação")
    declare("Apenas remover",uninstall=True)
    confirm("Apenas remover")
    detail("Apenas remover")
    options("Instalar","Desinstalar")

    print("Ciclo de vida · nova revisão, restauração e cópia",flush=True)
    detail("Completo")
    press("Editar script")
    go("Descrição")
    type_text("Nova revisao com Bash identico")
    key("ctrl+s")
    contains("Versão salva.")
    detail("Completo")
    options("Instalar")
    press("Versões")
    press("Abrir versão 1")
    press("Restaurar como nova versão")
    press("Restaurar")
    refocus()
    key("ctrl+s")
    contains("A restauração usa o protocolo tradicional.")
    detail("Completo")
    options("Instalar")
    press("Versões")
    seen("Abrir versão 3")
    declare("Completo",check=True,uninstall=True)
    confirm("Completo")
    path=str(root/"ciclo.installapps.json")
    key("alt+6")
    press("Exportar perfil ativo")
    go("Destino da cópia")
    type_text(path)
    press("Salvar cópia")
    seen("Cópia salva em "+path)
    press("Importar")
    go("Arquivo do perfil")
    type_text(path)
    press("Conferir arquivo")
    go("Nome da cópia")
    key("ctrl+a")
    type_text("Copia do ciclo")
    press("Importar como novo perfil")
    seen("Copia do ciclo  ▾")
    contains("Há capacidades aguardando conferência local.")
    side=seen("Área contextual")
    wait(lambda:any(w.name=="Conferir capacidades" for w in nodes(side)))
    detail("Completo")
    options("Instalar",pending=True)
    confirm("Completo")
    detail("Completo")
    options(*operations)

    print("Ciclo de vida · operações individuais e histórico",flush=True)
    size(1040,540)
    scroll_column("Área contextual","Operação individual",[("Revisar operação","push button")])
    side=seen("Área contextual")
    scrolled=bounds("Operação individual",root=side)[1]
    press("Revisar operação",side)
    seen("Confirmar instalação…")
    key("Escape")
    wait(lambda:all(w.name!="Código integral" for w in all_nodes()))
    key("Escape")
    assert bounds("Operação individual",root=seen("Área contextual"))[1]==scrolled
    size(1440,960)
    (root/"lifecycle-delay").touch()
    review("Verificar instalação")
    key("F5")
    seen("Confirmar verificação…")
    assert go("Código integral").queryText().getText(0,-1)==body("Completo")
    wait_call("Tradicional:0:","Completo:1:--install")
    press("Confirmar verificação…")
    mark("Revisei os scripts e autorizo esta execução")
    press("Executar verificação")
    refocus()
    expected=["Tradicional:0:","Completo:1:--install","Completo:1:--check"]
    wait_call(*expected)
    key("alt+5")
    seen("Verificando instalação")
    allowed.touch()
    seen("Abrir execução")
    select("Filtro de operação",2,from_start=True)
    press("Abrir execução")
    assert "--check" in go("Saída").queryText().getText(0,-1)
    contains("Verificação")
    detail("Completo")
    review("Desinstalar")
    press("Confirmar desinstalação…")
    dialog_screen("v04-desinstalacao","Confirmar desinstalação","Cancelar","Confirmar desinstalação")
    key("Escape")
    refocus()
    wait(lambda:focused().name=="Confirmar desinstalação…")
    wait_call(*expected)
    press("Confirmar desinstalação…")
    assert not button_named("Confirmar desinstalação").getState().contains(at.STATE_SENSITIVE)
    mark("Revisei os scripts e autorizo esta execução")
    press("Confirmar desinstalação")
    refocus()
    expected.append("Completo:1:--uninstall")
    wait_call(*expected)
    seen("Resultado")
    key("alt+5")
    select("Filtro de operação",3,from_start=True)
    press("Abrir execução")
    assert "--uninstall" in go("Saída").queryText().getText(0,-1)
    contains("Desinstalação")

    print("Ciclo de vida · grupo tradicional e tamanhos",flush=True)
    key("alt+3")
    press("Novo grupo")
    go("Nome do grupo")
    type_text("Grupo tradicional")
    mark("Incluir · Completo")
    mark("Incluir · Tradicional")
    key("ctrl+s")
    seen("Grupo tradicional · 2 scripts")
    mark("Grupo tradicional · 2 scripts")
    press("Revisar instalação")
    contains("Argumentos do Bash · Sem argumentos")
    press("Ver passo 2")
    contains("Argumentos do Bash · Sem argumentos")
    execute()
    wait_call(*expected,"Completo:0:","Tradicional:0:")
    seen("Resultado")

    for previous,theme in [(None,"grafite"),("Grafite","papel"),("Papel","oceano")]:
        if previous:
            key("alt+7")
            go(previous)
            key("Down")
            key("ctrl+s")
            seen("Preferências salvas.")
        detail("Completo")
        for width,height in [(1440,960),(1280,720),(1024,768),(800,600)]:
            size(width,height)
            left,top,w,h=bounds("Área contextual")
            _,y,_,button_height=bounds("Editar script","push button")
            assert top<=y and y+button_height<=top+h,(theme,width,height,y)
            options(*operations)
            if os.getenv("CAPTURE"):
                capture(window,f"v04-S02-{theme}-{width}")
        size(1440,960)
        press("Editar script")
        go("Nome")
        matrix("01",theme,"Salvar versão",prefix="v04-S03")
        press("Operações disponíveis")
        if os.getenv("CAPTURE"):
            go("Declarar capacidades")
            def options_in_view():
                _,top,_,_=bounds("Operações disponíveis")
                _,bottom,_,height=bounds("Conferir capacidades","push button")
                return 90<=top<bottom and bottom+height<bounds("Salvar versão","push button")[1]
            wait(options_in_view)
            capture(window,f"v04-S03-operacoes-{theme}")
        detail("Completo")
        options(*operations)
        review("Desinstalar")
        go("Confirmar desinstalação…")
        matrix("01",theme,"Confirmar desinstalação…",prefix="v04-S09")

    key("ctrl+q")
    assert app.wait(5)==0

def box_journey():
    from pathlib import Path
    root=Path(os.environ["INSTALLAPPS_FIXTURE"])
    launch()
    seen("Criar perfil")
    type_text("Caixas")
    press("Criar perfil")
    seen("Criar script")
    x("windowsize",window,"1440","960")
    wait(lambda:columns()[0][2]==594)
    key("alt+4")
    press("Novo agente")
    go("Nome do agente")
    type_text("Manual")
    mark("Definir como padrão")
    key("ctrl+s")
    seen("Agente salvo.")

    def destination(index):
        go("Destino de execução")
        key("space")
        key("Home")
        for _ in range(index):
            key("Down")
        key("Return")
        seen(["Escolha o destino","Ambiente atual","Distrobox"][index])

    def draft(name):
        key("alt+2")
        press("Novo script")
        go("Nome")
        type_text(name)
        destination(2)
        go("Escrever código Bash")
        type_text("true")

    def image_form(existing_name=False):
        if not existing_name:
            go("Nome da caixa")
            type_text("nova")
        go("Imagem fixada por digest")
        type_text("quay.io/example/base@sha256:"+"4".zfill(64))

    key("alt+8")
    go("Buscar aplicativos")
    type_text("aplicativo inexistente")
    seen("Nenhum aplicativo ou script corresponde à pesquisa.")
    key("ctrl+a")
    type_text("audio")
    seen("Reprodutor Livre")
    seen("Alternativas relacionadas")
    seen("Editor de Som")
    select("Disponibilidade",2)
    seen("Editor de Som")
    select("Novo rascunho",3,from_start=True)
    seen("Editor de Som")
    wait(lambda:all(w.name!="Reprodutor Livre" for w in all_nodes()))
    select("Pacote Flatpak",0,from_start=True)
    seen("Reprodutor Livre")
    contains("dados desatualizados")
    assert not (root/"catalog-refreshed").exists()
    (root/"catalog-delay").touch()
    press("Atualizar catálogo")
    wait(lambda:(root/"catalog-started").exists())
    seen("Reprodutor Livre")
    press("Cancelar consulta do catálogo")
    contains("Consulta do catálogo cancelada")
    (root/"catalog-delay").unlink()
    press("Atualizar catálogo")
    contains("Atualização indisponível")
    seen("Editor de Som")
    key("ctrl+f")
    key("Down")
    key("Down")
    wait(lambda:focused().name=="Editor de Som")
    key("Return")
    seen("Flatpak de usuário")
    press("Informações técnicas")
    contains("org.example.Sound")
    (root/"flatpak-delay").touch()
    press("Preparar instalação")
    wait(lambda:(root/"flatpak-started").exists())
    press("Cancelar preparo Flatpak")
    contains("Preparo Flatpak cancelado")
    (root/"flatpak-delay").unlink()
    press("Preparar instalação")
    seen("Salvar versão")
    assert (root/"flatpak-checked").exists()
    assert seen("Ambiente atual")
    bash=go("Escrever código Bash").queryText().getText(0,-1)
    assert "app/org.example.Sound/" in bash and "--user" in bash
    key("alt+Left")
    press("Descartar")
    refocus()
    seen("Preparar instalação")
    key("alt+2")
    seen("Novo script")
    assert not any("org.example.Sound" in w.name for w in all_nodes())

    key("alt+8")
    go("Buscar aplicativos")
    type_text("audio")
    key("Down")
    key("Down")
    wait(lambda:focused().name=="Editor de Som")
    key("Return")
    press("Preparar instalação")
    seen("Salvar versão")
    key("ctrl+s")
    contains("Versão salva. Adicione a um grupo ou revise uma operação.")
    press("Detalhes do script")
    seen("Script tradicional · instalação sem argumentos")
    side=seen("Área contextual")
    unavailable=next(w for w in nodes(side)
                     if w.name=="Desinstalar" and w.getRoleName() in {"check box","radio button"})
    assert not unavailable.getState().contains(at.STATE_SENSITIVE)
    contains("Script tradicional sem suporte declarado")
    press("Arquivar",side)
    press("Arquivar script")
    refocus()
    wait(lambda:seen("Área contextual").childCount==0)

    draft("Verificação")
    press("Criar caixa…")
    go("Nome da caixa")
    type_text("verificacao")
    images=[
        ("Ubuntu 24.04 LTS","docker.io/library/ubuntu"),
        ("Ubuntu 22.04 LTS","docker.io/library/ubuntu"),
        ("Ubuntu Toolbox 24.04","quay.io/toolbx/ubuntu-toolbox"),
        ("Debian Toolbox 13","quay.io/toolbx-images/debian-toolbox"),
        ("Debian Toolbox 12","quay.io/toolbx-images/debian-toolbox"),
    ]
    def select_image(index):
        key("ctrl+f")
        for _ in range(index+1):
            key("Down")
        wait(lambda:focused().name==images[index][0])
        key("Return")

    select_image(0)
    (root/"oci-delay").touch()
    press("Verificar imagem")
    wait(lambda:(root/"oci-started").exists())
    press("Cancelar consulta da imagem")
    contains("Consulta cancelada")
    assert not seen("Revisar criação").getState().contains(at.STATE_SENSITIVE)
    (root/"oci-delay").unlink()
    for i,(_,repository) in enumerate(images,1):
        select_image(i-1)
        assert not seen("Revisar criação").getState().contains(at.STATE_SENSITIVE)
        press("Verificar imagem")
        contains("Imagem verificada")
        if i==1:
            press("Verificar novamente")
            contains("Imagem verificada")
        press("Revisar criação")
        seen("Confirmar criação de caixa")
        # O manifesto exato da plataforma é exibido na revisão D11.
        pinned=repository+"@sha256:"+format(i,"064x")
        assert any(pinned in w.queryText().getText(0,-1)
                   for w in all_nodes() if w.getRoleName()=="label" and repository in w.name)
        key("Escape")
        refocus()
        contains("Imagem verificada")
        assert not (root/"created").exists() and not (root/"local").exists()
    key("alt+Left")
    assert go("Escrever código Bash").queryText().getText(0,-1)=="true"
    key("alt+2")
    press("Descartar")
    refocus()

    draft("Alfa")
    press("Escolher caixa exclusiva")
    press("active · Ativa")
    contains("Exclusiva · active")
    key("ctrl+s")
    contains("Versão salva.")
    for previous,theme in [(None,"grafite"),("Grafite","papel"),("Papel","oceano")]:
        print("Caixas · "+theme,flush=True)
        if previous:
            key("alt+7")
            go(previous)
            key("Down")
            key("ctrl+s")
            seen("Preferências salvas.")
        if os.getenv("CAPTURE"):
            key("alt+8")
            go("Buscar aplicativos")
            type_text("audio")
            seen("Reprodutor Livre")
            assert seen("Área contextual").childCount==0
            matrix("01",theme,"Reprodutor Livre",prefix="v03-fixture")
            press("Editor de Som")
            seen("Flatpak de usuário")
            matrix("02",theme,"Preparar instalação",True,prefix="v03-fixture")
        key("alt+1")
        press("Minha máquina")
        press("Buscar caixas locais")
        press("active · Ativa")
        contains("Interior verificado de active")
        contains("desconhecidos=curl")
        screen("v12-S17-"+theme)
        press("Criar caixa…")
        if os.getenv("CAPTURE"):
            go("Nome da caixa")
            type_text("nova")
            go("Buscar distribuição e versão")
            type_text("Ubuntu")
            key("Return")
            press("Verificar imagem")
            contains("Imagem verificada")
            matrix("03",theme,"Revisar criação",True,prefix="v03-fixture")
            key("Escape")
            wait(lambda:focused().name=="Ubuntu 24.04 LTS")
        press("Inserir referência manual")
        image_form(existing_name=bool(os.getenv("CAPTURE")))
        screen("v12-S18-"+theme)
        press("Revisar criação")
        contains("quay.io/example/base@sha256:"+"4".zfill(64))
        dialog_screen("v12-D11-"+theme,"Confirmar criação de caixa","Cancelar","Criar caixa parada")
        key("Escape")
        refocus()
        seen("Revisar criação")
        assert not (root/"created").exists() and not (root/"local").exists()
        press("Voltar")
        press("Voltar")
        press("Pular")
        press("Descartar")
        refocus()
        key("alt+2")
        mark("Alfa · Manual")
        key("ctrl+Return")
        contains("Caixa active · ubuntu")
        screen("v12-S09-"+theme)
        key("alt+2")
        press("Editar")
        contains("Exclusiva · active · vínculo salvo")
        press("Usar ambiente escolhido")
        contains("· verificado")
        screen("v12-S03-"+theme)
        if theme=="grafite":
            x("windowsize",window,"1180","760")
            wait(lambda:columns()[0][2]==464)
            in_column("Escolher caixa exclusiva",0,"push button")
            screen("v12-S03-menor")
            x("windowsize",window,"1440","960")
            wait(lambda:columns()[0][2]==594)
        press("Pedir à IA")
        go("O que deseja instalar ou mudar?")
        type_text("Verificar requisitos")
        press("Preparar solicitação")
        mark("Distribuição do destino")
        mark("Ferramentas do destino")
        screen("v12-S04-B-"+theme)
        press("Conferir solicitação")
        content=go("Solicitação completa").queryText().getText(0,-1)
        assert "ubuntu" in content and "ausentes=git,gzip,npm" in content
        assert "active" not in content and "SiteArch" not in content
        screen("v12-S04-C-"+theme)
        if theme=="grafite":
            (root/"changed").touch()
            press("Copiar solicitação")
            contains("O ambiente mudou")
            (root/"changed").unlink()
        press("Copiar solicitação")
        contains("Solicitação copiada")
        key("alt+2")
        press("Descartar")
        refocus()
        seen("Novo script")
    draft("Beta")
    press("Criar caixa…")
    press("Inserir referência manual")
    press("Revisar criação")
    contains("Criação bloqueada")
    image_form()
    press("Revisar criação")
    seen("Confirmar criação de caixa")
    press("Criar caixa parada")
    refocus()
    contains("nova criada parada")
    assert (root/"calls").read_text().count("--name nova")==1
    press("Usar no rascunho")
    contains("Exclusiva · nova · parada")
    key("ctrl+s")
    contains("Versão salva.")
    go("Beta · Manual")
    key("F2")
    contains("Exclusiva · nova · vínculo salvo")
    press("Usar ambiente escolhido")
    contains("A caixa está parada")
    # Simula a inicialização manual, fora da aplicação.
    key("alt+2")
    (root/"started").touch()
    seen("Novo script")
    wait(lambda:all(w.name!="Verificando…" for w in all_nodes()))
    press("Limpar")
    mark("Alfa · Manual")
    mark("Beta · Manual")
    (root/"plan-delay").touch()
    key("ctrl+Return")
    wait(lambda:(root/"plan-started").exists())
    mark("Beta · Manual")
    (root/"plan-release").touch()
    wait(lambda:(root/"plan-finished").exists())
    until=time.monotonic()+1
    while time.monotonic()<until:
        assert not any(w.name=="Código integral" for w in all_nodes()),"Plano do lote anterior apareceu"
        time.sleep(.02)
    for marker in ("plan-started","plan-release","plan-finished"):
        (root/marker).unlink()
    (root/"plan-delay").touch()
    key("ctrl+Return")
    wait(lambda:(root/"plan-started").exists())
    mark("Alfa · Manual")
    mark("Beta · Manual")
    key("ctrl+Return")
    (root/"plan-release").touch()
    contains("1. Beta · versão")
    assert not any("1. Alfa · versão" in w.name for w in all_nodes())
    key("alt+2")
    seen("Novo script")
    for entry in ["Alfa · Manual","Beta · Manual"]:
        if not seen(entry).getState().contains(at.STATE_CHECKED):
            mark(entry)
    key("ctrl+Return")
    contains("Caixa active · ubuntu")
    contains("Caixa nova · fedora")
    screen("v12-S09-duas")
    key("alt+2")
    go("Beta · Manual")
    key("F2")
    destination(1)
    key("ctrl+s")
    contains("Versão salva.")
    go("Beta · Manual")
    key("F2")
    destination(2)
    contains("Preferida do perfil · pendente")
    press("Escolher caixa exclusiva")
    seen("nova · Ativa")
    key("ctrl+q")
    press("Descartar")
    assert app.wait(5)==0
    print("Catálogo, OCI, vínculos, privacidade e criação OK",flush=True)

if __name__=="__main__":
    try:
        if os.getenv("INSTALLAPPS_FIXTURE"):
            box_journey()
        elif os.getenv("INSTALLAPPS_GUI_V03"):
            gui_v03()
        elif os.getenv("INSTALLAPPS_GUI_V04"):
            gui_v04()
        else:
            main()
        print("AT-SPI OK")
    finally:
        if app.poll() is None:
            try:
                stop_app(signal.SIGTERM)
            except subprocess.TimeoutExpired:
                stop_app(signal.SIGKILL)
