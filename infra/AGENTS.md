# Infrastructure

- Implement the core ports. Keep use case decisions in the facade.
- Preserve SQLite transactions, confirmed Git parents and profile isolation.
  Keep machine context out of Git and portable files. Revalidate import bytes.
- Recheck the selected running Distrobox by identity. Never create or start
  a box, or fall back to the host. Preserve cancellation and output limits.
- Keep Ollama on loopback. Use temporary stores, the fake runtime and
  a disposable HTTP server in integration tests.
