# InstallApps — Retomada, correção do catálogo e usabilidade

A tarefa anterior foi interrompida voluntariamente para
realizar diagnósticos no ambiente real do usuário.

Existirá a tarefa de autmentar a cobertura dos testes,
essa elevação da cobertura deve acompanhar a implementação
das correções e funcionalidades.

Evite concentrar toda a criação de testes no final da
tarefa.

Após concluir as alterações funcionais, realize uma etapa
específica para eliminar as lacunas restantes e consolidar
os novos critérios mínimos de cobertura.

Caso a tarefa ultrapasse a franquia disponível, preserve
o progresso por meio dos checkpoints definidos no AGENTS.md.

Retome a implementação anterior preservando o trabalho
existente e incorporando as descobertas abaixo.

## 1. Recuperação

Consulte:

- AGENTS.md e instruções aplicáveis.
- .codex/checkpoint.md, caso exista.
- Histórico do prompt anterior sobre distribuição,
  instalação, atualização e documentação.
- git status.
- git diff.
- git diff --cached.
- Commits recentes.

O último commit publicado utilizado no diagnóstico
foi 5318ac7.

Existem alterações locais posteriores iniciadas pela
sessão interrompida.

Foi observada uma modificação em Cargo.lock e a presença
de desktop/src/build_info.rs durante a compilação.

Não presuma que essas sejam as únicas alterações.

Determine o estado real do workspace e preserve trabalhos
preexistentes.

Não reinicie tarefas concluídas.

## 2. Prioridade máxima — Defeito no catálogo Flatpak

O diagnóstico real no Bazzite confirmou:

- Flatpak 1.18.6 instalado.
- libflatpak.so.0 disponível no host.
- Flathub configurado no usuário e no sistema.
- Verificação GPG habilitada.
- Chaveiro GPG disponível.
- 3597 aplicativos retornados no escopo de usuário.
- 3574 aplicativos retornados no escopo do sistema.
- com.visualstudio.code disponível no usuário.
- com.visualstudio.code-oss disponível no usuário.
- appstream.xml com aproximadamente 52 MiB.
- appstream.xml.gz com aproximadamente 12 MiB.
- Cache privado do InstallApps contendo somente
  flatpak.lock vazio.

A interface informa ausência de metadados locais,
inclusive após tentativa de atualização.

A pesquisa pelo terminal funciona.

### Defeito identificado durante revisão arquitetural

Na implementação publicada em 5318ac7:

infra/src/flatpak/mod.rs define:

const LIMIT: usize = 32 * 1024 * 1024;

infra/src/flatpak/catalog.rs procura primeiro
appstream.xml e depois appstream.xml.gz.

A função active rejeita arquivos cujo tamanho ultrapassa
LIMIT.

A função metadata também aplica LIMIT ao conteúdo
descompactado.

Como resultado, um catálogo válido de 52 MiB pode ser
rejeitado antes da indexação.

O fallback de cache também pode transformar falhas de
leitura em uma indicação genérica de ausência de metadados.

Confirme o comportamento na árvore de trabalho atual.

## 3. Testes de regressão antes da correção

Reproduza o defeito com fixtures sintéticas geradas
durante os testes.

Não versione arquivos XML grandes.

Teste pelo menos:

- AppStream válido menor que 32 MiB.
- AppStream válido de aproximadamente 52 MiB.
- AppStream válido de aproximadamente 64 MiB.
- AppStream compactado que se expanda para 52 MiB.
- Presença simultânea de XML e XML.GZ.
- Índice sem cache anterior.
- Cache anterior válido.
- XML malformado.
- Arquivo compactado corrompido.
- Documento acima dos limites permitidos.
- Cancelamento durante a leitura.

Demonstre a falha antes de implementar a correção.

## 4. Separação dos limites de recursos

Separe os limites destinados ao armazenamento privado
dos limites utilizados para processar metadados externos.

Utilize como referência inicial:

