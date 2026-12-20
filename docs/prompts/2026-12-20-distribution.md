# InstallApps — Distribuição, atualização e documentação

## 1. Objetivo

Simplificar a instalação, atualização, manutenção e remoção
do próprio InstallApps em sistemas Linux.

Investigar possíveis divergências entre o executável
compilado, instalado e efetivamente iniciado pelo usuário.

Implementar uma distribuição AppImage quando tecnicamente
viável, preservando a instalação nativa existente.

Preparar o InstallApps para gerenciar sua própria
atualização de maneira controlada.

Melhorar a documentação do projeto utilizando diagramas
Mermaid sobre arquitetura, banco de dados e organização
dos agentes de desenvolvimento.

## 2. Estado inicial

A GUI v0.4 foi concluída no commit 5318ac7.

Os contratos públicos vigentes são v1.4.

A aplicação utiliza Rust, GTK4, SQLite, Git, Bash,
Flatpak, Podman e Distrobox.

O ambiente principal do autor é Bazzite KDE.

O desenvolvimento ocorre principalmente em uma
Distrobox Ubuntu 24.04.

Consulte:

- AGENTS.md.
- DOCS-AGENTS.md.
- Instruções das crates afetadas.
- scripts/build-release.sh.
- scripts/install.sh.
- scripts/test-install.sh.
- docs/user/installation.md.
- docs/development/architecture.md.
- Documentação das interfaces e contratos.
- Configuração existente do GitHub Actions.

Verifique o estado real do repositório.

Preserve alterações locais preexistentes.

## 3. Organização do trabalho

Divida a implementação nas seguintes etapas:

1. Diagnóstico da instalação atual.
2. Identificação de versões e compilação.
3. Diagnóstico do catálogo Flatpak.
4. Simplificação da instalação.
5. Empacotamento AppImage.
6. Planejamento e implementação da autoatualização.
7. Integração visual.
8. Documentação e diagramas.
9. Testes e validação.

Utilize agentes especializados somente quando necessário.

Priorize um especialista por vez.

Mantenha checkpoints ao concluir etapas significativas,
permitindo continuar em uma nova sessão.

Não carregue documentação histórica irrelevante.

## 4. Diagnóstico da instalação atual

O usuário relata que executou o instalador, mas alguns
recursos recentes aparentemente não estão disponíveis.

Investigue:

- Se o executável instalado corresponde ao compilado.
- Se o instalador pode reutilizar artefatos antigos.
- Se existem instalações duplicadas.
- Se o lançador desktop aponta para o caminho esperado.
- Se existem atalhos exportados por Distrobox.
- Se uma instância GTK anterior pode continuar ativa.
- Se a atualização substitui corretamente o executável.
- Se existe divergência entre PREFIX, HOME e XDG.
- Se o ambiente de compilação está sendo confundido
  com o ambiente de execução.

Diferencie o código observado no repositório das
condições reais da máquina.

Não presuma que a dev-box possui acesso suficiente
para inspecionar o sistema principal.

Implemente um diagnóstico local reutilizável que permita
ao usuário identificar esses problemas no host.

Não remova automaticamente instalações duplicadas
ou arquivos desconhecidos.

## 5. Identificação da compilação

Implemente identificação rastreável de cada build.

Considere disponibilizar:

installapps --version
installapps --build-info
installapps --diagnose

Apresente, conforme disponível:

- Versão do aplicativo.
- Identificador do commit utilizado na compilação.
- Estado de alterações locais durante o build.
- Arquitetura.
- Perfil de compilação.
- Formato de distribuição.
- Caminho do executável em utilização.
- Ambiente atual.
- Versão dos contratos.
- Versão da GUI.

Evite valores fixos que possam ficar desatualizados.

Garanta que uma nova compilação reflita corretamente
alterações relevantes do Git e do código.

Preserve builds a partir de arquivos de origem sem
diretório .git, utilizando identificação alternativa
documentada quando necessário.

