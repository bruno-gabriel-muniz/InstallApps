# Desktop

- Preserve Bruno's approved GUI v0.2 prototypes. Check the affected screen,
  focus order, compact layout and theme variants. Keep drafts across navigation.
- Use the InstallApps facade. Keep widgets on the GTK thread, run blocking
  calls off it and discard stale results. Never query SQLite or runtimes directly.
- Keep sharing opt-in, show the exact composed text and require fresh
  confirmation for each plan. Shortcuts must respect these choices.
- Exercise affected journeys by keyboard through AT-SPI. Check accessible
  names, focus return and contrast.
