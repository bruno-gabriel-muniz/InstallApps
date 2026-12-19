# InstallApps — Implementação dos contratos v1.3

Aprovo explicitamente a atualização dos contratos públicos
para a versão v1.3, conforme os arquivos disponibilizados em:

docs/prompts/contratos-v1.3/

Leia o CODEX.md desse diretório e execute integralmente
a implementação especificada.

A proposta foi revisada após o commit 5955574.

Utilize contracts-v1.3.rs como referência contratual
aprovada e contracts-v1.3.patch para aplicar as alterações.

Os arquivos core-discovery.rs e infra-oci.rs contêm
implementações privadas de referência. Revise, adapte,
complete e teste essas implementações conforme necessário.

## Escopo

- Atualização dos contratos públicos.
- Implementação dos casos de uso no Core.
- Implementação dos adaptadores na Infra.
- Catálogo Flatpak e AppStream.
- Cache local e atualização de metadados.
- Preparação de scripts Flatpak.
- Verificação de imagens OCI.
- Testes unitários, de integração e de contratos.

## Coordenação

Priorize o agente Backend.

Não acione o agente GUI nesta etapa, salvo se houver
uma necessidade concreta de compatibilidade que não
possa ser resolvida pelo coordenador.

Preserve a GUI v0.3 existente.

Não refaça os protótipos, a navegação ou as alterações
visuais concluídas anteriormente.

A integração visual das novas operações será realizada
em uma etapa posterior.

## Qualidade e eficiência

Siga o AGENTS.md e as instruções das crates afetadas.

Preserve a estratégia de economia de contexto.
Evite verificações redundantes e leituras desnecessárias.

Mantenha os critérios de cobertura vigentes e a correção
da instrumentação realizada em 5955574.

Não utilize implementações fictícias em produção.

Implemente integralmente os adaptadores reais, tratando
indisponibilidade, cancelamento, limites e falhas.

Não altere outras interfaces públicas além das aprovadas.

## Entrega

Realize commits incrementais conforme AGENTS.md.

Registre este prompt e os arquivos do pacote no histórico
de desenvolvimento.

Apresente:

- Funcionalidades implementadas.
- Decisões técnicas tomadas.
- Testes e cobertura.
- Commits realizados.
- Limitações restantes.
- Operações disponíveis para integração com a GUI.
- Consumo incremental dos agentes, quando disponível.

Não realize push.
