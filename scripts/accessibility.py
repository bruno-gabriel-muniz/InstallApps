"""Driver externo. Ações de teclado via X11 e observações via AT-SPI."""
import os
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

def launch():
    global app
    app=subprocess.Popen([os.environ["INSTALLAPPS_BIN"]],cwd=os.environ["XDG_RUNTIME_DIR"],start_new_session=True)
    wait(lambda: any(w.getRoleName()=="frame" for w in all_nodes()))

def focused():
    return next((w for w in nodes(desktop) if focus(w)),None)

def go(name):
    for _ in range(70):
        w=wait(focused)
        if w.name==name:
            return w
        key("Tab")
        wait(lambda: not focus(w))
    dump()
    raise AssertionError("Sem foco em "+name)

def press(name):
    go(name)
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

def dialog_screen(name,title):
    if os.getenv("CAPTURE"):
        time.sleep(.2)
        window=subprocess.check_output(["xdotool","search","--onlyvisible","--name","^"+title+"$"],text=True).splitlines()[0]
        subprocess.run(["import","-window",window,"docs/"+name+".png"],check=True)

def screen(name):
    if os.getenv("CAPTURE"):
        time.sleep(.24)
        window=subprocess.check_output(["xdotool","search","--onlyvisible","--name","InstallApps$"],text=True).strip().splitlines()[0]
        subprocess.run(["import","-window",window,"docs/"+name+".png"],check=True)

def main():
    launch()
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
    x("search","--onlyvisible","--name","InstallApps$","windowsize","1440","960")
    wait(lambda:columns()[0][2]==594)
    screen("inicio")
    preferences_preview()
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
    key("Tab")
    key("Tab")
    key("Tab")
    key("Tab")
    key("space")
    key("Down")
    key("Return")
    press("Pedir à IA")
    seen("Preparar solicitação")
    go("O que deseja instalar ou mudar?")
    type_text("Prepare o app de exemplo")
    screen("S04-A")
    press("Preparar solicitação")
    seen("0 campos")
    screen("S04-B")
    press("Continuar sem dados")
    seen("Copiar solicitação")
    expected=go("Solicitação completa").queryText().getText(0,-1)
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
    clipboard.set(sample)
    key("ctrl+v")
    def pasted():
        while GLib.MainContext.default().iteration(False):
            pass
        return focused().queryText().getText(0,-1)==sample
    wait(pasted)
    mark("Tratar como Bash puro")
    press("Analisar resposta")
    seen("Usar no editor")
    screen("S04-D")
    press("Usar no editor")
    seen("Salvar versão")
    go("Escrever código Bash")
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
    screen("S02-empty")
    press("Detalhes do script")
    seen("Arquivar")
    columns()
    screen("S02")
    key("Escape")
    press("Adicionar a grupo")
    seen("Nome do novo grupo")
    go("Nome do novo grupo")
    type_text("Essenciais")
    screen("D03")
    press("Adicionar ao fim")
    seen("Essenciais · 1 script")
    x("search","--onlyvisible","--name","InstallApps$","windowfocus")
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
    assert not seen("Executar agora").getState().contains(at.STATE_SENSITIVE)
    wait(lambda:focused().name=="Voltar")
    dialog_screen("D04","Confirmar instalação")
    mark(auth)
    press("Executar agora")
    seen("Resultado")
    in_column("Saída",1,"text")
    wait(lambda:any("Exemplo concluído" in w.queryText().getText(0,-1) for w in all_nodes() if w.getRoleName()=="text"))
    screen("resultado")
    x("search","--onlyvisible","--name","InstallApps$","windowfocus")
    transfer()

def transfer():
    path=os.environ["HOME"]+"/bruno.installapps.json"
    key("alt+6")
    seen("Exportar perfil ativo")
    screen("S13")
    press("Criar perfil")
    go("Nome do perfil")
    screen("S13-create")
    press("Cancelar")
    seen("Bruno  ▾")
    press("Exportar perfil ativo")
    go("Destino da cópia")
    type_text(path)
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
    key("ctrl+q")
    assert app.wait(5)==0

def refocus():
    x("search","--onlyvisible","--name","InstallApps$","windowfocus")
    if not focused():
        key("Tab")

def contains(fragment):
    return wait(lambda:next((w for w in all_nodes() if fragment in w.name),None))

