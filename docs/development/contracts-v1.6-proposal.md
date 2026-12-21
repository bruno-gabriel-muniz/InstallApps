# Proposta v1.6 · Atualização do próprio InstallApps

Decisão independente do ciclo de vida da biblioteca. A v1.4 e a manutenção
manual continuam vigentes. A discussão de manutenção antes registrada na
proposta v1.5 continua aqui, com o fluxo externo atual como ponto de partida.
[Roteiro](contracts-roadmap.md)

## Problema, cenário e limite atual

Uma pessoa com AppImage instalado pelo InstallApps quer migrar para a próxima
versão estável sem baixar arquivos à mão ou trocar de formato. Em **Preferências
→ Sobre e atualizações**, ela deve poder conferir a candidata e reiniciar com
a atualização aplicada. Hoje já há um caminho manual, mas ele exige obter
os arquivos, preparar um chaveiro confiável, rever o manifesto, fechar a GUI
e aplicar o pacote por fora.

| Infraestrutura existente | Limite relevante |
| --- | --- |
| Pacote nativo e AppImage experimental | O nativo usa bibliotecas do sistema. O AppImage também tem dependências do host. A embalagem assinável atual contempla x86_64. |
| Workflow de distribuição e manifesto `release.json` | Produzem candidatos, somas e manifesto com versão, commit, repositório e artefatos por formato. Publicar e assinar exige ação do mantenedor. |
| `update-release.py` | Verifica assinatura destacada com GPGV antes de ler os bytes do manifesto. Seleciona incremento, formato e artefato e revalida antes de aplicar. A aprovação manual vinculada a manifesto, versão instalada e formato não tem semântica de token descartável. |
| Instalador e verificação | Usam prefixo, trava do instalador, bloqueio da sessão, cópia privada, checksum, verificação do executável e do lançador e recuperação da cópia anterior. Interrupções abruptas pedem diagnóstico. |
| Identificação da compilação | O build embute versão, commit ou identificação equivalente de fonte, condição da árvore, alvo e formato. A verificação de runtime e a tela Sobre ajudam a distinguir builds de mesma versão. A versão isolada não identifica a instalação. |

[Distribuição Linux](distribution.md) · [Manutenção manual](../user/update.md) · [Build](../../desktop/build.rs) · [Verificador de release](../../scripts/update-release.py) · [Instalador](../../scripts/install.sh) · [Workflow](../../.github/workflows/distribution.yml)

As sete portas e o `Runner` da biblioteca trabalham com perfil, revisão
e execução de scripts. A atualização pertence à instalação da aplicação,
precisa sobreviver ao encerramento da GUI e tem uma política própria de publicação.

## Comportamento, alternativas e recomendação

1. **Buscar atualização** consulta a origem oficial do canal estável por ação
   explícita. A aplicação verifica política da origem, manifesto, versão superior,
   arquitetura, formato e compatibilidade. Mostra instalada, candidata e resumo,
   ou explica que está em dia, que a instalação não é gerenciada ou que faltam
   metadados autenticados ou condições locais.
2. **Atualizar e reiniciar** aprova a troca exata apresentada. A aplicação sinaliza
   edições pendentes e impede a transição enquanto houver operações em curso.
   Prepara o pacote com opção de cancelar. Depois que a sessão fecha normalmente,
   um processo independente aplica, verifica e relança a instalação exata.
   Na volta, mostra o resultado ou o caminho de recuperação.

O fluxo manual pode continuar como única opção e é suficiente para releases
locais e instalações desconhecidas. Usar o Runner acoplaria manutenção à
biblioteca e ao processo que precisa sair, além de carregar uma autorização
de outro domínio. Recomenda-se um componente de manutenção da aplicação,
com operações tipadas de consulta, preparação e retomada. Reaproveite a
verificação autenticada e a transação do instalador por um auxiliar local
confiável do build instalado. A infraestrutura escolhe a forma mínima de
empacotá-lo nos dois formatos e verifica sua disponibilidade. A GUI jamais
baixa um auxiliar executável avulso como pré-requisito. Não exija uma oitava
porta da fachada de biblioteca.

