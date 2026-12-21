# Diagnóstico da versão alpha

Primeiro, veja onde ocorreu o problema. Se o programa abriu, mas um comando falhou, procure o passo em [Histórico](#a-execução-falhou-ou-foi-interrompida). Se a busca está vazia, confira o [catálogo](#o-catálogo-flatpak-está-indisponível).

## O aplicativo não abre ou abre outra versão

No sistema principal, execute `./install.sh --check` com os mesmos
`PREFIX` e `XDG_DATA_HOME` da instalação. Use `./install.sh --diagnose`
para encontrar cópias no PATH, registro de integridade, lançador,
exportações Distrobox e instâncias visíveis em `/proc`. Compare
`target/release/installapps --build-info` na dev-box com o executável
absoluto do host. O pacote extraído de um build antigo pode conter a
mesma versão pública com um commit ou hash de fontes diferentes.
O GTK pode apresentar uma instância já aberta. Termine operações e feche
a aplicação antes de testar o menu. Use `--diagnose --sanitized` quando
precisar compartilhar os resultados. [Compatibilidade](installation.md#requisitos-e-compatibilidade)

## O catálogo Flatpak está indisponível

Abra o InstallApps no sistema em que usa o Flatpak. Em **Explorar**, limpe os filtros e escolha **Atualizar catálogo** com acesso à rede. Tente buscar pelo ID, como `com.visualstudio.code`. Se ainda não aparecer, confira se o remoto é da sua conta. Um resultado no terminal pode vir do catálogo do sistema.
A pesquisa usa o índice local sem conectar aos remotos. Catálogo válido
vazio, pesquisa sem correspondências, AppStream ausente e metadados
rejeitados têm causas diferentes.

- `flatpak_executable=missing` ou `libflatpak=unavailable` indica que o
  ambiente atual precisa do Flatpak ou da biblioteca carregável.
  O valor `wrapper` identifica um intermediário, como o que repassa
  comandos de uma dev-box para o host. O catálogo requer o binário nativo.
- `flatpak_scope=system-only` indica que os remotos habilitados estão
  apenas no sistema. `flathub_scope=system-only` trata do Flathub
  especificamente. O preparo usa um remoto de usuário elegível.
- Os contadores de remotos desabilitados, configuração GPG ausente e
  configuração inelegível ajudam a conferir o escopo, HTTPS e o
  chaveiro. São sondagens locais. A atualização do Flatpak valida
  a origem e pode falhar por rede ou assinatura.
- AppStream ausente ou antigo requer conferir a disponibilidade do
  remoto e os metadados. Se a atualização falhar, resultados offline
  podem vir do índice compatível já existente.
- `flatpak_cache=invalid` ou `unavailable` aponta para o formato,
  permissões ou armazenamento local. O cache fica sob
  `$XDG_CACHE_HOME/installapps`, por padrão `~/.cache/installapps`.
  A biblioteca de scripts usa o diretório de dados e continua acessível.

O instalador e o diagnóstico não adicionam remotos. Dentro de Distrobox,
repita o diagnóstico no Bazzite para comparar os dois ambientes.
Para registrar tempos, bytes e motivos de rejeição sem URLs ou caminhos
de remotos, abra o aplicativo com `INSTALLAPPS_FLATPAK_DEBUG=1` no
terminal e reproduza o problema.

## O script não salva

Confira se o nome e o código foram preenchidos e se há um destino escolhido. Use **Validar script**. Em requisitos, separe nomes simples por vírgulas, sem caminhos ou opções. Use minúsculas para distribuição e arquitetura. Confira o espaço livre e `git --version` no ambiente do InstallApps. Em caso de conflito, preserve o rascunho, compare com a versão salva e reabra o perfil.

## O destino está bloqueado

- Confira o ambiente indicado no plano. No terminal do destino, use `cat /etc/os-release` e `uname -m`. Para um script que depende de Flatpak, por exemplo, confira `command -v flatpak`.
- No sistema principal, confira `distrobox list` e `podman info --format '{{.Host.Security.Rootless}}'`. O segundo deve indicar `true`. Verifique se a caixa está ativa, com o usuário e a pasta pessoal esperados, Bash e `setsid`.
- Se a caixa foi recriada com o mesmo nome, confira a nova identidade e refaça o vínculo no editor. O aplicativo bloqueia um vínculo inválido e não muda automaticamente para o sistema principal.
- Se a criação foi interrompida, examine as caixas e imagens locais antes de tentar de novo. Pode haver resíduos de download ou de criação.

No Bazzite, evite alterações na base imutável. Para aplicativos de usuário, avalie uma caixa compatível ou Flatpak de usuário. Confira a integração gráfica e como atualizar ou remover cada aplicativo. O InstallApps não inicia caixas, não exporta atalhos e não oferece suporte a drivers, kernel, senhas, `sudo` ou serviços administrativos.

## A execução falhou ou foi interrompida

Antes de tentar de novo, [veja como pedir uma correção à IA](getting-started.md#se-algo-der-errado). Em **Histórico**, confira o último passo iniciado, o destino e a saída. Os passos seguintes podem ter sido ignorados. Verifique o que mudou antes de executar novamente. O histórico registra a versão usada naquela execução. Se houve falha ou estouro de tempo, o passo oferece [Pedir correção à IA](getting-started.md#se-algo-der-errado). Antes de autorizar uma nova execução, confira a versão e o destino no plano.

## O pedido à IA não pode ser enviado

Confira o nome do modelo e o serviço local. O envio automático pelo Ollama bloqueia o bloco de dados selecionados. Veja como [conferir a solicitação](getting-started.md#agentes-e-privacidade). Você pode continuar editando o script sem IA.

Se precisar [relatar um problema](../../CONTRIBUTING.md#abrir-uma-issue), tente reproduzi-lo com o [exemplo inofensivo](getting-started.md#salvar-o-primeiro-script). Preserve seus dados pessoais e evite publicar logs completos.

## Atualizar o pré-prompt de um perfil existente

Em **Preferências → Personalizar pré-prompt**, escolha **Restaurar texto original**. Compare o texto atual com o padrão desta versão. **Usar texto padrão** coloca o padrão no campo editável. **Salvar preferências** confirma a mudança no perfil. Você também pode cancelar a revisão ou copiar trechos para adaptar sua personalização.

[Voltar à documentação](../README.md)