- CACHE_LIMIT: 32 MiB.
- COMPRESSED_METADATA_LIMIT: 64 MiB.
- DECOMPRESSED_METADATA_LIMIT: 128 MiB.
- MAX_ENTRIES: 20.000.
- Profundidade XML máxima: 32.

Ajuste os valores somente mediante justificativa técnica.

Preserve limites finitos de segurança.

Não aumente indiscriminadamente a constante compartilhada.

Não permita consumo ilimitado de memória, CPU ou disco.

## 5. Leitura incremental dos metadados

Avalie e implemente leitura incremental do XML utilizando
os mecanismos disponíveis no quick-xml e leitores
bufferizados.

Evite manter simultaneamente:

- Arquivo compactado completo.
- Documento descompactado completo.
- Representação integral do XML.
- Todas as entradas temporárias.

Limite a quantidade total de bytes processados mesmo
durante descompressão incremental.

Preserve:

- Cancelamento.
- Prazos.
- Validação das entradas.
- Limites de profundidade.
- Validação das referências Flatpak.
- Proteções contra arquivos especiais e links indevidos.
- Identidade do remoto.
- Persistência atômica do cache.

Avalie o comportamento dos limites de tempo em catálogos
reais e de grande dimensão.

Não rejeite um catálogo inteiro por uma entrada individual
incompatível quando for possível descartá-la com segurança
e registrar o motivo.

Preserve a rejeição de corrupção estrutural e de metadados
que comprometam a confiabilidade da fonte.

## 6. Diagnóstico e mensagens de erro

Investigue os pontos em que erros de leitura são
absorvidos pelo fallback do catálogo.

Diferencie internamente:

- Ausência real de metadados.
- Documento acima do limite.
- Erro de leitura.
- Falha de descompressão.
- XML inválido.
- Remoto inelegível.
- Cache inválido.
- Falha de atualização.
- Timeout.
- Biblioteca Flatpak indisponível.

Utilize tracing para registrar informações diagnósticas
sanitizadas e úteis.

Considere registrar:

- Fonte consultada.
- Quantidade de bytes processados.
- Quantidade de entradas válidas.
- Quantidade de entradas descartadas.
- Tempo de processamento.
- Motivo da rejeição.
- Estado de utilização do cache.

Não registre informações pessoais ou credenciais.

Quando uma fonte falhar e outra continuar disponível,
preserve os resultados utilizáveis.

Se todos os metadados existentes forem rejeitados,
apresente uma mensagem compatível com a falha real.

Não informe ausência de metadados quando o documento
existe e foi rejeitado pelo aplicativo.

Preserve os contratos públicos v1.4.

Caso a distinção completa dos estados exija alteração
contratual, registre a necessidade na proposta v1.5.

## 7. Critérios de aceite do catálogo

A correção deve permitir:

- Carregar um catálogo válido superior a 32 MiB.
- Encontrar Visual Studio Code pelo nome.
- Encontrar com.visualstudio.code pelo identificador.
- Diferenciar o pacote Code OSS.
- Pesquisar sem rede após a indexação.
- Atualizar o catálogo explicitamente.
- Persistir o índice privado quando aplicável.
- Reabrir o aplicativo recuperando o cache.
- Continuar utilizando a biblioteca quando o catálogo
  externo estiver indisponível.

Não utilize dados fictícios em produção.

Não crie remotos automaticamente.

Não altere os remotos pessoais do usuário.

## 8. Simplificação da interface Explorar

O usuário observou que a terceira coluna apresenta
informações técnicas antes das ações principais.

Priorize:

- Nome do aplicativo.
- Descrição.
- Destino.
- Métodos disponíveis.
- Ações principais.

Mova para uma seção recolhível de informações técnicas:

- ID do script.
- Identificadores internos.
- Hash Git.
- Informações detalhadas de autoria.
- Outros metadados de baixa frequência de utilização.

Não remova o acesso a essas informações.

