# Navegação e transições

## Seções permanentes

| Seção | Entrada | Contexto padrão |
|---|---|---|
| Início | S01 | Vazio |
| Scripts | S02 | Vazio até selecionar script |
| Grupos | S06 | Vazio até selecionar grupo |
| Agentes | S08 | Vazio até selecionar ou criar |
| Histórico | S12 | Vazio até selecionar execução |
| Perfis e arquivos | S13 | Vazio até selecionar ação ou perfil |
| Preferências | S15 | Vazio até escolher uma categoria |

S00 é o primeiro acesso sem perfil válido. As subpáginas mantêm a entrada da seção de origem destacada. S09–S11 preservam o contexto de origem quando iniciado a partir de Scripts/Grupos/Início; acessar execução pelo Histórico seleciona Histórico. S04 permanece sob Scripts. S17 acessado de S03 ou S04 permite retornar ao rascunho sem perder conteúdo. Ajuda retorna à origem com o foco anterior.

## Fluxos

```mermaid
flowchart TD
  A["S02 Scripts"] --> B["S03 Editor"]
  B --> C["S04-A Pedido"]
  C --> D["S04-B Dados"]
  D --> E["S04-C Conferência"]
  E --> F["S04-D Proposta"]
  F --> B
  B -->|Salvar| A
  A --> G["S05 Versões"]
  G --> H["S05-D Detalhes"]
  H -->|Nova versão| B
```

```mermaid
flowchart TD
  A["Script ou grupo selecionado"] --> B["S09 Revisão"]
  B --> C{"D04 Autorização"}
  C -->|Confirmar| D["S10 Execução"]
  C -->|Voltar| B
  D --> E["S11 Resultado"]
  E --> F["S12 Histórico"]
  F --> E
  E -->|Revisar novamente| B
```

```mermaid
flowchart TD
  A["S13 Perfis e arquivos"] --> B["Criar / renomear no contexto"]
  A --> C["S14 Importação no contexto"]
  A --> D["S13-EXPORT Exportação"]
  A --> E["S17 Minha máquina"]
  F["S03 / S04"] --> E
  E --> G["S17-DETECT Coleta"]
  E --> H["S18 Criar caixa"]
  E -->|Retornar com seleção| F
```

## Estado de navegação

- Distinguir seleção de item para detalhe e seleção múltipla para operação em lote.
- Ao voltar, restaurar lista, filtros, item selecionado, posição de rolagem e foco.
- Contexto por seção e item; trocar de seção não reutiliza detalhes de outra.
- Rascunho editável não é revisão persistida. Troca de perfil elimina estado de outro perfil após D08. Durante execução, impedir troca de perfil conforme contrato.
- Operações em andamento continuam sob controle do núcleo e permanecem acessíveis pela barra superior. Respostas tardias nunca aparecem no perfil ou rascunho incorreto.
- Em desktop, fechar o detalhe deixa a coluna direita vazia. Em compacto, Voltar retorna à lista ou formulário. Não transformar toda ação simples em modal.
- Manter navegação por teclado mesmo sem contexto ativo; F6 pula regiões inexistentes para fins de foco.
