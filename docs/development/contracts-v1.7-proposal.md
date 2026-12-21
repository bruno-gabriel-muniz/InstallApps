# Proposta v1.7 · Interação e autenticação

Análise conceitual independente. O [roteiro](contracts-roadmap.md) mantém
a decisão de implementação em aberto.

## Problema, cenário e limite atual

Um configurador precisa ler escolhas em um terminal. Outro programa instala
um componente protegido e precisa de autorização administrativa. O
configurador pode rodar como usuário no destino revisado. A operação
administrativa precisa de política e autorização próprias, mesmo se
não houver terminal.

O `Runner` atual executa revisão e argumentos fechados, entrega saída
limitada e controla prazo e cancelamento. As entradas de processo que o
adaptador usa para transportar dados não oferecem uma sessão interativa
ao usuário. O supervisor de caixa trabalha no destino em execução,
sem iniciar a caixa ou recorrer ao host. Nenhuma declaração v1.4 confere
modo de terminal ou elevação.
[Runner](../../core/src/contracts.rs) · [Processos](../../infra/src/process.rs) · [Supervisor](../../infra/src/supervisor.sh) · [Ambientes](architecture.md#ambientes-e-processos)

## Comportamento, alternativas e recomendação

| Necessidade | Alternativa mínima ou condição para ampliar |
| --- | --- |
| Escolhas interativas em programa conhecido | A GUI explica a limitação e aponta o procedimento oficial para execução manual no destino escolhido. Nessa opção, o InstallApps não abre sessão nem registra sucesso da operação externa. |
| Terminal externo controlado pelo aplicativo | Considerar após um caso recorrente. Exigir ação explícita, revisão própria e terminal amarrado a destino, programa e argumentos aprovados. O serviço deve comprovar posse da sessão, término, resultado e cancelamento. Um atalho que apenas lança o emulador torna essas garantias insuficientes. |
| Terminal incorporado | Adiar. PTY, sinais, escape sequences, transferência de arquivos, foco, acessibilidade e redimensionamento ampliam o trabalho. Um emulador não oferece fronteira de segurança e pode fazer prompts enganosos parecerem parte da interface confiável. |
| Operação administrativa específica | Usar ferramenta nativa já responsável pela ação, mediante gesto explícito e interface de autenticação do sistema, quando disponível. Avaliar integração dedicada apenas para uma operação enumerada, parâmetros fechados e política local. |
| Elevar um Bash arbitrário ou aceitar uma senha na GUI | Recusar. Uma autorização ampla perderia o vínculo com a ação específica e permitiria que o script observasse credenciais ou executasse outros efeitos como administrador. |

Recomenda-se a orientação manual visível e o uso explícito de ferramentas
nativas independentes da biblioteca. Se o primeiro caso justificado exigir
integração, priorize terminal externo para uma operação revisada sem
autenticação. Antes de aprovar a implementação, demonstre que a sessão
preserva identidade do destino, argumentos, prazo e interrupção e que o
InstallApps nunca recebe teclas ou transcript com segredos. Uma aplicação
externa que peça autenticação deve usar sua interface nativa, fora da
sessão de Bash da biblioteca. Um prompt com eco desativado continua sendo
entrada entregue ao processo; por isso um terminal arbitrário não é um
mecanismo adequado para coletar senhas. Se a plataforma não oferecer o
mecanismo confiável exigido, a ação integrada fica indisponível.

Uma caixa permanece no destino conferido. Qualquer pedido legítimo de ação
no host precisa nascer como fluxo distinto no host, com aprovação própria
para operação conhecida. Preserve a recusa de wrappers que cruzam essa
fronteira silenciosamente. Para declarar confinamento forte em uma integração
futura, demonstre que o runtime, as montagens e os canais disponíveis na caixa
oferecem essa garantia. Uma caixa com integração ampla ao host exige revisão
dos seus limites.

## Anexo técnico · Diff conceitual e camadas

O mínimo recomendado para v1.7 usa apenas a interface existente. Este é o
diff integral do contrato para a alternativa recomendada. A assinatura
foi abreviada somente no nome dos parâmetros.

```diff
 // Runner permanece com a execução não interativa.
 fn run(
     &self,
     step: &Step,
     timeout_secs: u32,
     cancel: &AtomicBool,
     output: &mut dyn FnMut(String),
 ) -> Result<Outcome>;
```

Se a alternativa de terminal externo controlado for aprovada para estudo,
o menor modelo adicional deve distinguir interface de execução de
privilégio. O trecho representa apenas os tipos conceituais. Qualquer
nova porta, capacidade por revisão, invocação ou resultado exige uma
proposta própria após demonstração de viabilidade.

```diff
+enum SessionMode { Batch, ExternalTerminal }
+// Host administrativo exigiria um pedido tipado separado por ação aprovada.
+// ExternalTerminal mantém a autoridade de execução do usuário.
```

| Camada | Impacto da alternativa mínima |
| --- | --- |
| Core | Preserva fachada, consentimento, destino e protocolo atuais. A orientação externa não é operação da biblioteca. |
| Infra | Preserva Runner e supervisores. Uma futura integração deve isolar a sessão e usar um mecanismo de autenticação nativo só para ação específica. |
| Desktop | Explica a necessidade de sessão interativa ou autorização do sistema. Conserva foco e estado ao exibir instrução ou encaminhar a ferramenta conhecida. |

### Persistência, migração, compatibilidade e segurança

A alternativa mínima não exige migração, mantém formatos de perfil e
execuções legadas e não cria registros de sessões manuais. Para eventual
integração futura, histórico registra apenas ação, destino, datas e status
verificável. Nenhuma senha, tecla, transcript, token ou material de autenticação
vai para SQLite, Git, arquivo portátil, logs, argumentos, variáveis de ambiente,
chat ou agentes de IA. Use o mecanismo nativo, como ação polkit com agente do
sistema quando aplicável, com parâmetros validados no componente autorizado.
O escopo de cada consentimento precisa ser limitado à ação e recursos
exibidos. A falha do agente, recusa ou cancelamento interrompe a solicitação.
Encaminhar ao host por decisão interna, elevar o script completo ou
reaproveitar consentimento da biblioteca fica fora desse desenho.

### Testes e decisões

A alternativa mínima pede teste GTK por teclado, foco e ação explícita para
abrir instruções ou um destino conhecido. Para qualquer futura integração,
use terminal e agente de autenticação simulados. Teste identidade e troca
de destino, fechamento abrupto, timeout, cancelamento, código de saída
visível, recusa de autorização, indisponibilidade do agente e rejeição de
operação fora da lista. Verifique que nenhum dado de entrada de autenticação
chega a histórico, logs, argumentos ou prompt. Exercite que uma caixa incapaz
de cumprir a restrição de destino seja recusada e que tentativas de fallback
sejam bloqueadas.

Para aprovação **E**, manter v1.7 conceitual com orientação e ferramentas
nativas. Um terminal externo integrado só merece contrato novo depois de
identificar jornada recorrente e demonstrar supervisão e fronteiras do
ambiente. Terminal incorporado ou operação administrativa tipada devem
ser avaliados separadamente, com caso concreto e provas próprias.
