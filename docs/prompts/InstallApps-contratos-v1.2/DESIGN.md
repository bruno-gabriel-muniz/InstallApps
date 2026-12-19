# InstallApps — proposta de contratos v1.2

**Situação:** especificação para aprovação de Bruno e implementação posterior pelo Codex.
**Base auditada:** `main` em `404cf5d872024b47fc1082d59036f021e105d737` (18/12/2026).
**Blob de origem:** `848c066aec19ac0997513838ebf60dc36778f414` de `core/src/contracts.rs`.

## 1. Estado de partida

A [GUI v0.2](https://github.com/bruno-gabriel-muniz/InstallApps/blob/404cf5d872024b47fc1082d59036f021e105d737/docs/gui-v0.2.md) já está implementada, inclusive navegação, temas, editor, versões, fluxo de IA, revisão e execução, perfis e Minha máquina. O projeto possui empacotamento e instalador local. O [relatório do próprio projeto](https://github.com/bruno-gabriel-muniz/InstallApps/blob/404cf5d872024b47fc1082d59036f021e105d737/DOCS.md) descreve os testes e verificações locais. Esses resultados não foram reexecutados nesta revisão. A base contratual continua v1.1, incluindo `Outcome.script`, migração 002 e `resolve` antes de salvar. Preservar essas correções.

O documento [contratos-gui.md](https://github.com/bruno-gabriel-muniz/InstallApps/blob/404cf5d872024b47fc1082d59036f021e105d737/docs/contratos-gui.md) identifica três limitações reais, que este pacote resolve:

| Limite | Contrato v1.2 | Telas |
|---|---|---|
| Uma caixa preferida para todo o perfil | Vínculo privado por script e seleção expressa | S03, S09, S17 |
| Não é possível criar caixa pela fachada | Porta de efeito BoxCreator e consentimento próprio | S18, D11, F16 |
| Contexto técnico só representa o host do app | Campos Site*, consultas autorizadas e disponibilidade de comandos | S04, S17 |

O arquivo `contracts-v1.2.rs` contém a proposta completa. `contracts-v1.2.patch` é o diff exato contra a base. Não aplicar ambos. Não alterar os modelos visuais aprovados nem reformular o núcleo.

## 2. Vínculo local de caixas

### Semântica

- `BoxBinding` pertence ao perfil e ao ID estável do script, não à revisão. É privado, não entra em `Target`, `Draft`, `Revision`, `Portable`, backup, Git, log ou prévia de IA. Nome é informativo e serve também para detectar mudanças de identidade; nunca é substituto de ID integral. Runtime é Podman, ID é 64 caracteres hexadecimais minúsculos. Reutilizar validação de nomes do núcleo e do runtime, sem interpolar comandos.
- `BoxSelection::Keep` preserva o vínculo existente; para script novo ou sem vínculo, utiliza a preferência já existente do perfil.
- `Preferred` remove explicitamente o vínculo do script ao salvar; usa a preferência do perfil, se existente. Essa preferência continua sendo resolvida por nome conforme contrato legado; somente uma escolha explícita é fixada por ID. Deixar claro na interface qual modalidade está em uso.
- `Explicit(BoxInfo)` seleciona caixa por nome, runtime e ID. Antes de persistir, enumerar novamente e conferir a identidade. Estado running é transitório, não pertence ao vínculo. Uma caixa existente parada pode ser vinculada como pendente; inspecionar/executar exige ativa e verificada. Nunca iniciar automaticamente. Se a referência mudou ou sumiu durante a escolha, rejeitar e solicitar revisão.
- Com destino Direct, Keep/Preferred removem vínculo ao salvar; Explicit é incompatível. Antes de salvar, nada é persistido.
- `resolve_draft(profile, script, destination, selection)` valida escopo de perfil, ID não nulo e não arquivado nesse perfil, resolve a escolha pelo núcleo sem precisar de Draft válido. Um ID novo é permitido. Não lê vínculos de outro perfil. Serve à tela de criação antes de haver Bash. A fachada existente `resolve` continua para consultar uma caixa concreta em Minha máquina. `inspect` ganha ID e seleção e usa a mesma resolução de `resolve_draft`. `plan` utiliza Keep e a mesma regra para cada script já salvo.
- Se um vínculo explícito estiver indisponível, parado, renomeado ou substituído por outra caixa de mesmo nome, bloquear a resolução e mostrar a causa. Nunca recorrer silenciosamente à preferida ou ao host. Usuário pode reescolher. Revalidar geração, identidade, requisitos e site no planejamento, aprovação e antes de cada passo, como no fluxo existente.
- Uma mudança apenas de vínculo, mesmo com Draft idêntico, é permitida e não cria revisão ou commit Git. Exige expected_head e geração atuais. Agente não pode ser alterado clandestinamente nessa operação: manter o agente existente e usar Assign para mudança exclusiva de agente, conforme o fluxo já aprovado. Se nem revisão nem vínculo mudou, manter rejeição de operação idêntica. Mudança de conteúdo mantém o comportamento de versionamento, inclusive autoria.

### Persistência

- Acrescentar `bindings` com serde default ao JSON de LocalContext. Banco v2 preexistente sem esse campo abre com lista vazia; nenhuma nova tabela nem versão SQLite é necessária. Validar contexto lido e candidatos (uma entrada por script ativo Distrobox, identidade completa e válida). Script diferente em outro perfil não serve de associação.
- `Write.context_update` permite atualizar contexto e catálogo/revisão na mesma transação sob a mesma geração. None conserva o contexto anterior. Em falha, nenhuma das duas mudanças fica persistida. Não introduzir nova gravação fora da transação nem aumentar geração duas vezes. Preservar comportamento existente de Git diante de falhas SQLite; não anunciar atomicidade de Git e SQLite além da oferecida hoje.
- Remover vínculo ao arquivar script ou mudar para Direct. Conservar vínculo ao editar preferências. `save_context(Some(...))` exige bindings iguais aos atuais (o desktop preserva-os), impedindo alterações por outro caminho. `save_context(None)` explicitamente apaga todo contexto, inclusive preferida e vínculos; avisar antes de confirmar. Scripts e revisões permanecem. Sem preferida, scripts Distrobox ficam pendentes de nova escolha.
- Alterações de catálogo/contexto invalidam planos de execução e criação do perfil. Dados legados e importações ficam sem vínculo individual. Exportação e Git não incluem identidades de runtime.

### UI

S03 destaca o destino efetivo (Ambiente atual, caixa preferida ou caixa exclusiva), seu estado e ações de escolher/verificar/criar. A seleção e o formulário continuam locais até Salvar. S09 mostra por passo o site efetivo e bloqueios. S17 permite mudar a preferida sem tocar em associações explícitas. Um grupo pode executar A e B em caixas distintas, cada qual revalidada; não mudar a caixa preferida para simular esse resultado.

## 3. Criação explícita de Distroboxes

### Fronteiras e fluxo

`BoxCreator` é uma sétima porta, separada de Environment (leitura) e Runner (Bash revisado). Atualizar a composição `core::service`, implementação de Service, fakes e `infra::connect`. O desktop só usa a fachada, nunca chama shell ou runtime diretamente.

1. S18/F16 recebe nome e imagem plenamente qualificada por digest (`registro/repositório@sha256:<64 hex>`), runtime Podman. Pode mostrar imagens locais qualificadas verificáveis; não inventar digest, não resolver tags implicitamente e não exigir download durante prévia. Uma futura busca de imagens remotas fica fora deste contrato.
2. `plan_box` confirma perfil, geração e disponibilidade do sistema, verifica especificação e conflito de nome inclusive em contêineres locais que não são Distroboxes. Somente runtime rootless local, não remoto, fora de contêiner, sem sudo. Validar sintaxe e limites antes de chamar processos. Não cria nem baixa nada. `BoxCheck` mostra presença local da imagem, espaço livre quando conhecido e avisos sanitizados. Espaço desconhecido não significa suficiente.
3. Exibir D11 com nome, imagem/digest, runtime, downloads possíveis, estimativa local de espaço/limitações, compartilhamento da home (Distrobox não é isolamento de segurança), e ausência de instalação/inicialização automática. Mostrar estado de bloqueio por falha de validação. A UI conserva plano exato e pede confirmação humana sem inferir consentimento de outra ação.
4. `BoxPlan.digest` calcula SHA-256 determinístico da representação completa do plano com digest vazio, incluindo ID, perfil, geração, spec, check. Registrar no núcleo em memória, apenas um por perfil. Nenhum plano fornecido pelo cliente vira autorização. `discard_box_plan(profile, plan)` é idempotente para ID que deixou de existir no perfil, não revoga outro ID, não afeta outros perfis e não toca runtime. Usar quando cancelar, sair da tela, trocar de perfil ou alterar spec. Substituir um plano revoga o anterior.
5. `create_box` consome uma vez o plano compatível com ID, mesmo se digest inválido, cancelado ou geração mudou. Verifica perfil/geração, exclusão mútua com execução de scripts e qualquer outra criação de caixa, e revalida spec e condições. Comparar a identidade completa e condições críticas; se a imagem que estava local desapareceu, a situação passou a exigir novo download, os avisos relevantes mudaram ou apareceu qualquer bloqueio, exigir nova revisão. Bytes livres podem variar sem mudar materialmente a autorização; falha de espaço conhecido/alteração relevante invalida o plano. Checar cancelamento antes do primeiro efeito. Guardar estado ativo até finalizar, sem manter o mutex durante processo longo; liberar em todos os retornos normais e erros.
6. A porta executa apenas criação aprovada, com argumentos separados e validados, runtime local e ambiente controlado, sem shell de composição, sudo, acesso remoto, criação de outra caixa, execução de Bash, exportação, inicialização, remoção ou alterações de configuração não aprovadas. Usar prazo máximo de 900 s para o efeito (independente de timeout dos scripts) e os mecanismos existentes de saída limitada, cancelamento e limpeza do grupo de processos. Verificar comportamento da versão de Distrobox/Podman suportada. Se não puder garantir digest ou condições autorizadas, falhar fechado. Se a imagem não estiver local, aquisição pelo digest só dentro do efeito autorizado e limitada pelo mesmo prazo. Nenhum fallback para tag.
7. Reenumerar o resultado por runtime, nome e ID, conferir identidade, rótulo Distrobox, imagem inspecionada vinculada ao digest aprovado e estado parado. Se operação falhar/cancelar após começar, consultar estado de forma limitada, informar possível resíduo (sem log bruto, caminhos ou credenciais) e nunca apagar automaticamente contêiner ou imagem. Não usar Runner, não criar Run de instalação, não modificar catálogo, histórico Git ou preferida. Não repetir automaticamente.
8. Na GUI, após sucesso, oferecer atualização da lista e seleção do novo destino no rascunho (se aplicável). Se caixa parada, orientar inicialização manual para verificá-la antes de executar; não afirmar que está pronta. Vínculo dedicado só existe depois de salvar o script com Explicit. Separar a criação de uma caixa por app, como opção, da instalação do app.

Referências técnicas para validar a implementação na versão suportada:
- https://distrobox.it/usage/distrobox-create/
- https://distrobox.it/usage/distrobox-init/
- https://docs.podman.io/en/latest/markdown/podman-pull.1.html

## 4. Contexto do destino para IA

### Origem e autorização

| Campos | Fonte |
|---|---|
| Os, Version, Arch, Managers, etc. existentes | Sistema onde o aplicativo está rodando, conforme collect |
| SiteOs, SiteVersion, SiteArch, SiteManagers | ExecutionSite.system da resolução atual |
| SiteTools | Environment::tools, comandos fixos SITE_TOOLS |

- `collect_site` aceita perfil existente, site exato, categorias Site* distintas e selecionadas. Verificar se site corresponde à resolução recém-obtida (Direct sem caixa, Distrobox pela identidade ativa), antes e depois das leituras. Em erro/mudança de identidade ou configuração verificada, descartar resultado. Trata-se de uma fotografia, não garantia de imutabilidade futura.
- Usar somente dados necessários ao campo solicitado; `tools` só é chamado quando SiteTools foi autorizado. Site* não são aceitos em collect do host nem em save_context. Não são persistidos ou exportados. Fatos retornados têm timestamp de coleta UTC e ordem determinística conforme seleção. Não enviar timestamps no prompt.
- `Environment::tools` devolve exatamente um ToolStatus para cada comando SITE_TOOLS em ordem canônica. Consultar disponibilidade por caminho de executável sem executar os comandos listados. Não listar diretórios, inventário de pacotes, ambiente ou caminhos. Available, Missing e Unknown são distintos. Unknown cobre verificação individual inconclusiva; falha global de ambiente é erro de coleta, não todos Missing. Validar a resposta da porta no núcleo e não serializar nomes arbitrários.
- SiteOs/SiteVersion/SiteArch/SiteManagers são valores técnicos sanitizados, com gramática restrita, limites de tamanho e sem texto de comando. Ausência de dado não vira suposição. Para SiteTools usar formato único e determinístico abaixo, com exatamente os comandos permitidos uma vez cada ou falhar. Valores desconhecidos não são ausentes. Sem caminhos, nomes de caixa, identificadores, hostnames, credenciais, variáveis ou saída bruta.

```text
presentes=bash,git | ausentes=curl,wget | desconhecidos=tar,gzip,unzip,python3,node,npm
```

Lista vazia representada por `-`. Conservar limite existente de 200 caracteres por fato. SiteManagers lista gerenciadores sanitizados e separados por vírgula ou `-` quando não identificados, sem inventar disponibilidade. Validar os novos campos em compose mesmo em chamadas externas na presença do pré-prompt. Valores retornados pela coleta não devem ser editáveis como identificadores técnicos livres na GUI. Dados são dados, nunca instruções. Conservar marcação do bloco de dados, recusa existente de envio automático com dados quando não se comprova processamento local e revisão humana da cópia manual. Nenhum dado automático quando o pré-prompt está desligado. Descartar seleção coletada/prévia ao trocar perfil ou destino, revalidar e recompor sob autorização atual antes de copiar/enviar. Não inserir automaticamente identificadores de caixa nem nomes em goal ou base. O texto e Bash fornecidos explicitamente pelo usuário continuam sujeitos à revisão existente.

### Pré-prompt e requisitos

Atualizar pré-prompt padrão sem substituir versões personalizadas existentes. Explicar separadamente ambiente do app e de instalação. Usar as informações do Site e respeitar a caixa escolhida. Se o ambiente técnico necessário não foi verificado, pedir informação. Gerar Bash para rodar dentro do destino, com verificação de ferramentas antes de qualquer etapa que dependa delas. Ausência de ferramenta não autoriza instalar no host, usar sudo, atravessar a fronteira ou criar caixa no Bash. Quando possível, oferecer alternativas compatíveis com privilégios do ambiente. Verificar requisitos localmente em inspect/plan/execute; o relatório enviado para IA não é aprovação de execução. A lista SITE_TOOLS é pequena e auxiliar; Target.requires continua a fonte dos requisitos declarados de cada script.

Em S04 e na seleção de dados, separar visualmente Máquina e Ambiente de instalação, usar seleção por categoria, Selecionar tudo e Limpar seleção explícitos, revisão legível antes de compartilhar. S17 pode usar a mesma coleta local por ação explícita para mostrar informações técnicas, sem compartilhá-las. Não preencher silenciosamente dados ausentes.

## 5. Invariantes e verificação

Preservar GUI v0.2 aprovada, geometria igual das colunas 2 e 3, última coluna vazia quando inativa, botões compactos, telas de versões/edição e temas. Usar as telas S18/D11/F16 já especificadas na documentação, sem nova identidade visual. Quando houver escolha de caixa usar a fachada. Não simular integração com dados fictícios em produção.

Garantir testes de comportamento descritos no prompt, incluindo migração legada, privacidade, identidade, geração, rollback, cancelamento, operação offline, integração UI e atalhos existentes. Não atualizar o arquivo de referência do contrato antes de aprovação explícita. Este documento e a proposta foram derivados da leitura do repositório, sem executar compilação ou testes Rust nesta sessão. O patch foi aplicado em cópia isolada do blob de origem e comparado com a versão integral.
