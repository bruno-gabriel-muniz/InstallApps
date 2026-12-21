# Atualizar e recuperar o InstallApps

```mermaid
flowchart TD
    Local["Compilar no checkout ou obter um pacote conhecido"] --> Review["Conferir versão, formato e destino"]
    Release["Obter manifesto e assinatura"] --> Verify["Validar assinatura e revisar a versão"]
    Verify --> Download["Baixar o pacote aprovado e validar a soma"]
    Download --> Review
    Review --> Ready["Fechar o InstallApps e preservar os dados"]
    Ready --> Install["Instalar ou substituir em um prefixo"]
    Install --> Check{"Executável e lançador verificados?"}
    Check -->|Sim| Use["Abrir o InstallApps"]
    Check -->|Falha na primeira instalação| Fix["Conferir o erro e repetir a instalação"]
    Check -->|Falha na atualização| Restore["Restaurar a instalação anterior"]
    Fix --> Review
    Use --> Rollback["Reverter manualmente se precisar"]
    Rollback --> Compatible{"Banco compatível com a versão anterior?"}
    Compatible -->|Sim| Restore
    Compatible -->|Não| Backup["Recuperar o backup correspondente"]
    Backup --> Restore
```

Na primeira instalação, o instalador verifica o pacote e registra o
lançador para o usuário atual. Na atualização, ele guarda o executável
anterior para recuperação. [Instalação nativa e AppImage](installation.md)

Na dev-box execute `./scripts/build-release.sh` e
`./scripts/test-install.sh`. No host, conclua as operações da interface,
feche o InstallApps e separe um backup do diretório de dados XDG inteiro
com o aplicativo fechado. Na raiz do projeto compartilhado, execute

```bash
./install.sh --update "$PWD/target/installapps-linux-$(uname -m).tar.gz"
./install.sh --check
cmp target/release/installapps "$HOME/.local/bin/installapps"
```

O instalador mostra a versão instalada, a versão candidata e o destino.
Para atualizar um AppImage, forneça o arquivo `.AppImage` e sua soma
autenticada em `--sha256`. Use `--migrate` para confirmar a troca entre
formatos e `--allow-downgrade` para autorizar a escolha manual de uma
versão mais antiga. O atualizador consulta os arquivos da sessão e
bloqueia mudanças se encontrar uma instância em execução.

## Releases assinadas

Consulte a origem e as notas no GitHub pelo link em **Preferências →
Sobre e atualizações**. Quando o mantenedor oferecer um manifesto e sua
assinatura, obtenha a chave pública do mantenedor independentemente do
download. Instale a chave em um chaveiro GPGV dedicado. Confirme sua
impressão digital em um canal já confiado antes de usar o chaveiro.
[Releases do InstallApps](https://github.com/bruno-gabriel-muniz/InstallApps/releases)

No host, revise o manifesto e a assinatura. O resultado informa versões,
origem, alterações, SHA-256 e o identificador de aprovação.

```bash
./scripts/update-release.py review release.json release.json.sig /caminho/chaveiro.gpg
```

Baixe o pacote indicado. Feche o aplicativo após terminar as operações.
Use o valor de aprovação mostrado na revisão anterior.

```bash
./scripts/update-release.py apply release.json release.json.sig /caminho/chaveiro.gpg \
  installapps-linux-x86_64.tar.gz --approve HASH_DA_REVISAO
```

A ação valida novamente o manifesto e a soma do arquivo antes da
substituição. A escolha de pré-lançamento exige `--allow-prerelease`
em ambas as etapas. A consulta de versões ocorre por ação da pessoa
usuária. O fluxo depende da distribuição inicial da chave e do manifesto
assinado pelo mantenedor.

## Recuperar a versão anterior

A atualização verifica o novo executável e o lançador antes de encerrar
a transação. Se a verificação falhar, ela restaura a instalação anterior.
Depois de uma atualização bem-sucedida, o instalador guarda a última
cópia diferente em `bin/.installapps-previous` sob o mesmo prefixo.

Use `./install.sh --rollback` com o programa fechado apenas depois de
conferir a compatibilidade da versão anterior com o esquema atual.
O rollback troca os arquivos de distribuição. Um banco que passou por
uma migração incompatível precisa do backup associado à versão
anterior. Preserve uma cópia do estado atual antes de restaurar dados
e mantenha SQLite, seus arquivos auxiliares e o Git da mesma cópia.

Em caso de encerramento abrupto do instalador, examine suas mensagens
e os diretórios `.installapps.*` nos destinos relatados. Preserve
temporários e arquivos existentes até conferir a integridade local.
