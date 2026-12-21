use super::*;
const HELP: &[(&str, &str)] = &[
    (
        "Primeiros passos",
        "Crie um perfil local. Escreva um script ou peça ajuda. Salve, agrupe e revise antes de instalar. Para experimentar use o exemplo de saída.",
    ),
    ("Atalhos", shortcuts::GUIDE),
    (
        "Buscar aplicativos",
        "Alt+8 abre Explorar. Procure por nome, alias, descrição ou ID no catálogo local e na biblioteca do perfil. Atualizar catálogo consulta os remotos Flatpak de usuário. Use as setas e Enter para escolher. Esc fecha a ficha e outro Esc limpa a busca. Se o nome for novo, escolha Criar a partir da pesquisa.",
    ),
    (
        "Preparar instalação",
        "Prefira Flatpak de usuário quando disponível. Preparar rascunho Flatpak confere o remoto e abre o Bash sem instalar. Use Distrobox para separar dependências em uma caixa que compartilha a pasta pessoal. Em Gerenciar script, revise a instalação ou a remoção da revisão salva.",
    ),
    (
        "Buscar distribuição e versão",
        "Busque pelo nome e pela versão, como Ubuntu 24.04. Confira quem publicou a imagem. Verificar imagem consulta o registro para conferir o digest e a arquitetura sem baixar a imagem. Revisar criação usa essa referência fixada.",
    ),
    (
        "Inserir referência manual",
        "Confira com o fornecedor o digest para a sua arquitetura. Use registro/repositório@sha256: seguido dos 64 dígitos hexadecimais minúsculos, sem a tag. Revise a referência antes de autorizar a criação da caixa parada.",
    ),
    (
        "Buscar no texto",
        "Ctrl+F · Enter procura a próxima ocorrência. Esc volta ao texto.",
    ),
    (
        "Script e Bash",
        "Um script é texto com comandos. Bash é o programa que os interpreta. Verificar sintaxe não prova segurança. Confira rede, remoção e arquivos pessoais.",
    ),
    (
        "Agentes",
        "O agente manual recebe o pedido por cópia. Modelo é o programa de IA. O objetivo descreve o uso pretendido. Escolha as operações e o nível da resposta no pedido. O nível técnico de Minha máquina e os demais dados só são compartilhados se você os selecionar. Confira o texto integral. Confira o modelo no Ollama se a conexão falhar.",
    ),
    (
        "Git e versões",
        "Cada versão salva tem um registro local chamado commit. Git mantém esses registros. O hash resume os bytes para detectar alterações. Para instalar a partir de Git, confirme a origem na documentação do mantenedor e verifique a assinatura ou evidência equivalente. A sugestão da IA exige conferência humana.",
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
        "Glossário",
        "Uma revisão é uma versão imutável. O destino indica onde o Bash vai rodar. Um plano fixa a ordem, os destinos e as versões antes da autorização. Um requisito ausente impede a execução.",
    ),
    (
        "Solução de falhas",
        "Se um comando estiver ausente, confira os requisitos no ambiente escolhido. Corrija a dependência nesse destino e verifique outra vez. Para falhas de salvamento confira espaço, Git e sintaxe. Em um resultado com erro, use Pedir correção à IA. Selecione apenas a saída necessária. Compare a proposta com o Bash da revisão que falhou e salve uma nova versão antes de aprovar outra execução.",
    ),
    (
        "Nome do perfil",
        "Escolha um nome único neste computador, de 1 a 80 caracteres.",
    ),
    (
        "Criar perfil",
        "Cria uma biblioteca vazia só neste computador.",
    ),
    (
        "Perfil atual",
        "Troque de perfil, configure o computador ou acesse arquivos.",
    ),
    (
        "Criar script",
        "Ctrl+N · Abra um rascunho sem executar comandos.",
    ),
    ("Novo script", "Ctrl+N · Comece uma versão em branco."),
    (
        "Experimentar exemplo",
        "Abre um comando que só imprime uma mensagem. Confira antes de salvar.",
    ),
    ("Editar", "Abra o conteúdo atual. Salvar cria outra versão."),
    (
        "Nome",
        "Identifique o script com até 80 caracteres e sem espaços nas pontas.",
    ),
    (
        "Descrição",
        "Resuma a finalidade e a manutenção em até 2.000 caracteres.",
    ),
    (
        "Agente",
        "Sugestão para pedidos futuros. Sem agente permite escrever diretamente.",
    ),
    (
        "Escrever código Bash",
        "Use Tab para sair do editor e Indentar para inserir quatro espaços.",
    ),
    (
        "Distribuições",
        "IDs em minúsculas, como ubuntu ou bazzite. Vazio aceita qualquer distribuição.",
    ),
    (
        "Arquiteturas",
        "Informe por exemplo x86_64 ou aarch64. Vazio não restringe.",
    ),
    (
        "Comandos necessários",
        "Nomes de executáveis sem opções, como flatpak. Todos devem estar disponíveis.",
    ),
    (
        "Usar ambiente escolhido",
        "Preenche o ambiente atual ou verifica a disponibilidade da caixa selecionada.",
    ),
    (
        "Trocar agente",
        "Muda a associação sem alterar versões existentes.",
    ),
    (
        "Arquivar",
        "Retira o script da biblioteca ativa e dos grupos. O histórico permanece e o aplicativo continua no destino.",
    ),
    (
        "Versões",
        "Leia e compare versões, da mais recente para a mais antiga.",
    ),
    (
        "Diferenças",
        "Linhas retiradas têm sinal de menos e as novas, sinal de mais.",
    ),
    (
        "Restaurar como nova versão",
        "Abre o conteúdo anterior para salvar outra versão.",
    ),
    (
        "Nome do agente",
        "Identifique o serviço ou chat pelo nome que preferir.",
    ),
    (
        "Tipo",
        "Manual exige cópia e colagem. Ollama pode receber o pedido confirmado.",
    ),
    (
        "Modelo",
        "Use o nome exato que o Ollama mostra entre os modelos instalados.",
    ),
    (
        "Testar conexão",
        "Consulta apenas a lista de modelos no endereço local.",
    ),
    (
        "Definir como padrão",
        "Sugere este agente ao criar novos scripts.",
    ),
    (
        "Usar pré-prompt",
        "Desmarque para retirar a orientação e todos os dados automáticos do pedido.",
    ),
    (
        "Preparar solicitação",
        "Reúne o texto para conferência. Não envia nada.",
    ),
    (
        "Escolher dados para este pedido",
        "Marque somente o que aceita compartilhar desta vez.",
    ),
    (
        "Enviar ao modelo",
        "Envia o texto conferido ao Ollama. O processamento pode não ser local.",
    ),
    (
        "Cancelar pedido",
        "Deixa de esperar. O serviço pode continuar processando.",
    ),
    (
        "Analisar resposta",
        "Separa o código da explicação sem executar comandos.",
    ),
    (
        "Usar no editor",
        "Substitui o rascunho em memória, sem salvar nem instalar.",
    ),
    (
        "Novo grupo",
        "Ctrl+N · Organize uma sequência reutilizável de scripts.",
    ),
    (
        "Adicionar a grupo",
        "Acrescenta a seleção ao fim. Scripts repetidos entram uma única vez.",
    ),
    ("Subir", "Alt+↑ · Move o item uma posição para cima."),
    ("Descer", "Alt+↓ · Move o item uma posição para baixo."),
    (
        "Retirar",
        "Remove só deste grupo. O script continua disponível.",
    ),
    (
        "Salvar grupo",
        "Ctrl+S · Guarde o nome e a ordem dos scripts.",
    ),
    (
        "Revisar novamente",
        "Cria um plano novo com as versões ativas de hoje.",
    ),
    (
        "Remover deste plano",
        "Recalcula a revisão sem alterar o grupo salvo.",
    ),
    (
        "Confirmar instalação…",
        "Confira o total e os destinos antes de autorizar o plano.",
    ),
    (
        "Cancelar instalação",
        "Interrompa os comandos. Mudanças já feitas podem permanecer.",
    ),
    (
        "Pausar rolagem",
        "Mantém a posição de leitura durante a execução.",
    ),
    (
        "Copiar saída",
        "O registro pode conter dados pessoais. Confira antes de compartilhar.",
    ),
    ("Abrir execução", "Veja o resultado registrado por etapa."),
    (
        "Exportar perfil ativo",
        "Prepare uma cópia legível. Não inclua segredos.",
    ),
    (
        "Conferir arquivo",
        "Valida a cópia e mostra as quantidades antes de importar.",
    ),
    (
        "Importar como novo perfil",
        "Cria outra biblioteca local sem executar os scripts recebidos.",
    ),
    (
        "Aparência",
        "Veja a paleta agora. Salve para usar em novas sessões.",
    ),
    (
        "Tempo máximo por script em segundos",
        "Informe de 10 a 7200. O padrão é 900 segundos.",
    ),
    (
        "Salvar preferências",
        "Ctrl+S · Aplica as escolhas aos próximos pedidos e planos.",
    ),
    (
        "Detectar neste computador",
        "Escolha quais categorias serão lidas agora. Cada coleta requer nova seleção.",
    ),
    (
        "Detectar seleção",
        "Lê as fontes locais marcadas para a prévia temporária.",
    ),
    (
        "Buscar caixas locais",
        "Lista Distroboxes existentes, sem iniciar nenhuma.",
    ),
    (
        "Caixa preferida",
        "Nome de uma caixa Podman rootless. Confira o ambiente real na revisão.",
    ),
    (
        "Salvar neste computador",
        "Ctrl+S · Mantém estes dados locais sem autorizar compartilhamento.",
    ),
    (
        "Voltar",
        "Esc · Volte à tela anterior. Alterações no editor exigem decisão.",
    ),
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
        "Confirmar instalação",
        "Executa uma vez o plano de instalação autorizado.",
    ),
    (
        "Validar script",
        "Analisa a sintaxe e os requisitos do destino sem executar o conteúdo do Bash.",
    ),
    (
        "Verificar instalação",
        "Executa o Bash com a operação de verificação após revisão e autorização. O resultado registra a execução.",
    ),
    (
        "Remover",
        "Abre a revisão da desinstalação. Confira a declaração e autorize o plano para remover o aplicativo. Arquivar retira o script da biblioteca.",
    ),
    (
        "Protocolo e declaração da revisão",
        "Prepare as operações do Bash. Salve a revisão e declare as capacidades para o seu hash. Depois confira a declaração localmente para habilitar as opções adicionais.",
    ),
    (
        "Conferir capacidades",
        "Compare declaração, argumentos, revisão e Bash integral. A conferência habilita opções na biblioteca. Cada execução ainda precisa de plano e autorização próprios.",
    ),
    (
        "O que este script deve fazer?",
        "Escolha a intenção do rascunho. Uma revisão salva só habilita operações adicionais depois de declarar e conferir o código.",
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
pub fn shortcuts(u: &Ui) {
    show(u);
    if let Some(index) = HELP.iter().position(|item| item.0 == "Atalhos") {
        u.open_details(index);
    }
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
    for &(name, body) in HELP {
        let c = u.filterable_card(&b);
        let article = u.details(&c, name);
        label(&article, body);
        if name == "Minha máquina" && u.model.borrow().is_some() {
            button(&article, "Abrir Minha máquina", cb!(u=>machine::show(&u)));
        }
        let related = match name {
            "Buscar aplicativos" => "Preparar instalação",
            "Buscar distribuição e versão" => "Inserir referência manual",
            "Inserir referência manual" => "Minha máquina",
            "Preparar instalação" => "Script e Bash",
            "Ambiente" | "Privacidade" => "Minha máquina",
            "Minha máquina" | "Perfil e grupo" => "Privacidade",
            "Solução de falhas" | "Script e Bash" => "Ambiente",
            "Primeiros passos" => "Atalhos",
            _ => "Glossário",
        };
        if let Some(i) = HELP
            .iter()
            .position(|item| item.0 == related && item.0 != name)
        {
            button(
                &article,
                &format!("Leia também · {related}"),
                cb!(u=>u.open_details(i)),
            );
        }
        let searchable = format!("{name} {body}").to_lowercase();
        let featured = matches!(
            name,
            "Primeiros passos"
                | "Atalhos"
                | "Buscar aplicativos"
                | "Buscar distribuição e versão"
                | "Script e Bash"
                | "Agentes"
                | "Git e versões"
                | "Ambiente"
                | "Minha máquina"
                | "Perfil e grupo"
                | "Privacidade"
                | "Glossário"
                | "Solução de falhas"
        );
        c.set_visible(featured);
        e.connect_changed(move |e| {
            let query = e.text().to_lowercase();
            c.set_visible(if query.is_empty() {
                featured
            } else {
                searchable.contains(&query)
            })
        });
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn catalogue_has_unique_titles_and_shortcuts() {
        let mut titles = std::collections::HashSet::new();
        for (name, tip) in HELP {
            assert!(titles.insert(name) && !tip.trim().is_empty(), "{name}");
        }
        for (i, name) in NAV.iter().enumerate() {
            assert!(hint(name).contains(&format!("Alt+{}", i + 1)));
        }
        assert!(hint("Salvar versão").contains("Ctrl+S"));
        assert!(hint("Subir").contains("Alt+↑"));
        assert!(hint("Buscar aplicativos").contains("Alt+8"));
        assert!(hint("Inserir referência manual").contains("@sha256:"));
    }
}
