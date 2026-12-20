# Core

- Keep use cases synchronous and independent of GTK and concrete adapters.
  Route effects through the seven existing ports.
- Enforce profile scope, generation and revision checks in the facade.
  Invalidate stale plans and consume consent once per reviewed plan.
- Compose only authorized fields. Keep proposal, save and execution separate.
- Test observable behavior with port spies. Check the external consumer
  against the frozen reference whenever a change touches a contract boundary.
- Check the line coverage minimum for this crate in
  `scripts/coverage-limits.tsv` with `./scripts/coverage.sh --strict`.
