# Proposta v1.4 · Operações de scripts vinculadas à revisão

Proposta original aprovada por Bruno para a implementação do [contrato público v1.4](contracts-v1.4.md). A seleção de operações pela GUI descrita nesta proposta fica para uma etapa posterior. A GUI v0.3 continua a usar a instalação tradicional, sem argumentos.

## Lacuna reproduzível em v1.3

Para uma revisão salva que aceite `--check`, `api.plan(profile, &[script])` produz o mesmo tipo de passo que para qualquer outra instalação. `Step` fixa revisão, destino resolvido e verificações estáticas. `Runner::run` recebe esse passo e o prazo. Nenhum campo representa o pedido de executar `--check`. O `Consent` autentica por ID e digest o plano apresentado, que não contém argumentos. A situação se repete em `--uninstall`. Uma edição ou um wrapper mudaria o código e a identidade revisados. A biblioteca precisa de uma forma explícita de declarar capacidades e selecionar a operação dentro do plano.

`inspect` consulta sintaxe e requisitos do rascunho sem executar seu conteúdo. Executar `--check` roda Bash no destino. Bash arbitrário pode ignorar a operação e fazer outras alterações. Capacidades declaradas descrevem a interface esperada do script. Toda execução continua a exigir revisão humana.

## Modelo para aprovação

```rust
pub enum Operation {
    Install,
    Check,
    Uninstall,
}

pub enum ScriptCapabilities {
    Legacy,
    FlagsV1 { check: bool, uninstall: bool },
}

pub struct OperationRequest {
    pub script: Id,
    pub expected_revision: Id,
    pub operation: Operation,
}
```

- Associar capacidades à revisão exata e ao hash do código. Guardar a declaração com a versão. Para scripts gerados internamente, registrar as capacidades conhecidas apenas quando o modelo de Bash permanecer íntegro. Após edição, restauração ou importação, pedir revisão explícita da declaração antes de habilitar as operações correspondentes. Nunca inferir suporte pela presença de palavras no código.
- Manter `plan(profile, scripts)` como entrada de instalação tradicional, incluindo grupos. Adicionar uma entrada de plano individual com `OperationRequest` que confirme a revisão esperada e recuse operação indisponível. Na primeira implementação, direcionar **Verificar** e **Desinstalar** a essa entrada. Grupos continuam a usar instalação sem argumentos, com ordem e eliminação de duplicatas atuais.
- Acrescentar a operação efetiva e a forma de invocação a cada `Step`. A fachada deriva a invocação de capacidade, operação e entrada do plano. Instalação tradicional usa zero argumentos. O plano individual com protocolo `FlagsV1` usa exatamente um argumento literal entre `--install`, `--check` e `--uninstall`. `--help` fica como informação do protocolo. A porta Runner recebe por tipo fechado a invocação. Os supervisores local e Distrobox passam seus argumentos posicionais como valores, sem concatenar, interpolar ou reescrever o Bash revisado.
- Compor o digest do plano com operação e invocação efetiva em cada passo, além dos campos vigentes. Revalidar revisão, declaração de capacidades, geração, destino e argumentos antes da autorização e antes de cada efeito. Mudança invalida o plano, inclusive após um consentimento emitido para a operação antiga. Manter o consumo único e as regras de cancelamento e exclusão mútua.
- Registrar a operação no resultado por passo, junto da revisão, destino, estado, código e saída. A interface de histórico exibe a operação registrada. Nos resultados anteriores, a migração identifica a execução como instalação tradicional sem argumentos, preservando os casos de revisão sem vínculo confiável.

## Revisão na biblioteca

A terceira coluna mostra **Instalar**, **Verificar** e **Desinstalar** conforme as capacidades da versão aberta. Scripts tradicionais oferecem **Instalar**. **Revisar operação** abre a conferência com aplicativo, revisão e versão, operação, argumentos efetivos, destino, avisos e Bash integral. Uma seleção diferente descarta a revisão anterior. A confirmação de desinstalação identifica a remoção no texto e no estilo do controle, mantém o foco inicial em Cancelar e exige autorização explícita. A verificação também exige autorização vinculada ao plano. A ação estática **Verificar** do editor continua usando `inspect`.

## Persistência e portabilidade

- Adicionar capacidades por revisão e operação por resultado com migração transacional. Revisões anteriores são `Legacy`. Manter IDs, conteúdo, hashes e commits antigos. Versões antigas continuam elegíveis para instalação tradicional sem argumentos.
- Versionar o formato portátil quando passar a incluir capacidades. Exportar a declaração vinculada ao conteúdo de cada revisão correspondente. Importar o formato anterior como `Legacy`. No formato novo, conferir estrutura, referências e hash e vincular a declaração à revisão remapeada. Marcá-la como pendente de conferência local até a confirmação da pessoa. Planos, aprovações, registros do manifesto de instalação e histórico de execução ficam fora da transferência.
- Preservar dados do destino, seleção por caixa e vinculação do consentimento. Registrar que a operação pode produzir efeitos diferentes do esperado se o código desrespeitar o protocolo.

## Verificação para a implementação

- Consumidor congelado v1.4 e migração de um banco e um perfil portátil v1.3. Testar importação/exportação com revisões remapeadas, metadados ausentes, inválidos ou vinculados à revisão errada e a confirmação local da declaração.
- Validar enumeração, capacidades por revisão e bloqueio de operações sem suporte, troca de revisão ou de destino, digest por operação, tentativa de reutilizar um consentimento e revalidação imediatamente antes do passo.
- Ensaiar ambos os supervisores com um script local que imprima seus argumentos. Verificar zero argumentos para scripts tradicionais e grupos, o único argumento esperado para operações individuais, e ausência de execução em `inspect`.
- Usar ambiente temporário com fixtures para repetição de instalação, verificação, remoção, cancelamento e falha parcial. Conferir histórico, ordem dos grupos, descarte de respostas atrasadas, acessibilidade da revisão e confirmação explícita de desinstalação.

[Pedido original](../prompts/2026-12-19-v1.3-integration-and-script-lifecycle.md)
