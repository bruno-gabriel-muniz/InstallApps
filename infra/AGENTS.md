# Infrastructure

- Implement the core ports. Keep use case decisions in the facade.
- Preserve SQLite transactions, confirmed Git parents and profile isolation.
  Keep machine context out of Git and portable files. Revalidate import bytes.
- Recheck the selected running Distrobox by identity. Never start a box or
  fall back to the host. Only create a stopped box through BoxCreator after
  separate approval. Preserve cancellation and output limits.
- Keep Ollama on loopback. Use temporary stores, the fake runtime and
  a disposable HTTP server in integration tests.
- Check the line coverage minimum for this crate in
  `scripts/coverage-limits.tsv` with `./scripts/coverage.sh --strict`.
