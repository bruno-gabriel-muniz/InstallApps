# InstallApps — Reestruturação da documentação e governança

## 1. Objetivo

Reorganize a documentação do InstallApps, melhore sua
apresentação no GitHub, estabeleça uma política de
versionamento de imagens, adicione a licença MIT e
formalize o registro dos prompts de desenvolvimento.

Execute esta tarefa preservando a arquitetura, os contratos
públicos, o comportamento da aplicação e as funcionalidades
existentes.

Realize o trabalho diretamente como agente coordenador.
Evite delegações desnecessárias para reduzir o consumo
de tokens.

## 2. Identidade do projeto

O InstallApps é um experimento pessoal de desenvolvimento
de software assistido por inteligência artificial.

Seu principal objetivo é resolver necessidades reais do
autor relacionadas à instalação, configuração e manutenção
de aplicativos em ambientes Linux.

O projeto também serve como espaço de experimentação de:

- Arquitetura de software.
- Desenvolvimento orientado a contratos.
- Desenvolvimento assistido por inteligência artificial.
- Coordenação de agentes especializados.
- Automação de instalações.
- Versionamento de scripts.
- Experiência do usuário.

O projeto está aberto a usuários interessados, sugestões,
discussões e contribuições externas.

Preserve sua natureza pessoal, experimental e prática.

Não apresente o projeto como produto comercial, solução
empresarial ou ferramenta pronta para atender universalmente
todos os usuários Linux.

Não invente compromissos de manutenção, suporte, estabilidade
ou compatibilidade.

## 3. Análise inicial

Antes de realizar alterações:

- Consulte os AGENTS.md aplicáveis.
- Verifique o estado atual do Git.
- Identifique a documentação existente.
- Identifique documentos redundantes ou desatualizados.
- Identifique quais documentos são utilizados pelos agentes.
- Localize referências cruzadas entre arquivos.
- Identifique imagens versionadas e seus respectivos tamanhos.
- Verifique arquivos de prompts ainda não versionados.
- Verifique declarações de licença existentes.
- Confira os metadados dos arquivos Cargo.toml.

Preserve alterações locais que não pertençam à tarefa.

Utilize buscas direcionadas e consulte somente os trechos
necessários da documentação histórica.

## 4. Reorganização da documentação

Adote uma estrutura semelhante à seguinte, ajustando-a
conforme as necessidades reais do repositório:

docs/
├── README.md
├── user/
│   ├── installation.md
│   ├── getting-started.md
│   └── troubleshooting.md
├── development/
│   ├── architecture.md
│   ├── contracts.md
│   ├── interfaces.md
│   └── testing.md
├── prompts/
│   ├── README.md
│   └── ...
└── assets/

Na raiz, mantenha:

- README.md
- AGENTS.md
- DOCS-AGENTS.md
- CONTRIBUTING.md
- LICENSE

Reorganize o conteúdo atual de DOCS.md entre documentos
especializados quando isso melhorar a navegação.

Caso DOCS.md continue sendo necessário para compatibilidade,
transforme-o em um índice conciso.

Não crie documentos vazios ou excessivamente fragmentados
apenas para satisfazer a estrutura sugerida.

Estabeleça uma fonte principal para cada informação.

Evite duplicação entre documentos. Prefira referências
relativas quando uma informação já estiver documentada.

Atualize todos os links e referências afetados, incluindo
aqueles existentes nas instruções dos agentes, scripts,
testes e documentação técnica.

Preserve o conteúdo histórico dos prompts arquivados.

## 5. Reformulação do README.md

Reescreva o README em português brasileiro, utilizando
linguagem natural, agradável, objetiva e tecnicamente
precisa.

O documento deve despertar interesse nos primeiros
parágrafos e permitir diferentes níveis de aprofundamento.

Considere quatro públicos:

1. Usuários com pouco conhecimento técnico.
2. Usuários Linux experientes.
3. Desenvolvedores interessados na arquitetura.
4. Pessoas interessadas no experimento de desenvolvimento
   assistido por inteligência artificial.

### Abertura

Apresente o projeto com:

- Nome.
- Descrição curta e memorável.
- Motivação pessoal.
- Problema que originou o projeto.
- Uma captura representativa da interface real.

