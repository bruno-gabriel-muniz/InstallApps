# Referência técnica
## Arquitetura

O núcleo síncrono independente de GTK controla os casos de uso. Infra depende do núcleo e concentra efeitos locais e HTTP. O desktop compõe ambos, mantém widgets na thread GTK e entrega trabalho bloqueante a outras threads. O lockfile fixa a resolução para o workspace inteiro. Desenvolvimento em Ubuntu 24.04 x86_64 com GTK 4.14.5 e Rust 1.100.1.

O módulo contracts reproduz os dois blocos Rust aprovados em ordem com rustfmt e derives mecânicos para comparação e persistência interna.