Quando um resultado pertencer à biblioteca local,
ofereça uma ação "Gerenciar script".

Essa ação deve abrir diretamente os detalhes e as
operações individuais da revisão correspondente.

Preserve a consulta, os filtros e a posição de rolagem
ao retornar para Explorar.

Mantenha a ação principal permanentemente visível.

Corrija mensagens contraditórias entre catálogo
indisponível e ausência de resultados.

Não atribua a ausência de resultados aos filtros se
a fonte de dados estiver indisponível.

## 9. Simplificação do editor

Reorganize S03 utilizando divulgação progressiva.

Mantenha visíveis:

- Nome.
- Descrição.
- Destino.
- Editor Bash.
- Validação.
- Ações principais.

Organize configurações secundárias em seções recolhíveis:

- Operações disponíveis.
- Compatibilidade e requisitos.
- Configurações de IA.
- Informações técnicas, quando aplicável.

Abra automaticamente uma seção quando ela contiver
um erro que exija intervenção do usuário.

Preserve os dados dos campos ao recolher e expandir.

Mantenha a ação "Pedir à IA" acessível diretamente.

Evite duplicação de botões e textos explicativos.

Preserve os temas Grafite, Papel e Oceano, a estrutura
de três colunas e as barras de ações persistentes.

## 10. Descoberta das operações

Na biblioteca, mantenha facilmente identificáveis:

- Instalar.
- Verificar instalação.
- Desinstalar.

Quando uma operação estiver indisponível, explique
o motivo e ofereça uma ação correspondente, quando
houver possibilidade de habilitá-la.

Diferencie:

- Script tradicional sem suporte declarado.
- Capacidade não declarada.
- Capacidade aguardando confirmação.
- Ambiente indisponível.
- Requisito incompatível.

Simplifique a declaração e confirmação em uma jornada
visual contínua, preservando as operações independentes
da fachada.

Não confirme capacidades automaticamente.

Não altere os mecanismos de consentimento.

Não deduza suporte a flags pelo texto do Bash.

O usuário deve conseguir compreender como habilitar
operações adicionais sem consultar documentação externa.

## 11. Instalação e atualização

A instalação manual foi testada com sucesso após:

1. Executar scripts/build-release.sh na dev-box.
2. Extrair o pacote no Bazzite.
3. Executar scripts/install.sh update.
4. Executar scripts/install.sh verify.
5. Comparar os executáveis com cmp.

O executável instalado correspondeu integralmente
ao compilado.

O procedimento atual funciona, mas é excessivamente
trabalhoso para atualizações frequentes.

Preserve os aprimoramentos já realizados e prossiga
com a simplificação prevista no prompt anterior.

Corrija o warning observado em desktop/src/build_info.rs
relacionado à constante REPOSITORY não utilizada.

Utilize a constante quando fizer sentido ou remova-a
se for realmente desnecessária.

Não suprima warnings indiscriminadamente.

## 12. Continuidade das tarefas anteriores

Após concluir e verificar as correções prioritárias,
prossiga com as tarefas restantes do pedido original:

- Identificação da compilação.
- Instalador simplificado.
- Distribuição AppImage.
- Integração com o KDE.
- Diagnóstico de instalações.
- Planejamento de autoatualização.
- Proposta de contratos v1.5, quando necessária.
- Diagramas Mermaid no README.
- Documentação de arquitetura.
- Documentação do banco de dados.
- Documentação da organização dos agentes.

Não repita tarefas que já estejam concluídas.

Não publique releases.

Não altere contratos públicos sem aprovação explícita.

## 13. Eficiência e checkpoints

Priorize a seguinte ordem:

Etapa 1 — Correção do catálogo Flatpak.
Etapa 2 — Testes e diagnóstico do catálogo.
Etapa 3 — Simplificação da interface.
Etapa 4 — Distribuição e instalação.
Etapa 5 — Documentação e diagramas.
Etapa 6 — Validação final.