Não exponha credenciais, variáveis secretas ou conteúdo
pessoal no diagnóstico.

Permita gerar um relatório sanitizado para suporte.

## 6. Diagnóstico e correção do catálogo Flatpak

O usuário relata dificuldade para atualizar o catálogo
de aplicativos Flatpak.

Investigue especificamente:

- Presença do executável Flatpak.
- Disponibilidade e carregamento da libflatpak.
- Remotos configurados no escopo de usuário.
- Remotos configurados no escopo do sistema.
- Flathub configurado somente no sistema.
- Remotos desabilitados ou considerados inelegíveis.
- Validação de chaves GPG.
- Disponibilidade dos metadados AppStream.
- Permissões e validade do cache.
- Erros de rede e atualização.
- Execução dentro de uma Distrobox.
- Diferenças entre execução nativa e AppImage.

Apresente mensagens específicas para cada situação
relevante.

Diferencie:

- Catálogo vazio.
- Nenhum resultado encontrado.
- Flatpak indisponível.
- Ausência de remoto de usuário.
- Existência exclusiva de remoto do sistema.
- Metadados desatualizados.
- Falha de atualização.
- Cache indisponível.

Não crie remotos automaticamente.

Não utilize silenciosamente um remoto de sistema para
preparar uma instalação no escopo de usuário.

Se o suporte aos remotos do sistema exigir novos
contratos, documente a alteração proposta.

Preserve o funcionamento da biblioteca local.

Verifique também se as operações individuais da GUI v0.4
estão acessíveis conforme as capacidades declaradas,
a revisão ativa e a confirmação local.

Melhore a orientação quando determinada operação
não estiver disponível.

## 7. Simplificação do instalador nativo

Preserve a instalação por usuário, sem privilégios
administrativos.

Simplifique o procedimento para que o usuário não precise
extrair manualmente arquivos e navegar por diretórios
temporários.

Crie uma entrada de instalação documentada e consistente.

Considere disponibilizar um instalador na raiz:

./install.sh --install
./install.sh --update
./install.sh --check
./install.sh --uninstall
./install.sh --help

Preserve compatibilidade com os comandos existentes
quando tecnicamente apropriado.

O instalador deve:

- Identificar a arquitetura.
- Verificar os requisitos.
- Distinguir instalação nova de atualização.
- Identificar a versão atual.
- Identificar a versão candidata.
- Verificar a integridade do pacote.
- Informar o caminho de instalação.
- Conferir o lançador desktop.
- Detectar uma instância ainda em execução.
- Preservar os dados pessoais.
- Permitir recuperação em caso de falha.

Ao atualizar uma versão que esteja em execução,
oriente o usuário a encerrá-la ou implemente uma
transição controlada e autorizada.

Não mate processos indiscriminadamente.

Preserve o mecanismo de proteção contra substituição de
arquivos externos ao InstallApps.

Não utilize sudo.

Não altere diretórios protegidos do sistema.

## 8. Distribuição AppImage

Investigue e implemente um processo reproduzível de
empacotamento AppImage para Linux x86_64.

Consulte a documentação oficial atual do AppImage e
das ferramentas de empacotamento escolhidas.

Considere uma estrutura de AppDir compatível com:

- Executável Rust.
- GTK4.
- GLib e GIO.
- Recursos gráficos.
- Ícone oficial.
- Arquivo desktop.
- Bibliotecas necessárias.
- Licença MIT.
- Dependências redistribuíveis.

Verifique as licenças de terceiros antes de incorporar
bibliotecas ao pacote.

Não incorpore indiscriminadamente componentes críticos
do sistema operacional.

Investigue a compatibilidade entre as bibliotecas
empacotadas e as ferramentas executadas no host.

O AppImage precisa preservar o uso correto de:

- Git.
- Bash.
- Flatpak.
- libflatpak.
- Podman.
- Distrobox.
- Recursos do ambiente gráfico.
- Diretórios XDG.