def select(name,steps):
    go(name)
    key("space")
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
    assert not any(w.name=="Executar agora" for w in all_nodes())
    key("Escape")
    wait(lambda:not any(w.name=="Código integral" for w in all_nodes()))
    seen("Confirmar instalação…")
    key("Escape")
    seen("Adicionar a grupo")
    go("Exemplo · Meu chat")
    key("F2")
    seen("Editar script")
    seen("Distribuições")
    go("Distribuições")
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
    wait(separated)
    for width,height in [(1440,960),(1366,768),(1600,900),(1920,1080),(1180,760)]:
        x("search","--onlyvisible","--name","InstallApps$","windowsize",str(width),str(height))
        wait(lambda:next(w for w in all_nodes() if w.getRoleName()=="frame").queryComponent().getSize()[0]==width)
        wait(separated)
        if width==1440:
            screen("editor")
        else:
            screen("S03-"+str(width))
        assert seen("Fechar").queryComponent().getExtents(at.WINDOW_COORDS)[0] > width-420
    key("Escape")
    wait(lambda:focused().name=="Editor Bash")
    key("ctrl+shift+p")
    seen("Distribuições")
    press("Fechar")
    press("Editor Bash")
    go("Escrever código Bash")
    key("ctrl+shift+a")
    seen("Preparar solicitação")
    key("alt+Left")
    seen("Salvar versão")
    key("alt+2")
    seen("Continuar editando")
    dialog_screen("D08","Alterações pendentes")
    press("Descartar")
    refocus()
    seen("Adicionar a grupo")
    key("F5")
    seen("Novo script")
    press("Filtros")
    seen("Filtro de compatibilidade")
    key("Escape")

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

def theme_editor(name):
    x("search","--onlyvisible","--name","InstallApps$","windowsize","1440","960")
    key("alt+2")
    press("Editar")
    in_column("Escrever código Bash",1,"text")
    screen("theme-"+name)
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
    x("search","--onlyvisible","--name","InstallApps$","windowsize","700","520")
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
    seen("Distribuições")
    assert not any(w.name=="Nome" for w in all_nodes())
    key("Escape")
    seen("Editor Bash")
    assert not any(w.name=="Salvar versão" for w in all_nodes())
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
    seen("Salvar versão")
    key("alt+3")
    press("Descartar")
    refocus()
    seen("Novo grupo")
    x("search","--onlyvisible","--name","InstallApps$","windowsize","1180","760")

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
    mark("Usar pré-prompt")
    press("Preparar solicitação")
    seen("0 campos")
    press("Selecionar tudo")
    contains("3 campos\nDistribuição · SENTINELA")
    assert seen("Distribuição · SENTINELA").getState().contains(at.STATE_CHECKED)
    press("Desmarcar tudo")
    seen("0 campos")
    mark("Distribuição · SENTINELA")
    screen("S04-B-selected")
    press("Conferir solicitação")
    press("Alterar seleção")
    assert seen("Distribuição · SENTINELA").getState().contains(at.STATE_CHECKED)
    press("Conferir solicitação")
    content=go("Solicitação completa").queryText().getText(0,-1)
    assert "SENTINELA" in content and "<<<DADOS" in content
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

def execute():
    press("Confirmar instalação…")
    mark("Revisei os scripts e autorizo esta execução")
    press("Executar agora")
    refocus()

def sequence():
    print("Ordenação, falha e cancelamento",flush=True)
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
    press("Revisar instalação")
    execute()
    seen("Cancelar instalação")
    pid=waiting_process()
    in_column("Mostrar saída",1,"text")
    mark("Pausar rolagem")
    screen("S10")
    key("alt+5")
    seen("Buscar script")
    press("Instalação em andamento")
    wait(lambda:any(w.name=="Pausar rolagem" and w.getRoleName()=="check box" and w.getState().contains(at.STATE_CHECKED) for w in all_nodes()))
    press("Cancelar instalação")
    seen("Continuar instalação")
    dialog_screen("D05","Cancelar instalação")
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
                press("Usar no editor")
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

def interruption():
    print("Reabertura após interrupção",flush=True)
    os.environ["GDK_DPI_SCALE"]="1.25"
    key("alt+2")
    mark("Espera · Meu chat")
    press("Revisar instalação")
    execute()
    pid=waiting_process()
    app.kill()
    app.wait(5)
    launch()
    seen("Bruno  ▾")
    key("alt+5")
    contains("Interrompida")
    contains("Cancelada")
    wait(lambda:not still_running(pid),10)
    assert not os.path.exists(os.environ["HOME"]+"/fixture.pid")

if __name__=="__main__":
    try:
        main()
        print("AT-SPI OK")
    finally:
        if app.poll() is None:
            app.terminate()
            app.wait(5)
