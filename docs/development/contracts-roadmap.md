# InstallApps · Decisões de arquitetura da Etapa 03

Para Bruno e o chat de arquitetura. A análise parte da referência publicada
`2cbf46c` e do contrato v1.4. As decisões abaixo pedem aprovação individual.
[Pedido integral](../prompts/2026-12-21-etapa-03.md) · [Decisões dos Fluxos v2](../prompts/InstallApps-fluxos-v2/03-decisoes.md)

| Decisão | O que muda para a pessoa | Recomendação e escolha para aprovação |
| --- | --- | --- |
| A · v1.5 Instalação convergente | Uma ação revisa instalação ou atualização, com efeito e destino visíveis. A outra revisa remoção. | Reusar `Install`, `Check` e `Uninstall`, com protocolo declarado e confirmado por revisão. Começar a verificação gerenciada por Flatpak de usuário. Aprovar separadamente se a instalação condicional com Bash deve entrar no primeiro recorte ou ficar individual e posterior. Uma operação `Update` só se justifica com caso que exija intenção pública distinta. |
| B · v1.5 Grupos | Uma revisão mostra a fila inteira, preservações e impedimentos. O histórico explica o resultado de cada linha. | Preservar grupos legados. Aprovar fila convergente mista, omissões explícitas e parada na primeira falha. Depende do modelo de A. |
| C · v1.5 Nível de resposta da IA | O perfil lembra Resumida, Guiada ou Técnica. Cada pedido pode mudar a escolha sem gravá-la. | Persistir só localmente, com Guiada de padrão e experiência independente. Reutilizar a composição do Desktop. Pode ser aprovada sem A ou B. |
| D · v1.6 Manutenção do InstallApps | Buscar atualização, ler a candidata e, se disponível, atualizar e reiniciar. | Reutilizar a verificação e a instalação externas com serviço próprio. Aprovar política de chave inicial, formato e escopo gerenciados, compatibilidade e recuperação antes de definir o diff completo. |
| E · v1.7 Interação | A interface identifica quando uma ferramenta precisa de terminal ou de autorização do sistema. | Manter conceitual com orientação e mecanismo nativo explícito. Avaliar terminal externo controlado apenas com caso recorrente; terminal incorporado e operação administrativa específica têm decisões próprias. |
| F · Diagnóstico de catálogo | Uma busca parcial poderia explicar a origem com falha e a idade do cache. | Preservar a proposta em separado. Só integrar a um contrato quando uma jornada de suporte exigir. A validação da origem selecionada em A funciona independentemente do relatório de catálogo. |

[V1.5 · Aplicativos, grupos e IA](contracts-v1.5-proposal.md) · [V1.6 · Manutenção](contracts-v1.6-proposal.md) · [V1.7 · Interação](contracts-v1.7-proposal.md) · [Diagnóstico por origem](catalog-diagnostics-proposal.md)

## Exemplo de revisão

> **Biblioteca · Editor**
>
> **Revisar instalação / atualização**  **Remover**
>
> **Revisão · Editor no host**
>
> Instalada 2.3 · Candidata 2.4 · Flatpak de usuário
>
> Efeito previsto · Atualizar para 2.4
>
> **Confirmar atualização**  **Voltar**

Se o editor estiver em dia, a revisão mostra **Nenhuma alteração necessária**.
Se a consulta falhar, mostra a causa e oferece tentar novamente. Uma
verificação que execute Bash aparece como ação secundária e exige uma
confirmação própria. Em **Preferências → Sobre e atualizações**, o exemplo
equivalente do InstallApps mostra a compilação instalada, a candidata e
**Atualizar e reiniciar** somente quando a consulta autenticada a habilita.

## O que já cabe no contrato vigente

A GUI pode agrupar ações por intenção, mostrar capacidades conhecidas,
descrever instalação e remoção v1.4 e continuar oferecendo verificação com
consentimento. Pode compor o nível temporário da resposta com o mecanismo
atual. A distribuição pode continuar usando a atualização manual autenticada
e a identificação da compilação existente. A orientação de terminal ou
autenticação pode permanecer no fluxo de documentação. A convergência,
os resultados observáveis, a preferência persistida e a manutenção
integrada dependem das decisões acima.
[Contrato v1.4](contracts-v1.4.md) · [Manutenção manual](../user/update.md)

## Histórico de desenho

A revisão anterior de v1.5 discutia diagnóstico por origem, uma porta de
distribuição e a possibilidade de `Operation::Update`. O diagnóstico
foi preservado em proposta própria. A manutenção externa integra a
proposta v1.6. A operação dedicada de atualização permanece como alternativa
em A. O texto anterior permanece no Git em `2cbf46c`, no arquivo
`docs/development/contracts-v1.5-proposal.md`. O contrato congelado da
v1.4 continua sendo a referência para implementação.
