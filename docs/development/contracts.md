# Contratos v1.2 e integração com a GUI

O [contrato aprovado](../../core/src/contracts.rs) e a [referência do consumidor](../../core/tests/approved.txt) incluem as três extensões.

A [proposta v1.3 para revisão](contracts-v1.3-proposal.md) detalha as operações pendentes de catálogo e verificação OCI.

## Fachada e portas

O desktop chama a fachada `InstallApps`. O núcleo define sete portas para que as regras de negócio possam ser testadas com implementações substitutas.

| Porta | Responsabilidade |
|---|---|
| `Store` | Catálogo, contexto, transações e histórico |
| `VersionControl` | Revisões de scripts no Git |
| `Archive` | Leitura e gravação do formato portátil |
| `Environment` | Descoberta, resolução do ambiente, ferramentas e verificações |
| `BoxCreator` | Prévia e criação autorizada de caixa |
| `AgentClient` | Consulta ao agente configurado |
| `Runner` | Execução, saída e interrupção dos scripts |

O [teste do consumidor](../../core/tests/consumer.rs) compara o contrato com a referência congelada e compila seu uso externo. Rode `cargo test --locked -p installapps-core --test consumer`. Mudanças públicas exigem [aprovação explícita](../../CONTRIBUTING.md#respeitar-os-contratos). Consulte também as [regras da fachada](architecture.md#regras-da-fachada).

## Compatibilidade

- `Outcome { script: Id, revision: Id, … }` e migração 002. Um registro legado sem correspondência confiável usa `Id::nil()` para o script, conserva revisão e log e aparece como não identificado. Cobertura em `legacy_history_is_scoped_and_keeps_unidentified_logs`, `offline` e na jornada GTK de arquivamento.
- `InstallApps::resolve(&self, profile: Id, destination: Destination, selected: Option<&BoxInfo>) -> Result<ExecutionSite>` e `Environment::resolve`. S03 e S17 verificam o ambiente sem salvar uma versão ou iniciar caixa. Teste `resolve_before_save_checks_profile_and_live_identity`.
- `inspect` chama `Environment::check` no destino efetivo. `plan` fixa os requisitos por passo e `execute` revalida. O pré-prompt padrão já orienta verificar dependências, evitar sudo, chamadas ao host e criação de caixas.

## S18, D11 e F16 · Criação

Implementada pela porta BoxCreator. A prévia local verifica nome, runtime, digest, presença da imagem e espaço quando disponível. Após confirmação, a fachada revalida e consome o plano uma vez. O adaptador limita a aquisição e a criação a 900 segundos e verifica nome, ID, rótulo, imagem e estado parado. Falhas podem deixar resíduos. A operação não inicia a caixa nem registra instalação.

A referência manual tem o formato `registro/repositório@sha256:<64 dígitos hexadecimais minúsculos>`. A fachada e o adaptador recusam tags e separadores inválidos, como pontos consecutivos no repositório, antes de chamar o runtime. Uma nova prévia revoga a anterior mesmo quando a nova entrada é inválida. Descartar um plano antigo pelo ID preserva o plano mais recente. Os testes `invalid_oci_repository` e `changing_image_digest` cobrem essas condições.

Os testes do núcleo verificam a exclusão mútua nos dois sentidos, o consumo após cancelamento e a revogação por alteração do perfil. Uma caixa removida, renomeada ou substituída bloqueia o plano mesmo com outra preferida disponível.

A integração foi ensaiada com executáveis simulados. A implementação segue [distrobox-create 1.8.1.2](https://github.com/89luca89/distrobox/blob/1.8.1.2/distrobox-create) e [podman pull](https://docs.podman.io/en/latest/markdown/podman-pull.1.html). A verificação compara o campo `.ID` de [imagem](https://docs.podman.io/en/v5.4.2/markdown/podman-image-inspect.1.html) e [contêiner](https://docs.podman.io/en/v5.4.2/markdown/podman-container-inspect.1.html) com as identidades esperadas. A versão e as restrições estão no [guia de instalação](../user/installation.md#dados-e-destinos). A execução real em máquina descartável permanece pendente.

## S03, S09 e S17 · Vínculo por script

Implementado por BoxSelection e LocalContext.bindings. Keep preserva, Preferred remove e Explicit fixa nome, runtime e ID integral. Uma caixa parada pode ser salva. Verificação e execução exigem a mesma caixa ativa. Uma substituição com o mesmo nome bloqueia o uso. A preferência por nome atende scripts sem vínculo. O contexto local fica fora de Git e da exportação.

## S04 e S17 · Ambiente de instalação

Implementado por collect_site e Environment::tools. A fachada confere o destino antes e depois da leitura e só consulta ferramentas se a categoria estiver marcada. A lista fixa distingue comandos disponíveis, ausentes e desconhecidos. A composição valida os campos Site e omite as datas da medição. Os requisitos do script continuam sujeitos a verificação independente.

[Índice da documentação](../README.md)
