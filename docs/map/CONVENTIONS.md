# Conventions

- Interface, commentaires et changelog en français. Toute fonction existe en web **et** en Rust, avec la même mise en page.
- Chaque mise à jour : +0.0.1 dans `app.js` (`APP_VERSION`), `rust/Cargo.toml`, `rust/Cargo.lock`, `README.md`, et une section dans `CHANGELOG.md`.
- Polices PDF standard (WinAnsi) : tout nouveau caractère spécial se déclare dans `win_ansi`, `glyph_width` et `reg_glyph` côté Rust.
- Une ligne de sommaire avec un numéro seul est ignorée (le numéro est proposé d'office).
- Test de l'export Rust sans boîte de dialogue : variable `ANNEXIO_TEST_OUT` (version debug).
