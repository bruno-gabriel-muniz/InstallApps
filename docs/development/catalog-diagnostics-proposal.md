# Proposta independente · Diagnóstico por origem do catálogo

Proposta preservada da discussão anterior de v1.5. Uma revisão de instalação
precisa validar a origem escolhida mesmo quando o catálogo só oferece uma
visão parcial. O relatório de todas as origens pode ser aprovado em separado,
quando houver uma necessidade concreta de suporte. Escopo de sistema merece
decisão própria. [Roteiro de decisões](contracts-roadmap.md)

## Diagnóstico e origens do catálogo

Em v1.4, `apps(profile, Local, cancel)` pode retornar `Ready` com dados
de um remoto saudável enquanto outro remoto falhou. A GUI recebe as
entradas utilizáveis e o tracing local registra a falha. A UI consegue
distinguir uma falha total (`Failure`) de `NoMetadata`, mas carece de
diagnóstico por remoto e indicação de cache reaproveitado no resultado
parcial.

Exemplo mínimo. Dois remotos de usuário elegíveis foram configurados.
Um foi indexado e o XML do outro falhou. A busca deve continuar no
primeiro e, se presente, usar apenas um cache do segundo com a mesma
identidade. O detalhe deve dizer qual origem falhou, o motivo e a idade
dos dados exibidos. A saída para suporte deve omitir nomes e caminhos.

Alternativas avaliadas. O tracing e o diagnóstico externo podem ser
mantidos como único canal de investigação. Uma extensão pode retornar
um relatório paralelo opcional para preservar o antigo resultado. A
modificação direta de `AppCatalog` ou de `CatalogState` é incompatível
com consumidores que constroem o struct ou fazem match exaustivo.

```diff
+struct CatalogReport {
+    catalog: AppCatalog,
+    sources: Vec<SourceStatus>,
+    cache: CacheStatus,
+}
+enum SourceIssue {
+    MissingMetadata, LimitExceeded, ReadFailed, InvalidGzip, InvalidXml,
+    Disabled, Ineligible, GpgConfiguration, RefreshFailed, Timeout,
+}
+// Porta Environment e fachada da nova revisão, se aprovadas.
+fn catalog_report(&self, profile: Id, mode: CatalogMode,
+                  cancel: &AtomicBool) -> Result<CatalogReport>;
```

`SourceStatus` vincularia a identidade da origem, os metadados servidos
e a ocorrência. `CacheStatus` indicaria falta, uso, corrupção ou erro de
persistência. A Infra distingue causas e protege dados sensíveis. A
fachada mantém autorização, escopo e identidade. A GUI escolhe o texto
e a saída sanitizada. Um cancelamento descarta respostas da consulta,
inclusive se o perfil mudou. O cache privado pode manter a versão do
formato atual enquanto armazena o índice compatível. Problemas de
sondagem ficam em memória.

Para descoberta em escopo de sistema, a alteração mínima é representar
explicitamente `User` e `System` no descritor de origem. `System`
pode aparecer como leitura, sem habilitar o preparo de instalação de
usuário. Instalar no escopo do sistema é um fluxo separado e precisaria
de destino, consentimento e um contrato próprio. A alternativa atual
é detectar remotos de sistema no diagnóstico local. Testes devem cobrir
remoto de sistema exclusivo, identidade simultânea user/system com
mesmo nome, GPG inválido, publicação parcial, cache incompatível,
conflitos, tempo esgotado e cancelamento.