Evite que variáveis de ambiente internas do AppImage
contaminem os processos externos iniciados pelo programa.

Não utilize o diretório temporário de montagem do
AppImage como local persistente de instalação.

Quando aplicável, utilize a localização real do arquivo
AppImage para integração e atualização.

Implemente:

scripts/build-appimage.sh
scripts/test-appimage.sh

Ou arquivos equivalentes consistentes com a organização
atual do projeto.

Gere o artefato dentro de target/ ou diretório equivalente
ignorado pelo Git.

Não versione binários compilados.

Não declare compatibilidade com Bazzite, Ubuntu ou outras
distribuições sem evidências adequadas.

Preserve o pacote nativo como alternativa.

## 9. Integração com o ambiente desktop

Permita instalar o AppImage para o usuário atual com
integração ao menu de aplicativos.

Considere uma estrutura estável semelhante a:

~/.local/opt/installapps/
~/.local/bin/installapps
~/.local/share/applications/
~/.local/share/icons/

Respeite as configurações XDG existentes.

Mantenha um identificador desktop consistente entre
as distribuições suportadas.

Evite entradas duplicadas no menu do KDE.

Detecte instalações anteriores gerenciadas pelo próprio
InstallApps.

Ofereça migração controlada entre instalação nativa e
AppImage, mediante confirmação.

Não remova lançadores externos sem comprovar sua origem.

A desinstalação deve preservar por padrão:

- Perfis.
- Banco SQLite.
- Histórico Git.
- Scripts.
- Preferências.
- Dados privados.
- Exportações.

## 10. Atualização do próprio InstallApps

O autor deseja utilizar o InstallApps para atualizar
o próprio InstallApps.

Avalie e implemente a solução mais simples e confiável
compatível com a arquitetura atual.

O fluxo desejado é:

1. Consultar explicitamente versões disponíveis.
2. Comparar versão instalada e candidata.
3. Exibir alterações e origem.
4. Solicitar aprovação.
5. Baixar o pacote aprovado.
6. Verificar autenticidade e integridade.
7. Preparar a substituição.
8. Encerrar a instância atual de forma controlada.
9. Concluir a substituição.
10. Verificar o novo executável.
11. Permitir recuperação da versão anterior.

Considere utilizar um atualizador externo pequeno
e independente do processo gráfico principal.

Não dependa de um processo filho que seja encerrado
automaticamente junto com o supervisor do InstallApps.

Não substitua diretamente o executável durante uma
operação ativa sem uma estratégia segura de transição.

Não interrompa instalações ou operações em andamento.

Não execute comandos arbitrários obtidos de respostas
remotas.

Não utilize curl | bash como mecanismo de atualização.

Não realize atualizações silenciosas.

Não instale versões de desenvolvimento ou pré-lançamentos
sem escolha explícita do usuário.

Não permita downgrade silencioso.

### Recuperação

Preserve a última versão funcional durante a atualização.

Considere a compatibilidade do banco de dados antes
de restaurar uma versão anterior.

Nunca presuma que restaurar o executável também reverte
uma migração SQLite.

Planeje backup consistente antes de migrações incompatíveis.

Não apague dados existentes durante recuperação.

## 11. Script de manutenção do próprio InstallApps

Avalie disponibilizar um script oficial de manutenção
que possa ser importado para a biblioteca do InstallApps.

Considere suporte a:

--install
--check
--update
--uninstall
--help

A operação --update ainda não pertence ao protocolo
público v1.4 de operações individuais.

Não contorne essa limitação executando uma atualização
como se fosse uma instalação comum.

Não adicione --update ao contrato vigente sem aprovação.

Implemente o script externo quando possível e documente
a integração futura com a biblioteca.

Evite autorremoção durante a execução da própria aplicação.

A manutenção deve preservar os mesmos requisitos de
revisão, consentimento, integridade e rastreabilidade.

## 12. Interface de manutenção

