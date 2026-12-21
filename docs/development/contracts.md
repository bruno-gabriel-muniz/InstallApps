# Contratos públicos e integração com a GUI

Ao ligar um botão da interface a uma operação, comece pela fachada. Descubra quais dados precisam estar salvos e o que deve ser conferido de novo quando a resposta chegar. Os identificadores como S03 apontam para [telas da interface](interfaces.md).

O [contrato aprovado](../../core/src/contracts.rs) e a [referência do consumidor](../../core/tests/approved.txt) incluem o [ciclo de vida de scripts v1.4](contracts-v1.4.md) e as extensões v1.3 integradas à GUI v0.3.

A [proposta v1.3](contracts-v1.3-proposal.md) registra as decisões que levaram ao [pacote aprovado](../prompts/contratos-v1.3/CODEX.md).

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

Para integrar ações individuais, consulte `capabilities` com o ID da revisão exibida, use `declare_capabilities` e `confirm_capabilities` para registrar a conferência e chame `plan_operation` com essa revisão esperada. Mostre o Bash completo, a operação e a invocação antes do consentimento. Grupos e as ações atuais da GUI seguem chamando `plan`. Consulte as [combinações disponíveis e as regras de migração](contracts-v1.4.md).

## Explorar, S03 e S18 · Operações disponíveis

| Tela | Operação da fachada | Resultado |
|---|---|---|
| Explorar | `apps(profile, CatalogMode::Local, cancel)` | Catálogo do usuário, disponível sem rede. O texto de busca fica no GTK. |
| Explorar | `apps(profile, CatalogMode::Refresh, cancel)` | Atualização explícita de metadados dos remotos elegíveis. |
| S03 | `prepare_flatpak(profile, &selected, cancel)` | `Draft` editável para o destino direto e o Flatpak de usuário. |
| S18 | `verify_image(profile, reference, cancel)` | `VerifiedImage` para o Linux da arquitetura local, com a referência completa em `pinned`. |

Os workers devem descartar respostas de requisições canceladas ou substituídas. A fachada confere a geração do perfil depois das consultas bloqueantes. Os controles da GUI cancelam ou descartam operações substituídas quando a seleção ou a tela muda.

### Catálogo e preparo Flatpak