Realize commits incrementais por etapa concluída.

Atualize .codex/checkpoint.md ao concluir etapas
significativas enquanto houver trabalho pendente.

Priorize o agente Backend nas etapas 1 e 2.

Utilize o agente GUI na etapa 3.

Evite manter especialistas ativos sem necessidade.

Preserve as regras vigentes de economia de contexto.

## 14. Elevação dos critérios de cobertura e qualidade

O projeto atingiu um estágio de maturidade que justifica
o aumento dos requisitos mínimos de cobertura de testes.

Estabeleça os seguintes critérios de cobertura de linhas:

| Camada    | Mínimo | Objetivo |
|-----------|--------|----------|
| Core      | 97%    | 99%      |
| Infra     | 95%    | 97%      |
| Desktop   | 95%    | 97%      |
| Workspace | 95%    | 97%      |

Os objetivos representam metas desejáveis.
Os mínimos representam os novos critérios de aprovação.

### 14.1. Diagnóstico

Antes de implementar novos testes:

- Obtenha a cobertura atual.
- Identifique arquivos e funções com maior quantidade
  absoluta de linhas não cobertas.
- Classifique as lacunas conforme criticidade funcional.
- Identifique comportamentos importantes ainda não testados.
- Priorize caminhos de erro, condições de fronteira,
  recuperação de falhas e integração entre componentes.

Utilize relatórios direcionados para evitar carregar
desnecessariamente arquivos extensos no contexto.

### 14.2. Estratégia de testes

Priorize testes de comportamento observável, seguindo
as convenções arquiteturais existentes.

Utilize, quando apropriado:

- Testes unitários.
- Testes de integração.
- Testes orientados a comportamento.
- Testes de propriedades.
- Testes de regressão.
- Testes de persistência e migração.
- Testes de interface gráfica.
- Testes de jornadas completas.
- Testes de condições de fronteira.
- Testes de recuperação de falhas.

Evite acoplamento excessivo dos testes aos detalhes
internos da implementação.

### 14.3. Core

Preserve a cobertura mínima de 97%.

Priorize:

- Validações do domínio.
- Integridade dos contratos.
- Invariantes.
- Consentimento de uso único.
- Concorrência e conflitos de geração.
- Alterações de revisão.
- Operações incompatíveis.
- Cancelamento.
- Rollback.
- Importação de dados inválidos.
- Compatibilidade com versões anteriores.
- Capacidades e operações dos scripts.

### 14.4. Infra

Eleve a cobertura mínima para 95%.

Priorize:

- Metadados AppStream em volumes representativos.
- Arquivos XML compactados e descompactados.
- Limites de processamento.
- Corrupção e recuperação de cache.
- Indisponibilidade de bibliotecas.
- Remotos Flatpak incompatíveis.
- Falhas de rede.
- Respostas OCI inválidas.
- Processos interrompidos.
- Permissões insuficientes.
- Falhas de persistência.
- Migrações SQLite.
- Falhas nos adaptadores Git.
- Distroboxes indisponíveis.
- Instalação, atualização e remoção.
- Preservação dos dados pessoais.

Utilize fixtures sintéticas representativas das condições
observadas no ambiente real.

Não versione fixtures desnecessariamente grandes.

### 14.5. Desktop

Eleve a cobertura mínima para 95%.

Priorize comportamentos visíveis ao usuário:

- Navegação entre telas.
- Estados vazios.
- Estados de carregamento.
- Mensagens de erro.
- Recuperação após falhas.
- Pesquisa e filtros.
- Seleção de aplicativos.
- Operações indisponíveis.
- Declaração e confirmação de capacidades.
- Alterações não salvas.
- Cancelamento de diálogos.
- Retorno de foco.
- Navegação por teclado.
- Janelas compactas.
- Troca de temas.
- Respostas assíncronas atrasadas.
- Atualização da interface após alterações.
- Fluxos de instalação e desinstalação.
- Prevenção de ações duplicadas.