Adicione em Preferências uma seção denominada:

"Sobre e atualizações"

Apresente:

- Nome do aplicativo.
- Versão instalada.
- Identificação da compilação.
- Formato de instalação.
- Arquitetura.
- Licença.
- Link para o GitHub.

Considere as ações:

- Buscar atualizações.
- Verificar instalação.
- Ver diagnóstico.
- Copiar diagnóstico sanitizado.
- Consultar alterações da versão.

Apresente informações avançadas sob demanda.

Quando houver atualização disponível, informe a versão
atual, versão candidata, origem e mudanças relevantes.

Não apresente ações funcionais fictícias caso uma
integração ainda dependa de contratos.

Preserve o padrão visual aprovado da GUI v0.4.

## 13. GitHub Actions e distribuição

Analise os workflows existentes.

Prepare um fluxo de geração de release que possa produzir:

- AppImage.
- Pacote nativo tar.gz.
- Checksum SHA-256.
- Metadados de versão.
- Assinaturas, quando a infraestrutura estiver configurada.

Utilize ferramentas de empacotamento com versões fixadas
e integridade verificável.

Diferencie checksums de garantias de autenticidade.

Não considere suficiente baixar um pacote e seu checksum
de uma mesma origem comprometida.

Avalie uma estratégia de assinatura de releases com uma
âncora de confiança previamente distribuída.

Não crie nem publique credenciais de assinatura.

Não publique releases, tags ou artefatos externos
automaticamente nesta tarefa.

Documente os passos que exigem configuração manual
do mantenedor.

## 14. Contratos arquiteturais v1.5

A versão aprovada dos contratos continua sendo v1.4.

Caso a atualização do aplicativo, o diagnóstico,
a integração de novos remotos ou a operação Update
exijam ampliação das interfaces públicas, produza:

docs/development/contracts-v1.5-proposal.md

Avalie a necessidade de tipos semelhantes a:

- BuildInfo
- InstallationInfo
- ReleaseInfo
- UpdatePlan
- UpdateConsent
- UpdateStatus
- UpdateSource

Avalie uma porta especializada para distribuição e
manutenção do próprio aplicativo.

Considere separadamente a atualização de aplicativos
gerenciados e a atualização do InstallApps.

Inclua na proposta:

- Limitação atual.
- Exemplo mínimo.
- Alternativas.
- Responsabilidades.
- Diff Rust mínimo.
- Impacto na persistência.
- Modelo de integridade e autenticação.
- Consentimento.
- Recuperação de falhas.
- Cancelamento.
- Compatibilidade com versões anteriores.
- Testes necessários.

Não altere contratos públicos sem aprovação explícita.

Prossiga integralmente com as tarefas independentes.

## 15. README e diagramas Mermaid

Atualize o README principal para explicar visualmente
a arquitetura, a persistência e o processo experimental
de desenvolvimento assistido por IA.

Preserve a apresentação humanizada e acessível do projeto.

Mantenha o foco inicial no problema que o InstallApps resolve
e em como utilizá-lo.

Adicione uma seção de conteúdo técnico após as informações
essenciais destinadas aos usuários.

Utilize diagramas Mermaid nativos do GitHub.

Não adicione imagens rasterizadas dos diagramas.

### Diagrama 1 — Arquitetura do software

Utilize flowchart ou outro formato Mermaid apropriado.

Represente, conforme o código real:

- Usuário.
- Desktop GTK4.
- Fachada InstallApps.
- Core.
- Portas arquiteturais.
- Adaptadores da Infra.
- SQLite.
- Git local.
- Flatpak.
- Podman e Distrobox.
- Agentes de inteligência artificial.
- Execução Bash.

Mostre a direção das dependências e explique a separação
entre domínio e infraestrutura.

Não invente componentes ainda não implementados.

### Diagrama 2 — Banco de dados

Utilize erDiagram.

Analise as migrações SQL existentes, incluindo 001,
002, 003 e quaisquer migrações posteriores.