Preserve formato, prefixo e escopo gerenciados. Aplique sem elevação, quando
o usuário tem autoridade sobre a instalação. Instalações controladas por outra
ferramenta, prefixos protegidos, AppImages executados de um caminho avulso,
instalações antigas sem identidade gerenciada ou ambientes que não provam
compatibilidade recebem orientação para usar seu canal de origem. Sem
troca automática de formato, instalação com privilégio, pré-release ou
downgrade neste fluxo. Builds com mesma versão e bytes diferentes são
identificáveis para suporte, sem atualização automática de mesma versão.

```mermaid
flowchart TD
    Search["Buscar atualização"] --> Review["Verificar manifesto, instalação e compatibilidade"]
    Review -->|Elegível| Approve["Atualizar e reiniciar"]
    Review -->|Sem candidata válida| Explain["Mostrar situação e orientação"]
    Approve --> Prepare["Preparar pacote e revalidar consentimento"]
    Prepare -->|Cancelamento ou mudança| Stop["Descartar preparação e manter sessão"]
    Prepare -->|Pronto| Close["Fechar sessão normalmente"]
    Close --> Apply["Auxiliar obtém trava, revalida e aplica"]
    Apply -->|Verificado| Restart["Reiniciar a instalação verificada"]
    Apply -->|Falha| Recover["Verificar estado e recuperar versão anterior"]
    Restart --> Resume["Exibir resultado persistido"]
    Recover --> Resume
```

## Anexo técnico · Diff conceitual e camadas

Contrato candidato entre Desktop e serviço de manutenção, independente da
fachada de biblioteca. O valor de aprovação tem um identificador opaco e
digest vinculados à proposta exibida. IDs e digest são gerados pelo serviço,
que mantém os dados completos de instalação e artefato. O exemplo descreve
os estados relevantes da fronteira de consumo.

```diff
+struct UpdateOffer {
+    approval_id: String,
+    digest: String,
+    installed_build: String,
+    candidate_version: String,
+    format: DistributionFormat,
+    summary: String,
+}
+enum DistributionFormat { Native, AppImage }
+enum UpdateCheck { Current, Available(UpdateOffer), Unavailable(String) }
+struct UpdateApproval { id: String, digest: String }
+struct PreparedUpdate { id: String }
+enum MaintenanceReport { Prepared, Applying, Installed, Restored, Failed }
+trait Maintenance {
+    fn check(&self, cancel: &AtomicBool) -> Result<UpdateCheck>;
+    fn prepare(&self, approval: UpdateApproval,
+               cancel: &AtomicBool) -> Result<PreparedUpdate>;
+    fn apply_after_exit(&self, update: PreparedUpdate) -> Result<()>;
+    fn last_result(&self) -> Result<Option<MaintenanceReport>>;
+}
```

`Result` e `AtomicBool` usam convenções do projeto. Indisponibilidade
prevista vira `Unavailable`. Falha de rede, verificação ou leitura informa
erro e não produz oferta. Cancelamento impede publicação e não é tratado
como “em dia”. `apply_after_exit` é a entrada do auxiliar. A execução só
prossegue com autorização preparada e sessão efetivamente encerrada. O
identificador só localiza a transação privada; a autorização está no registro
consumido sob trava. O relatório permite retomar a apresentação após uma queda.

- **Core da biblioteca.** Preservar tipos de script, perfil e Runner.
  Coordenar o fechamento por meio da indicação existente de operações
  ativas no Desktop e da trava de sessão da instalação. Uma execução
  destacada que não puder ser confirmada como encerrada impede a troca.
- **Infra.** Centralizar verificação do canal e artefato, compatibilidade,
  trava, staging, transação e recuperação no serviço e no auxiliar externo.
  Usar o instalador empacotado e identificado, sem depender de diretório de
  desenvolvimento ou caminhos de entrada fornecidos pela release.
- **Desktop.** Exibir as duas ações e seu estado acessível, conservar edições
  até o fechamento normal, descartar respostas de consultas antigas,
  impedir outra operação enquanto faz a transição e mostrar o resultado
  após reiniciar. Nenhuma interpretação de assinatura ou acesso direto ao
  estado de manutenção pelo GTK.

## Anexo técnico · Primeira chave, integridade e recuperação

**Primeira chave confiável.** O mantenedor entrega a chave pública dedicada
numa primeira instalação obtida por canal já confiável, por exemplo um pacote
autenticado por esse canal ou uma compilação a partir de código conferido
cuja impressão digital foi corroborada por Bruno em canal independente.
A release candidata jamais instala sua própria âncora. Na ausência dessa
distribuição inicial ou de release assinada, a consulta informa
indisponibilidade. Para instalações antigas, faça uma atualização manual
usando o procedimento de verificação independente já documentado, ou
reinstale o pacote autenticado que incorpora a âncora, conservando o
diretório de dados. Nada de confiar automaticamente no primeiro download.

