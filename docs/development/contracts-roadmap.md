# InstallApps · Decisões de arquitetura da Etapa 03

Para Bruno e o chat de arquitetura. A etapa 03B partiu da referência
publicada `931d705`, com contrato vigente v1.4. A, B e C têm aprovação
conceitual. **O diff público v1.5 aguarda aprovação final para a etapa 04.**
[Revisão arquitetural](contracts-v1.5-review.md) · [Candidato completo](contracts-v1.5-candidate.rs) · [Patch](contracts-v1.5.patch) · [Pedido integral da etapa 03B](../prompts/2026-12-21-etapa-03b.md)

| Decisão | O que muda para a pessoa | Situação |
| --- | --- | --- |
| A · v1.5 Instalação convergente | Uma ação revisa instalação ou atualização, com efeito e destino visíveis. Remoção tem revisão própria. | Aprovados o protocolo por revisão, Flatpak gerenciado de usuário e Bash condicional individual. Habilitação de mutações Flatpak depende das garantias experimentais da revisão. |
| B · v1.5 Grupos | Uma revisão mostra a fila, preservações e impedimentos. O histórico explica o resultado de cada linha. | Aprovadas a compatibilidade com grupos legados, omissões explícitas e parada na primeira falha. B3 foi descartada; uma nova revisão recalcula o estado. |
| C · v1.5 Nível de resposta da IA | O perfil lembra Resumida, Guiada ou Técnica. Cada pedido pode mudar a escolha temporariamente. | Aprovada a persistência privada com Guiada de padrão e experiência independente. |
| D · v1.6 Manutenção do InstallApps | Buscar atualização, ler a candidata e, se disponível, atualizar e reiniciar. | Aprovação conceitual para v1.6. Política de confiança, escopo e recuperação seguem no desenho próprio. |
| E · v1.7 Interação | A interface identifica quando uma ferramenta precisa de terminal ou autorização do sistema. | Abordagem mínima de autenticação aprovada conceitualmente para v1.7. |
| F · Diagnóstico de catálogo | Uma busca parcial poderia explicar a origem com falha e a idade do cache. | Adiado, em proposta própria. |

[V1.5 · Proposta de partida](contracts-v1.5-proposal.md) · [V1.6 · Manutenção](contracts-v1.6-proposal.md) · [V1.7 · Interação](contracts-v1.7-proposal.md) · [Diagnóstico por origem](catalog-diagnostics-proposal.md)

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
proposta v1.6. A etapa 03B formalizou `Install` como intenção convergente.
O texto anterior permanece no Git em `2cbf46c`, no arquivo
`docs/development/contracts-v1.5-proposal.md`. O contrato congelado da
v1.4 continua sendo a referência para implementação.