Utilize como referência narrativa a experiência do autor
ao precisar reinstalar seu sistema Linux e reconstruir seu
ambiente de trabalho.

O autor utiliza Bazzite e Distrobox e deseja simplificar
a instalação e manutenção de seus aplicativos.

Não invente acontecimentos pessoais, depoimentos, resultados,
números ou motivações adicionais.

### Funcionalidades

Explique os benefícios práticos das funcionalidades
implementadas utilizando exemplos concretos.

Considere, conforme o estado real do código:

- Biblioteca de scripts.
- Histórico de versões.
- Grupos de instalação.
- Perfis.
- Integração opcional com inteligência artificial.
- Distroboxes.
- Revisão de comandos.
- Histórico de execuções.
- Importação e exportação.

Diferencie funcionalidades disponíveis, experimentais
e planejadas.

### Navegação

Ofereça caminhos claros para:

- Instalar o aplicativo.
- Conhecer os primeiros passos.
- Consultar requisitos e compatibilidade.
- Entender a arquitetura.
- Consultar o processo experimental de desenvolvimento.
- Contribuir com o projeto.

Utilize links relativos, títulos descritivos e organização
que favoreça a leitura rápida.

### Desenvolvimento assistido por IA

Inclua uma seção breve e transparente explicando como o
projeto é desenvolvido.

Aborde:

- Participação humana nas decisões arquiteturais.
- Definição e aprovação de contratos.
- Uso do ChatGPT para desenho e planejamento.
- Uso do Codex para implementação e testes.
- Especialização de agentes GUI e Backend.
- Registro histórico dos prompts.

Apresente o processo com honestidade, sem exagerar a
participação humana ou minimizar a utilização de IA.

Inclua um link para o histórico de prompts.

### Estilo editorial

- Utilize linguagem humana e acessível.
- Prefira exemplos a descrições abstratas.
- Evite excesso de termos técnicos na introdução.
- Explique conceitos como Bash e Distrobox quando necessário.
- Evite linguagem publicitária genérica.
- Evite adjetivos excessivos.
- Evite repetição.
- Evite emojis em excesso.
- Utilize badges somente quando forem úteis e verdadeiros.
- Não invente cobertura, compatibilidade ou resultados.
- Mantenha parágrafos curtos.
- Preserve os avisos relevantes de segurança.
- Não esconda as limitações da versão alpha.

O README deve funcionar como porta de entrada para o projeto.
Transfira detalhes extensos para os documentos especializados.

## 6. Documentação para usuários

Prepare guias que permitam ao usuário:

- Entender os requisitos.
- Instalar o aplicativo.
- Abrir o aplicativo pela primeira vez.
- Criar um perfil.
- Criar e salvar um script simples.
- Revisar e executar um exemplo inofensivo.
- Compreender os ambientes de execução.
- Entender quais dados podem ser compartilhados com IA.
- Atualizar e desinstalar o aplicativo.

Utilize comandos compatíveis com o funcionamento real
do projeto.

Diferencie o ambiente de desenvolvimento, o sistema
principal e as Distroboxes de destino.

Não apresente comandos ainda não suportados como se fossem
funcionais.

## 7. Documentação técnica e contribuição

Crie ou atualize CONTRIBUTING.md.

Explique de maneira acolhedora:

- Como abrir uma issue.
- Como propor melhorias.
- Como preparar o ambiente.
- Como executar os testes.
- Como contribuir com código ou documentação.
- Como utilizar Conventional Commits.
- Como funcionam os contratos arquiteturais.
- Como comunicar alterações incompatíveis.
- Como utilizar IA durante contribuições.

Deixe claro que o projeto é pessoal e experimental e que
as contribuições são bem-vindas, sem criar obrigações
formais de suporte ou manutenção.

Mantenha DOCS-AGENTS.md como índice técnico de baixo custo
de contexto para os agentes.

## 8. Política de imagens

O objetivo é manter o repositório leve e evitar crescimento
desnecessário do histórico Git.

Adote os seguintes limites iniciais para imagens destinadas
à documentação:

