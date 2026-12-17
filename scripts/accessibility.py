"""Driver externo. Ações de teclado via X11 e observações via AT-SPI."""
import os
import subprocess
import time
import pyatspi as at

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
    app=subprocess.Popen([os.environ["INSTALLAPPS_BIN"]],start_new_session=True)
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

def screen(name):
    if os.getenv("CAPTURE"):
        subprocess.run(["import","-window","root","docs/"+name+".png"],check=True)

def main():
    launch()
    seen("Criar perfil")
    assert wait(focused).name=="Nome do perfil"
    key("Tab")
    key("shift+Tab")
    type_text("Bruno")
    press("Criar perfil")
    seen("Criar script")
    screen("inicio")
    key("alt+4")
    press("Novo agente")
    seen("Nome do agente")
    go("Nome do agente")
    type_text("Meu chat")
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
    press("Preparar solicitação")
    seen("Copiar solicitação")
    press("Copiar solicitação")
    go("Colar ou digitar resposta")
    type_text("printf '%s\\n' 'Exemplo concluído'")
    mark("Tratar como Bash puro")
    press("Analisar resposta")
    seen("Usar no editor")
    press("Usar no editor")
    seen("Salvar versão")
    key("ctrl+s")
    seen("Adicionar a grupo")
    press("Adicionar a grupo")
    seen("Nome do novo grupo")
    go("Nome do novo grupo")
    type_text("Essenciais")
    press("Adicionar ao fim")
    seen("Essenciais · 1 scripts")
    x("search","--onlyvisible","--name","InstallApps$","windowfocus")
    key("Tab")
    mark("Essenciais · 1 scripts")
    press("Revisar instalação")
    seen("Confirmar instalação…")
    screen("revisao")
    press("Confirmar instalação…")
    auth="Revisei os scripts e autorizo esta execução"
    seen(auth)
    mark(auth)
    press("Executar agora")
    seen("Resultado")
    wait(lambda:any("Exemplo concluído" in w.queryText().getText(0,-1) for w in all_nodes() if w.getRoleName()=="text"))
    screen("resultado")
    x("search","--onlyvisible","--name","InstallApps$","windowfocus")
    transfer()

def transfer():
    path=os.environ["HOME"]+"/bruno.installapps.json"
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
    seen("Importar como novo perfil")
    go("Nome da cópia")
    key("ctrl+a")
    type_text("Copia")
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
    key("ctrl+q")
    assert app.wait(5)==0

if __name__=="__main__":
    try:
        main()
        print("AT-SPI OK")
    finally:
        if app.poll() is None:
            app.terminate()
            app.wait(5)
