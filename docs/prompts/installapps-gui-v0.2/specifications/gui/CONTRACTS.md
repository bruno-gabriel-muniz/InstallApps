# Evolução funcional e contratos

Esta especificação descreve o comportamento da GUI e as capacidades pretendidas. O núcleo permanece a fachada `InstallApps`, apoiada por `Store`, `Environment`, `VersionControl`, `AgentClient`, `Runner` e `Archive`. As decisões da conversa de design devem ser integradas aos contratos revisados de forma explícita.

## Revisões já propostas na etapa anterior

### Identidade histórica após arquivamento

```rust
pub struct Outcome {
    pub script: Id,
    pub revision: Id,
    // Demais campos existentes permanecem.
}
```

Objetivo: resultados persistentes devem identificar a revisão exata e o script correspondente, mesmo se a cabeça mudar ou o script for arquivado. Migrar resultados legados por associação local revisão → script no mesmo perfil. Não adivinhar identificadores órfãos. Preservar ID de revisão, status e logs; exibir estado desconhecido se não for possível reconstruir. Avaliar a compatibilidade da presença obrigatória de `script` com os casos legados e encaminhar qualquer ajuste de tipo necessário à revisão de contrato.

### Resolução antecipada do ambiente

```rust
fn resolve(
    &self,
    profile: Id,
    destination: Destination,
    selected: Option<&BoxInfo>,
) -> Result<ExecutionSite>;
```

A fachada delega a `Environment::resolve`. A seleção da caixa deve ser revalidada por identidade, runtime, estado, ambiente e escopo do perfil. Sem salvar versão apenas para consultar; sem início automático de caixas paradas. S03 e S17 exibem distro, versão quando disponível, arquitetura e origem verificadas. Valores preenchidos manualmente orientam, mas não comprovam o ambiente. Se divergirem, pedir decisão antes de sobrescrever.

Confirme no repositório se as duas evoluções acima já foram aplicadas. O prompt anterior as autorizou como mudanças mínimas, não é necessário recriar caso estejam presentes. Não altere referências de testes de contratos a esmo.

## Capacidades novas derivadas da aprovação visual

| Capacidade | Comportamento desejado | Situação do contrato |
|---|---|---|
| Seleção de caixa por tarefa/script | Selecionar destino concreto em S03. Reconfirmar em S09. Preferência geral continua disponível. | A v1 usa uma caixa preferida por perfil. Examinar modelo e propor vínculo local por script ou escolha explícita por passo, sem introduzir vínculo portátil indevido. |
| Caixas dedicadas | Usuário pode manter uma caixa por aplicativo ou usar caixa compartilhada. Expor custo de armazenamento e manutenção. | Depende de seleção/associação local. Não tornar uma caixa por aplicativo obrigatória. |
| Criar Distrobox | S18 prepara nome, imagem/distribuição e revisão; D11 autoriza operação específica. Resultado de criação confirmado pela revalidação. | Novo efeito externo, fora de Environment v1 somente de leitura. Propor contrato separado de criação, validação, resultado/cancelamento e limites de execução. |
| Detectar ferramentas no destino | Mostrar distro/versão/arch e disponibilidade de requisitos e ferramentas relevantes para Bash no ambiente efetivo. | Reutilizar check/resolve onde possível. Se forem necessários fatos novos, propor tipos/campos técnicos reduzidos e método de consulta adequado. |
| Contexto para IA | Incluir fatos opcionais sobre distribuição e ferramentas da caixa escolhida, pelos campos explicitamente selecionados. | Propor integração validada com Fact/Field e Request.context se os tipos atuais não representarem esses dados. Não enviar nome real da caixa, IDs, lista de arquivos ou credenciais. |

Os desenhos S03/S17/S18 mostram o estado de produto pretendido. Antes de implementar uma capacidade que exceda os contratos, registrar problema, reprodução, impacto, proposta mínima (tipos, assinatura, migração, testes) para Bruno revisar. Continue todo trabalho que independa dessas mudanças. Não use a GUI para alcançar o runtime diretamente, simular caixa criada ou persistir vínculo em arquivo paralelo como contorno.

## Criação e isolamento

- Distrobox ajuda a separar dependências e não constitui sandbox de segurança. Recursos e arquivos pessoais podem ser compartilhados.
- Criar caixa é uma ação do aplicativo, separada de instalar o software. Conferir runtime rootless, conflitos de nome, imagem exata, disponibilidade e compatibilidade; mostrar possíveis downloads e uso de espaço.
- Não criar, ligar, baixar, remover ou exportar caixas automaticamente ao abrir o app ou gerar prompt. Não aninhar caixas nem atravessar para o host a partir de um ambiente já isolado.
- A IA produz Bash para dentro do destino selecionado. Não coloca comandos de criação/entrada de Distrobox, chamadas ao host ou sudo no Bash. O InstallApps controla a escolha e execução do ambiente.
- Armazenar preferências e vinculações da máquina localmente, por perfil; exportação portátil leva a classe de destino, sem vincular caixa concreta da máquina. Revalidar escolha imediatamente antes de executar.

## Revisão do pré-prompt

Preservar as regras do pré-prompt existente, acrescentando a intenção abaixo à redação aprovada separadamente na implementação. O usuário mantém controle de usar, editar e restaurar o pré-prompt.

> Antes de instalar, considere o ambiente efetivo escolhido. Verifique a disponibilidade dos comandos e dependências indispensáveis, sem presumir que estão presentes. No Bash, faça as verificações necessárias antes de modificar o ambiente. Se faltar um requisito, explique como resolvê-lo de maneira compatível com as permissões e o destino, ou interrompa com mensagem acionável. Instale dependências apenas quando o método for adequado ao escopo autorizado, sem elevação nem comandos destinados ao host. Caso a instalação não seja viável, peça esclarecimento antes de gerar código. Considere ambientes dedicados como uma opção de manutenção, se o usuário os escolher. Não crie caixas no script.

A inspeção do aplicativo também deve checar os requisitos declarados no destino verdadeiro. Essa inspeção não instala nada e não garante segurança ou compatibilidade plena. Tool availability e dados da máquina são informações opcionais autorizadas antes do envio. Não coletar inventários completos, nomes privados, variáveis de ambiente completas, identificadores, logs ou arquivos pessoais.

## Fluxos que não podem regredir

- SQLite e Git privado mantêm persistência, imutabilidade de revisões, concorrência otimista, hashes e isolamento por perfil.
- A edição/sugestão de IA nunca salva ou executa automaticamente. Modo manual por copiar/colar permanece funcional, Ollama conforme integração existente.
- `inspect` valida rascunho sem executar; `plan` fixa revisões, ordem, ambiente, geração, checks, digest e timeout; `execute` consome consentimento de uso único, revalida e registra resultados.
- Avisos de rede, arquivos e impossibilidade de desfazer alterações permanecem visíveis. Sem fallback de destino durante execução. Cancelamento e timeout respeitam o grupo de processos do passo, não a caixa inteira.
- Importar/exportar perfis não executa conteúdo, não exporta contexto local, logs ou segredos de integração. Dados pessoais embutidos em texto livre exigem revisão do usuário. Preserve os limites de esquema e bytes já definidos.
- A instalação do próprio InstallApps fora da dev-box permanece uma frente paralela já solicitada. Priorizar release Linux local por usuário, integração desktop, ícone, caminhos XDG e artefato instalável, sem sudo e sem depender da dev-box. Preserve dados em update/uninstall; verifique compatibilidade do binário e dependências no Bazzite. Não confundir instalação do InstallApps com execução de scripts cadastrados.