A Infra usa a API da instalação Flatpak de usuário para enumerar remotos habilitados e localizar o AppStream. O índice lê dados XML ou gzip, limita entrada e expansão e recusa declarações de entidades. A origem elegível usa HTTPS e GPG com chaveiro específico. Configurações com autenticador, chave de cliente ou verificação TLS permissiva são recusadas. O catálogo expõe o nome e a impressão SHA-256 da configuração e do chaveiro, sem expor URL ou material de confiança. Um Flatpak ausente ou um wrapper para o host resulta em `NoFlatpak`. [API Flatpak](https://docs.flatpak.org/en/latest/libflatpak-api-reference.html)

O cache privado fica em `$XDG_CACHE_HOME/installapps/flatpak-v1.json`, com fallback para `~/.cache`. Tem limite de 32 MiB, substituição atômica e bloqueio entre processos. O adaptador reaproveita o último índice íntegro para as origens compatíveis e invalida entradas de origens removidas ou alteradas. `Ready` também representa um índice válido vazio. `NoUserRemote`, `NoMetadata` e `Offline` identificam condições distintas de disponibilidade. Para a indicação de idade, use o instante UTC mais antigo das fontes incluídas e mostre um aviso se faltar a data, se estiver no futuro ou se tiver mais de 24 horas.

A leitura AppStream processa XML em fluxo, inclusive durante a
descompressão gzip. Cada origem aceita até 64 MiB de entrada gzip e
128 MiB de XML, profundidade 32 e eventos de até 1 MiB. O catálogo
tem até 20.000 entradas. O índice privado continua limitado a 32 MiB.
O XML local é preferido e o leitor tenta gzip da mesma implantação
quando o XML falha. Dados de uma origem válida ou do cache de identidade
compatível continuam pesquisáveis. Ausência real de AppStream usa
`NoMetadata`. Quando todas as fontes acessíveis falham e o cache
compatível não tem entradas utilizáveis, a consulta devolve um
`Failure` com a causa. O diagnóstico em nível debug registra motivos,
contagens e tempos, sem publicar material de confiança ou caminhos.

O preparo relê a identidade configurada e a referência completa no AppStream ativo do Flatpak, sem rede. O cache do InstallApps sozinho serve apenas para descoberta. O Bash usa o nome explícito do remoto e `app/ID/arquitetura/ramo`. Antes de invocar o instalador, o script verifica se o nome ainda consta entre os remotos de usuário. A impressão da origem é conferida durante o preparo e a configuração ou o conteúdo do remoto podem mudar até a execução. A descrição do rascunho registra esse limite. Revisar, salvar e executar seguem ações independentes. [CLI Flatpak](https://docs.flatpak.org/en/latest/flatpak-command-reference.html)

O rascunho oferece `--install` (também sem argumentos), `--check`, `--uninstall` e `--help`. Usa a referência e a arquitetura exatas. A verificação só consulta a instalação e evita consultas Flatpak que poderiam inicializar um repositório de usuário inexistente. O instalador serializa as execuções do script que compartilham o diretório XDG de estado. Somente uma instalação concluída e identificável recebe registro privado. O registro vincula referência, origem e implantação local. Para remover, é preciso que o registro e a implantação ainda coincidam. Instaladores externos não usam esse bloqueio e podem mudar a implantação. Se houver runtimes ou extensões de usuário em fim de vida, o script recusa a desinstalação para evitar a limpeza automática do Flatpak. A [fixture isolada](../../core/tests/flatpak-script.sh) exercita as operações e preservação de dados.

### Verificação OCI

Somente as cinco referências [do seletor S18](interfaces.md#estado-e-confirmação) podem iniciar uma verificação. O adaptador usa HTTPS sem credenciais locais, aceita autenticação anônima para o repositório exato e confere os destinos de registro e CDN. Lê índice, manifesto e configuração conforme necessário, com limite de 4 MiB por documento. Valida os descritores, os hashes SHA-256 e a plataforma Linux. O limite total é de 15 segundos com cancelamento durante a transferência. O verificador devolve o digest do **manifesto da plataforma** e consulta apenas metadados. [Distribuição OCI](https://specs.opencontainers.org/distribution-spec/)

O worker de S18 pode criar o `BoxSpec` com `VerifiedImage.pinned` quando a pessoa escolher **Revisar criação**. D11 recebe a mesma referência em `plan.spec.image`. O identificador do plano continua em `plan.digest`, vinculado ao consentimento de criação.

## S18, D11 e F16 · Criação

Implementada pela porta BoxCreator. A prévia local verifica nome, runtime, digest, presença da imagem e espaço quando disponível. Após confirmação, a fachada revalida e consome o plano uma vez. O adaptador limita a aquisição e a criação a 900 segundos e verifica nome, ID, rótulo, imagem e estado parado. Falhas podem deixar resíduos. A operação não inicia a caixa nem registra instalação.

A referência manual tem o formato `registro/repositório@sha256:<64 dígitos hexadecimais minúsculos>`. O pré-plano local e o adaptador de criação recusam tags e separadores inválidos, como pontos consecutivos no repositório, antes de chamar o runtime. Uma nova prévia revoga a anterior mesmo quando a nova entrada é inválida. Descartar um plano antigo pelo ID preserva o plano mais recente. Os testes `invalid_oci_repository` e `changing_image_digest` cobrem essas condições.

Os testes do núcleo verificam a exclusão mútua nos dois sentidos, o consumo após cancelamento e a revogação por alteração do perfil. Uma caixa removida, renomeada ou substituída bloqueia o plano mesmo com outra preferida disponível.

A integração foi ensaiada com executáveis simulados. A implementação segue [distrobox-create 1.8.1.2](https://github.com/89luca89/distrobox/blob/1.8.1.2/distrobox-create) e [podman pull](https://docs.podman.io/en/latest/markdown/podman-pull.1.html). A verificação compara o campo `.ID` de [imagem](https://docs.podman.io/en/v5.4.2/markdown/podman-image-inspect.1.html) e [contêiner](https://docs.podman.io/en/v5.4.2/markdown/podman-container-inspect.1.html) com as identidades esperadas. A versão e as restrições estão no [guia de instalação](../user/installation.md#dados-e-destinos). A execução real em máquina descartável permanece pendente.

## S03, S09 e S17 · Vínculo por script

Implementado por BoxSelection e LocalContext.bindings. Keep preserva, Preferred remove e Explicit fixa nome, runtime e ID integral. Uma caixa parada pode ser salva. Verificação e execução exigem a mesma caixa ativa. Uma substituição com o mesmo nome bloqueia o uso. A preferência por nome atende scripts sem vínculo. O contexto local fica fora de Git e da exportação.

## S04 e S17 · Ambiente de instalação

Implementado por collect_site e Environment::tools. A fachada confere o destino antes e depois da leitura e só consulta ferramentas se a categoria estiver marcada. A lista fixa distingue comandos disponíveis, ausentes e desconhecidos. A composição valida os campos Site e omite as datas da medição. Os requisitos do script continuam sujeitos a verificação independente.

[Índice da documentação](../README.md)
