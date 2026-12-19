# InstallApps — Eficiência dos agentes

## Objetivo

Reduzir o consumo de tokens do Codex preservando a
qualidade do código, os testes e os contratos arquiteturais.

Execute esta tarefa diretamente, sem criar subagentes.

## 1. Configuração

Configure os agentes GUI e Backend com:

- Modelo: GPT-6.2 Sol.
- Raciocínio: Medium.
- Velocidade: Standard.

Confirme a compatibilidade das configurações com a versão
instalada do Codex.

Preserve as permissões e restrições existentes.

## 2. Delegação seletiva

Atualize o AGENTS.md com as seguintes regras:

- Resolva tarefas simples diretamente.
- Utilize especialistas somente quando necessário.
- Priorize um especialista por tarefa.
- Utilize dois especialistas apenas em trabalhos
  independentes com benefício concreto.
- Proíba delegação recursiva.
- Evite repetir análises entre coordenador e especialistas.

## 3. Gestão de contexto

- Consulte apenas documentos e trechos relevantes.
- Utilize referências a arquivos em vez de reproduzi-los.
- Evite carregar históricos de prompts automaticamente.
- Limite saídas extensas de comandos.
- Preserve detalhes necessários ao diagnóstico de erros.
- Evite releituras de arquivos inalterados.
- Evite verificações redundantes sobre o mesmo código.
- Divida implementações extensas em etapas retomáveis.

## 4. Monitoramento

Quando disponíveis, apresente por agente:

- Modelo e esforço de raciocínio.
- Tokens de entrada, cache, saída e raciocínio.
- Quantidade de chamadas ao modelo.
- Consumo incremental da tarefa atual.

Não some contadores cumulativos nem contabilize tokens
em cache duas vezes.

Não converta tokens em porcentagens de franquia sem
uma fórmula oficial verificável.

## 5. Restrições

Não altere o código funcional da aplicação.
Não retome a implementação da GUI.
Não reduza as exigências de testes e segurança.
Não modifique contratos públicos.

## 6. Entrega

- Valide as configurações.
- Atualize as instruções pertinentes.
- Registre este prompt em docs/prompts/.
- Realize os commits locais conforme AGENTS.md.
- Não realize push.

Resuma os resultados em até 200 palavras, exceto quando
for necessário explicar algum impedimento.
