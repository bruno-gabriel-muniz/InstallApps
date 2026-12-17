use super::*;
const HELP: &[(&str, &str)] = &[
    (
        "Primeiros passos",
        "Crie um perfil local. Escreva um script ou peça ajuda. Salve, agrupe e revise antes de instalar. Para experimentar use o exemplo de saída.",
    ),
    (
        "Atalhos",
        "Tab e Shift+Tab percorrem controles. Setas escolhem opções. Espaço marca, Enter ativa. F6 e Shift+F6 alternam regiões. Alt+1 a 7 navega. Esc ou Alt+← volta. Alt+↑ e Alt+↓ movem o item na fila. Ctrl+N cria, Ctrl+S salva, Ctrl+F busca, F1 ou Ctrl+? abre ajuda. Ctrl+C e Ctrl+V copiam e colam. Use Indentar para quatro espaços.",
    ),
    (
        "Script e Bash",
        "Um script é texto com comandos. Bash é o programa que os interpreta. Verificar sintaxe não prova segurança. Confira rede, remoção e arquivos pessoais.",
    ),
    (
        "Agentes",
        "O agente manual recebe o pedido por cópia. Modelo é o programa de IA. Pré-prompt é a orientação opcional antes do objetivo. Revise os dados antes de compartilhar. Confira o modelo no Ollama se a conexão falhar.",
    ),
    (
        "Git e versões",
        "Cada versão salva tem um registro local chamado commit. Git mantém esses registros. O hash resume os bytes para detectar alterações, sem provar autoria. Instale Git se falhar ao salvar.",
    ),
    (
        "Ambiente",
        "Distribuição é a variante Linux. Arquitetura é a plataforma do processador. Requisito é uma condição necessária, como um comando. Flatpak distribui aplicativos e permite instalação por usuário.",
    ),
    (
        "Minha máquina",
        "O host é o sistema que hospeda o contêiner. Distrobox integra um contêiner, ou caixa, ao sistema e pode acessar sua pasta pessoal. Se a caixa estiver parada, inicie manualmente. Dados locais ficam fora do backup.",
    ),
    (
        "Perfil e grupo",
        "Perfil separa bibliotecas no mesmo usuário. Um grupo ordena scripts. O plano fixa as versões e o destino para uma execução. Timeout é o prazo por passo. Log é a saída registrada, que pode conter dados pessoais.",
    ),
    ("Privacidade", machine::NOTICE),
    (
        "Salvar versão",
        "Ctrl+S · Registra o conteúdo no Git local. Não executa o script.",
    ),
    (
        "Revisar instalação",
        "Examine código, mudanças, ambiente e avisos antes de autorizar.",
    ),
    (
        "Pedir à IA",
        "Prepare o pedido e confira o texto antes de copiar ou enviar.",
    ),
    (
        "Executar agora",
        "Inicia uma vez os scripts que você autorizou. Alterações não são desfeitas.",
    ),
    (
        "Verificar",
        "Examina a sintaxe e os requisitos do destino, sem instalar.",
    ),
    (
        "Copiar solicitação",
        "O texto exato ficará na área de transferência, inclusive os dados selecionados.",
    ),
    (
        "Tratar como Bash puro",
        "Marque só se a resposta inteira contiver comandos, sem prosa.",
    ),
    (
        "Destino de execução",
        "Escolha a caixa ou o ambiente onde o InstallApps foi iniciado.",
    ),
];
pub fn hint(s: &str) -> String {
    if let Some(i) = NAV.iter().position(|n| *n == s) {
        return format!("Alt+{} · Abrir {}", i + 1, s);
    }
    HELP.iter().find(|e| e.0 == s).map_or_else(
        || format!("{s} · Tab avança para o próximo controle."),
        |e| e.1.into(),
    )
}
pub fn show(u: &Ui) {
    let origin = u
        .frames
        .borrow()
        .last()
        .map(|f| f.title.clone())
        .unwrap_or_default();
    let b = u.page("Ajuda e atalhos", &format!("Ajuda local · {origin}"));
    let e = entry(&b, "Buscar na ajuda", "");
    e.set_widget_name("search");
    e.grab_focus();
    for (name, body) in HELP {
        let c = card(&b);
        heading(&c, name);
        label(&c, body);
        e.connect_changed(move |e| {
            c.set_visible(
                format!("{name} {body}")
                    .to_lowercase()
                    .contains(&e.text().to_lowercase()),
            )
        });
    }
}