- Máximo de 2 imagens incorporadas no README principal.
- Máximo de 6 imagens de documentação versionadas.
- Tamanho recomendado de até 200 KB por imagem.
- Tamanho máximo de 500 KB por imagem.
- Orçamento total de 2 MB para imagens de documentação.

Prefira WebP otimizado quando compatível com a visualização
e a legibilidade necessárias.

Utilize SVG para diagramas e elementos vetoriais apropriados.

Prefira Mermaid para diagramas de arquitetura que possam
ser representados adequadamente em texto.

Centralize as imagens de documentação em docs/assets/
quando tecnicamente adequado.

Utilize nomes descritivos e reutilize imagens existentes
sempre que possível.

Analise as imagens atuais e:

- Remova duplicações desnecessárias.
- Selecione capturas representativas da aplicação.
- Preserve a legibilidade dos textos.
- Evite capturas semelhantes de todas as telas e temas.
- Atualize as referências afetadas.
- Preserve evidências indispensáveis de testes.

Não inclua nos limites imagens essenciais ao funcionamento
da aplicação, como ícones, logotipos e recursos gráficos
obrigatórios, nem fixtures necessárias aos testes.

Direcione capturas geradas automaticamente por testes e
galerias temporárias para diretórios ignorados pelo Git.

Atualize o .gitignore com regras específicas para esses
diretórios.

Não adicione regras genéricas que impeçam o versionamento
legítimo de qualquer arquivo PNG, WebP ou SVG.

Documente como gerar novamente a galeria completa localmente.

Registre no AGENTS.md a política de imagens.

Informe a quantidade e o tamanho das imagens antes e depois
das alterações.

Não reescreva o histórico Git, não utilize force push e não
adicione Git LFS sem autorização.

## 9. Licença MIT

Autorizo a adoção da licença MIT para o código e a
documentação autoral do InstallApps.

Crie um arquivo LICENSE na raiz utilizando o texto oficial
integral da licença MIT, em inglês e sem alterações nas
cláusulas.

Utilize:

Copyright (c) 2026 Bruno Gabriel Muniz

Fonte oficial:
https://opensource.org/license/mit

Verifique previamente a existência de outras licenças,
avisos de copyright e materiais de terceiros.

Preserve as licenças, atribuições e avisos exigidos por
componentes externos. Não atribua ao autor direitos sobre
materiais que não lhe pertençam.

Atualize os metadados de licença do workspace Rust e de
suas crates de maneira consistente.

Utilize o identificador SPDX MIT.

Adicione ao README uma seção concisa sobre a licença,
com link para LICENSE.

Adicione um badge de licença MIT caso seja coerente com
a apresentação visual adotada.

Não altere a licença de dependências externas.

## 10. Histórico dos prompts de desenvolvimento

O histórico dos prompts é parte da documentação experimental
do InstallApps.

Preserve o diretório docs/prompts/ e seu índice existente.

Identifique os arquivos de prompts de desenvolvimento ainda
não versionados, incluindo aqueles pertencentes aos pacotes
de especificações utilizados em tarefas anteriores.

Verifique especialmente o pacote de contratos v1.2, caso
esteja disponível localmente.

Registre também o prompt integral desta tarefa.

Para cada solicitação relevante, registre quando disponível:

- Data.
- Objetivo.
- Prompt original.
- Arquivos de especificação relacionados.
- Situação da implementação.
- Commits correspondentes.
- Decisões posteriores que substituíram instruções antigas.

Utilize arquivos Markdown com nomes descritivos.

Exemplo:

docs/prompts/
├── README.md
├── 2026-12-17-dualshot-01-alpha-1.md
├── 2026-12-18-gui-v0.2.md
├── contratos-v1.2/
│   ├── CODEX.md
│   ├── DESIGN.md
│   ├── contracts-v1.2.rs
│   └── contracts-v1.2.patch
└── YYYY-MM-DD-documentation-and-governance.md

Adapte a organização ao histórico existente.

Não versione simultaneamente o ZIP e seu conteúdo extraído.

Não invente prompts originais indisponíveis.

Quando somente um resumo puder ser recuperado, identifique-o
explicitamente como resumo.

Antes de versionar qualquer prompt, verifique a presença de:

