# Desktop

- Follow Bruno's latest approved GUI specifications. Use the v0.3 package
  for Explorar, S03, S18 and the shared navigation it updates. Preserve
  the approved v0.2 specifications for the other screens and behaviors.
  Check the affected screen, focus order, compact layout and theme variants.
  Keep drafts across navigation.
- Use the InstallApps facade. Keep widgets on the GTK thread, run blocking
  calls off it and discard stale results. Never query SQLite or runtimes directly.
- Keep sharing opt-in, show the exact composed text and require fresh
  confirmation for each plan. Shortcuts must respect these choices.
- Exercise affected journeys by keyboard through AT-SPI. Check accessible
  names, focus return and contrast.
- Check the line coverage minimum for this crate in
  `scripts/coverage-limits.tsv` with `./scripts/coverage.sh --strict`.
