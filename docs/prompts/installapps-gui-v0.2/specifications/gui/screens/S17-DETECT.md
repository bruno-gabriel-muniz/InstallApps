# S17-DETECT — Detectar informações

**Finalidade:** Coleta seletiva (D09), distinta de compartilhamento.

## Referência visual

Detectar informações — tema Grafite (`../assets/S17-DETECT.png`)

Os dados, nomes, datas e logs da imagem são ilustrativos. A composição, proporção, alinhamento e hierarquia de ações são a referência para implementação. O conteúdo funcional completo está descrito a seguir.

## Segunda coluna (área principal)

- Categorias desmarcadas com finalidade e fonte; seleção coletiva; detectar explicitamente.

## Terceira coluna (área contextual)

- Prévia por campo com valor anterior/novo, fonte, data, indisponibilidade; ação usar selecionados quando houver resultados.

## Interações e transições

- Detectar → prévia; usar selecionados → formulário S17; somente salvar S17 persiste.

## Critérios de aceite específicos

- Cancelar descarta coleta; sem envio; nenhuma fonte proibida; campos ausentes desconhecidos.
- Aplicar os estados, foco, responsividade e componentes definidos em [COMPONENTS.md](../COMPONENTS.md) e [DESIGN-SYSTEM.md](../DESIGN-SYSTEM.md).

## Escopo da referência

Complemento funcional