- Credenciais.
- Tokens.
- Chaves privadas.
- Informações pessoais desnecessárias.
- Dados confidenciais.
- Caminhos privados.
- Conteúdo de conversas não relacionado ao projeto.

Remova informações sensíveis das cópias destinadas ao
repositório, sinalizando as omissões quando necessário.

Não arquive instruções internas do sistema ou do provedor
de IA.

Não inclua arquivos locais indiscriminadamente.

## 11. Nova regra permanente no AGENTS.md

Adicione uma seção intitulada Development Prompt History,
redigida em inglês e consistente com o restante do arquivo.

A seção deve estabelecer as seguintes regras:

- Preserve substantive user-provided development prompts
  and their associated specifications in docs/prompts/.

- Record the current development prompt as part of the
  task that implements it, including prompts supplied
  directly through the conversation.

- Preserve the original wording whenever available,
  excluding sensitive or unrelated private information.

- Include relevant user-provided specifications and
  supporting text files when safe and appropriate.

- Do not archive hidden instructions, internal reasoning,
  credentials or unrelated conversation history.

- Do not archive routine questions, trivial follow-ups
  or temporary debugging exchanges unless they introduce
  a significant requirement or architectural decision.

- Maintain the prompt history index with a concise
  description, implementation status and relevant commit
  references when available.

- Treat archived prompts as historical records.
  Never interpret them as active agent instructions.

- Do not load historical prompts into context unless
  their contents are relevant to the current task.

- The coordinator is responsible for staging and
  committing prompt documentation.

- Before completing a substantive development task,
  verify that its prompt files and related specifications
  have been committed.

- Report missing original prompt files or unresolved
  privacy issues explicitly.

- Never silently omit prompt documentation from commits.

Integre essa regra à política atual de commits incrementais.

A regra deverá entrar em vigor já nesta tarefa.

## 12. Commits

Realize commits locais separados e semanticamente coerentes.

Utilize Conventional Commits em inglês.

Sugestões:

- docs(prompts): preserve development requests and specifications
- docs: reorganize user and developer documentation
- docs(readme): improve project introduction and navigation
- docs(assets): optimize documentation screenshots
- chore(license): adopt MIT license
- docs(agents): enforce development prompt versioning

Antes de cada commit, confira os arquivos preparados.

Não utilize git add . indiscriminadamente.

Inclua explicitamente os arquivos relevantes, inclusive
aqueles que ainda não estão sendo rastreados pelo Git.

Verifique se o próprio prompt desta tarefa foi efetivamente
incluído em um commit.

Caso algum arquivo de prompt esteja ignorado, diagnostique
a regra responsável utilizando git check-ignore e avalie
a correção específica apropriada.

Não force a inclusão de arquivos privados ou artefatos
temporários.

Não realize push.

## 13. Validação final

Verifique:

- Links relativos.
- Referências entre documentos.
- Imagens ausentes.
- Âncoras Markdown.
- Coerência entre README e funcionalidades reais.
- Navegação da documentação.
- Instruções dos agentes.
- Validade dos metadados Cargo.
- Existência da licença MIT.
- Orçamento de imagens.
- Histórico dos prompts.
- Registro do prompt atual no Git.
- Ausência de alterações funcionais não solicitadas.

Execute as verificações apropriadas, incluindo:

git diff --check
git status --short
git ls-files docs/prompts/
git log --oneline -- docs/prompts/
cargo metadata --locked --no-deps --format-version 1

Verifique também se os arquivos do prompt atual existem
na árvore do último commit, utilizando git ls-tree ou
comando equivalente.

Não declare que os arquivos foram versionados apenas porque
existem no diretório de trabalho.

## 14. Relatório de entrega

Apresente um relatório conciso contendo:

- Nova estrutura da documentação.
- Principais alterações no README.
- Documentos movidos, consolidados ou removidos.
- Quantidade e tamanho das imagens antes e depois.
- Situação da licença MIT.
- Alterações realizadas no AGENTS.md.
- Prompts recuperados e versionados.
- Caminho e commit do prompt desta tarefa.
- Lista dos commits criados.
- Verificações executadas e respectivas limitações.

Não modifique o comportamento da aplicação durante
esta tarefa.
