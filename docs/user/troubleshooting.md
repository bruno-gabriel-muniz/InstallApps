# Diagnóstico da versão alpha

## O aplicativo não abre

No sistema principal, execute `./scripts/install.sh verify` na pasta do pacote extraído, com os mesmos valores de `PREFIX` e `XDG_DATA_HOME` usados ao instalar. Se houver erro de arquitetura, GTK ou glibc, veja a [compatibilidade do pacote](installation.md#2-instalar-no-bazzite). Se o menu abrir outra instância, feche a sessão de desenvolvimento e tente novamente.

## O script não salva

Confira se o nome e o código foram preenchidos e se há um destino escolhido. Use **Validar script**. Em requisitos, separe nomes simples por vírgulas, sem caminhos ou opções. Use minúsculas para distribuição e arquitetura. Confira o espaço livre e `git --version` no ambiente do InstallApps. Em caso de conflito, preserve o rascunho, compare com a versão salva e reabra o perfil.

## O destino está bloqueado

- Confira o ambiente indicado no plano. No terminal do destino, use `cat /etc/os-release` e `uname -m`. Para um script que depende de Flatpak, por exemplo, confira `command -v flatpak`.
- No sistema principal, confira `distrobox list` e `podman info --format '{{.Host.Security.Rootless}}'`. O segundo deve indicar `true`. Verifique se a caixa está ativa, com o usuário e a pasta pessoal esperados, Bash e `setsid`.
- Se a caixa foi recriada com o mesmo nome, confira a nova identidade e refaça o vínculo no editor. O aplicativo bloqueia um vínculo inválido e não muda automaticamente para o sistema principal.
- Se a criação foi interrompida, examine as caixas e imagens locais antes de tentar de novo. Pode haver resíduos de download ou de criação.

No Bazzite, evite alterações na base imutável. Para aplicativos de usuário, avalie uma caixa compatível ou Flatpak de usuário. Confira a integração gráfica e como atualizar ou remover cada aplicativo. O InstallApps não inicia caixas, não exporta atalhos e não oferece suporte a drivers, kernel, senhas, `sudo` ou serviços administrativos.

## A execução falhou ou foi interrompida

Em **Histórico**, confira o último passo iniciado, o destino e a saída. Os passos seguintes podem ter sido ignorados. Verifique o que mudou antes de executar novamente. O histórico não comprova que um aplicativo continua instalado. Uma nova revisão usa as versões atuais dos scripts ativos.

## O pedido à IA não pode ser enviado

Confira o nome do modelo e o serviço local. O envio automático pelo Ollama bloqueia o bloco de dados selecionados. Veja como [conferir a solicitação](getting-started.md#agentes-e-privacidade). Você pode continuar editando o script sem IA.

Se precisar [relatar um problema](../../CONTRIBUTING.md#abrir-uma-issue), tente reproduzi-lo com o [exemplo inofensivo](getting-started.md#salvar-o-primeiro-script). Preserve seus dados pessoais e evite publicar logs completos.

## Atualizar o pré-prompt de um perfil existente

Em **Preferências → Personalizar pré-prompt**, escolha **Restaurar texto original**. Compare o texto atual com o padrão desta versão. **Usar texto padrão** coloca o padrão no campo editável. **Salvar preferências** confirma a mudança no perfil. Você também pode cancelar a revisão ou copiar trechos para adaptar sua personalização.

[Voltar à documentação](../README.md)
