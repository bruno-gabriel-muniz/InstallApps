# Guia rápido para agentes
Leia [as regras](AGENTS.md) e [arquitetura](DOCS.md#arquitetura).
Workspace na raiz. core/src/lib.rs contém a biblioteca de domínio, infra/src/lib.rs os adaptadores e desktop/src/main.rs o binário. Use `cargo test --locked -p installapps-core` para o núcleo, `cargo test --locked -p installapps-infra` para integração e `cargo check --locked -p installapps` para GTK.

Em impedimento de contrato, apresente a Bruno a assinatura exata, reprodução mínima, impacto e diff proposto para o chat de desenho. Aguarde substituição aprovada sem editar a interface nem a referência.

Contrato v1.1 em core/src/contracts.rs. Rode `cargo test -p installapps-core --locked --test consumer`. A referência core/tests/approved.txt é congelada.

Em core/src, lib.rs compõe service e Service. validation e catalog cuidam de Change, prompt de Request, portable da cópia e plan da sequência. Testes com seis portas espiãs em tests.rs. Veja [regras](DOCS.md#regras-da-fachada).

Em infra/src, store::Db implementa Store com 001.sql e git::Git implementa VersionControl. Teste com cargo test --locked -p installapps-infra orphan.

Archive → infra/src/archive.rs, Document privado. Teste cargo test --locked -p installapps-infra archive.

AgentClient → infra/src/ollama.rs. Teste de loopback com cargo test --locked -p installapps-infra isolated_http.

Environment → system::Linux. Runner → process::Bash e supervisor.sh/interrupt.sh. connect compõe o serviço. Teste cargo test --locked -p installapps-infra --test journeys.