Quando apropriado, extraia lógica de apresentação
para funções ou componentes testáveis independentemente
da inicialização completa do GTK.

Faça essas extrações somente quando melhorarem a
manutenibilidade da arquitetura.

Preserve testes reais de integração GTK e jornadas AT-SPI.

### 14.6. Fidelidade da cobertura

É expressamente proibido:

- Remover testes válidos para facilitar a aprovação.
- Enfraquecer asserções.
- Excluir código relevante das métricas.
- Alterar denominadores para aumentar artificialmente
  a cobertura.
- Criar testes sem verificações significativas.
- Invocar funções exclusivamente para marcar linhas
  como executadas.
- Modificar comportamento funcional apenas para atingir
  uma porcentagem.
- Substituir integrações reais por mocks que eliminem
  o comportamento que deveria ser verificado.
- Reutilizar perfis LLVM incompatíveis ou pertencentes
  a outros binários.

Preserve a integridade das medições.

Quando encontrar código morto ou inalcançável, investigue
sua finalidade antes de removê-lo.

### 14.7. Automação dos critérios

Atualize os mecanismos existentes de validação:

- scripts/coverage.sh.
- Configuração de CI.
- Workflows do GitHub Actions.
- AGENTS.md.
- Instruções específicas das crates.
- Documentação de testes.

Mantenha uma fonte central dos limites sempre que
tecnicamente viável.

A validação automatizada deve falhar quando qualquer
camada ficar abaixo de seu mínimo obrigatório.

Calcule os limites utilizando os valores reais,
sem arredondamento favorável para aprovação.

Os objetivos superiores não devem bloquear a CI.

Preserve a coleta das jornadas GTK instrumentadas
e a validação dos perfis LLVM necessários.

Ative os novos critérios juntamente com os testes
necessários para satisfazê-los, evitando deixar a
branch principal deliberadamente quebrada.

### 14.8. Eficiência durante o desenvolvimento

Durante a implementação:

- Execute inicialmente os testes relacionados ao
  componente alterado.
- Utilize relatórios parciais para localizar lacunas.
- Evite executar a cobertura integral após cada pequena
  alteração.
- Execute a cobertura completa após consolidar as
  alterações relevantes.
- Utilize checkpoints para registrar progresso e
  lacunas restantes.

Não consuma recursos desproporcionalmente para perseguir
os últimos pontos percentuais acima das metas mínimas.

Caso determinada meta seja tecnicamente inviável sem
prejudicar a arquitetura ou a qualidade dos testes,
documente o impedimento com evidências e apresente
uma proposta para revisão de Bruno.

Não reduza unilateralmente os critérios definidos.

### 14.9. Relatório final de qualidade

Apresente uma tabela com:

- Cobertura anterior.
- Cobertura posterior.
- Variação em pontos percentuais.
- Linhas cobertas.
- Linhas totais.
- Meta mínima.
- Objetivo.
- Situação de cada camada.

Informe também:

- Quantidade de testes adicionados.
- Defeitos encontrados durante a ampliação dos testes.
- Principais regressões agora protegidas.
- Arquivos com maior quantidade de linhas não cobertas.
- Limitações restantes.
- Duração da execução integral dos testes.

Registre os resultados na documentação de desenvolvimento.

Realize commits incrementais conforme Conventional Commits,
separando correções funcionais, refatorações e ampliações
da suíte de testes quando apropriado.

## 15. Entrega

Apresente:

- Confirmação ou refutação da hipótese sobre os 32 MiB.
- Causa efetiva do defeito.
- Testes de regressão.
- Novos limites de processamento.
- Comportamento do cache.
- Alterações na interface.
- Estado do instalador e AppImage.
- Documentação atualizada.
- Testes e cobertura.
- Commits realizados.
- Pendências restantes.

Registre este pedido como complemento do prompt
anterior no histórico de desenvolvimento.

Preserve alterações pessoais preexistentes.

Não realize push.