Represente somente as tabelas, campos relevantes,
chaves primárias, chaves estrangeiras e cardinalidades
efetivamente existentes.

Diferencie relacionamentos lógicos de constraints
implementadas fisicamente.

Explique o que é armazenado em JSON, SQLite, Git e
diretórios locais.

Não represente entidades Rust como tabelas SQL quando
elas não existirem fisicamente no banco.

Disponibilize uma versão simplificada no README e,
se necessário, a versão detalhada na documentação técnica.

### Diagrama 3 — Organização dos agentes

Represente o fluxo experimental de desenvolvimento:

- Bruno define objetivos e aprova decisões.
- ChatGPT auxilia no desenho e na arquitetura.
- Codex coordenador integra e distribui tarefas.
- Agente GUI implementa a camada Desktop.
- Agente Backend implementa Core e Infra.
- Contratos públicos estabelecem as fronteiras.
- Testes e documentação registram as alterações.
- Git preserva o histórico.

Diferencie os agentes utilizados no desenvolvimento
dos agentes de IA configurados dentro do aplicativo.

Não apresente a participação humana ou da IA de maneira
enganosa.

### Diagrama 4 — Ciclo de vida dos scripts

Considere também demonstrar:

- Descoberta do aplicativo.
- Preparação do rascunho.
- Revisão.
- Versionamento.
- Declaração e confirmação de capacidades.
- Planejamento.
- Autorização.
- Execução.
- Histórico.

Utilize detalhes recolhíveis quando necessário para
preservar a legibilidade do README.

Valide a sintaxe Mermaid com ferramenta compatível
quando disponível.

Não invente resultados de renderização.

## 16. Testes e validação

Implemente testes para:

- Instalação limpa.
- Atualização de uma instalação existente.
- Reinstalação da mesma versão.
- Identificação correta do executável.
- Atualização de pacote antigo.
- Arquitetura incompatível.
- Pacote corrompido.
- Falha durante substituição.
- Recuperação da instalação anterior.
- Instância já aberta.
- Preservação de dados.
- Lançadores duplicados.
- Desinstalação.
- Ausência de dependências.
- Integração com o menu desktop.
- Funcionamento offline.
- Ausência de remotos Flatpak de usuário.
- Flathub exclusivamente no sistema.
- Execução utilizando o AppImage.

Utilize diretórios temporários, ambientes isolados,
fixtures e serviços simulados.

Não modifique a instalação pessoal do usuário durante
os testes automatizados.

Não execute instalações reais de aplicativos de terceiros.

Preserve os testes, a cobertura e as garantias existentes.

## 17. Documentação e commits

Atualize:

- README.md.
- Documentação de instalação.
- Guia de atualização.
- Guia de desinstalação.
- Solução de problemas.
- Documentação de arquitetura.
- Documentação de persistência.
- Documentação dos agentes.
- Histórico dos prompts.

Registre integralmente esta solicitação.

Mantenha o README conciso e transfira detalhes
operacionais extensos para docs/.

Não versione binários, AppImages, pacotes compilados,
caches ou assinaturas privadas.

Realize commits incrementais seguindo Conventional
Commits em inglês.

Não altere a versão pública da aplicação sem autorização.

Não faça push ou publicação de releases.

## 18. Entrega

Apresente:

- Causas identificadas para os problemas relatados.
- Hipóteses que ainda dependam da máquina real.
- Alterações no instalador.
- Situação do AppImage.
- Procedimento simplificado de instalação.
- Procedimento de atualização.
- Estratégia de recuperação.
- Situação da autoatualização.
- Diagramas Mermaid adicionados.
- Testes realizados.
- Cobertura.
- Commits.
- Limitações restantes.
- Proposta dos contratos v1.5, quando necessária.

Entregue comandos separados para a dev-box e para
o sistema principal Bazzite.

Não encerre a tarefa enquanto existirem atividades
independentes autorizadas e executáveis.