Aprovar também o procedimento operacional de rotação e revogação. Uma troca
planejada pode ser distribuída por publicação autenticada pela âncora
vigente, após conferência independente do mantenedor. Suspeita de perda
ou comprometimento exige novo bootstrap por canal independente. Um
cliente sem política válida ou com âncora revogada fica indisponível.
Aprovar prazo ou geração de validade da política de release e manter
monotonicidade no canal, para evitar replay de ofertas, incluindo após
uma recuperação. Os campos atuais do manifesto identificam e autenticam os
bytes, mas não expressam validade, compatibilidade do host ou esquema de
dados. Propor extensão versionada e assinada só para o necessário, com
leitura estrita e rejeição de versões desconhecidas. Vincule arquitetura,
formato, requisitos de runtime e intervalo de esquema suportado ao
artefato. Trate notas sem vínculo no manifesto como texto informativo,
sem autoridade sobre o download ou a ação. Dados remotos nunca são
interpretados como comandos.

A aprovação vincula origem, canal, âncora, manifesto, artefato e hash,
versão e identificação do build instalado, prefixo, formato, arquitetura,
compatibilidade e sessão conferida. Consuma na preparação mesmo se falhar.
A transação preparada é registrada em área privada da instalação fora de
perfis, e reclamada uma vez sob trava pelo auxiliar. Reconfira os bytes
privados, o estado instalado e o esquema a frio. Se mudarem, interrompa sem
substituir e peça nova busca. Adote trava compartilhada pelas sessões e
exclusiva para troca e recuperação. Impeça que outra sessão, instalador
compatível ou auxiliar escreva durante a troca. Confiabilidade contra
modificações por ferramentas externas exige revalidação antes e depois
da publicação. Preserve o estado mesmo se a GUI sair ou a máquina reiniciar.

Mantenha um registro transacional privado com estado anterior e candidato
esperados, fase e resultado. Antes da troca, cancelar descarta o staging.
Depois que a troca começa, o auxiliar conclui a verificação ou recupera a
instalação anterior. Após queda, use registro e travas para inspecionar os
arquivos e concluir ou restaurar uma troca já iniciada. Uma preparação
sem troca iniciada perde a autorização quando o fechamento esperado não
se completa ou o prazo expira. Reexecute
a verificação de instalação e reinicie apenas o binário e o lançador
identificados. Se a recuperação automática falhar, preserve as cópias e
oriente a manutenção manual.

A primeira entrega deve limitar o fluxo de duas ações a releases
compatíveis com o esquema local e com a reversão prevista. Troca de arquivos
preserva dados pessoais, SQLite e Git. Se a nova versão exigir migração que
impeça voltar, o fluxo manual oferece cópia consistente do conjunto SQLite,
auxiliares e Git com a sessão fechada e autorização específica antes da
primeira abertura. O rollback do binário sozinho não reverte esquema.
O estado de manutenção tem versão própria e pode nascer vazio em instalações
gerenciadas existentes. Nenhum dado de manutenção entra no backup de perfil.

## Anexo técnico · Testes e decisões

Use origem simulada, chaves exclusivas de teste e prefixos privados para
exercitar instalação nativa e AppImage. Teste ausência de assinatura ou
âncora, rotação, revogação, manifesto adulterado, arquivo trocado após
revisão, replay, arquitetura e formato incompatíveis, mesmo número com
build distinto e esquema sem reversão. Cubra consentimento repetido ou
expirado, sessão e instalador concorrentes, cancelamento antes da troca,
queda em cada fase, falha de verificação e reinício da versão correta.
Compare banco e histórico Git antes e depois de troca e restauração.
No GTK, cubra foco, edição pendente, bloqueio por execução e resultado após
reinício.

Para aprovação **D**, escolher integração externa reutilizando instalador
e verificador, escopo inicial de formatos gerenciados, política de
bootstrap e revisão de âncoras, extensão autenticada de compatibilidade,
estados de recuperação e restrição inicial de esquema. O empacotamento
do auxiliar e a capacidade de comprovar compatibilidade dos dois formatos
precisam de demonstração antes de fechar o contrato de implementação.
