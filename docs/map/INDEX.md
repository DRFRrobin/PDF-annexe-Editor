# Carte du projet Annexio

Tampons rouges et sommaire des annexes sur un PDF, 100 % local. Deux versions à garder identiques : web (racine, JS sans build) et bureau Windows (`rust/`, egui + lopdf).

- Lancer le web : `python3 -m http.server` · tests : `node tests/stamps.test.js`, `node tests/sommaire.test.js`
- Rust (dans `rust/`) : `cargo run -- fichier.pdf` · tests : `cargo test`

| Fichier | Contenu |
|---|---|
| [ARCHITECTURE.md](ARCHITECTURE.md) | étapes, flux, export |
| [FILES.md](FILES.md) | rôle de chaque fichier |
| [DATA.md](DATA.md) | état, réglages mémorisés |
| [CONVENTIONS.md](CONVENTIONS.md) | règles et pièges |
| [CHANGELOG-DEV.md](CHANGELOG-DEV.md) | dernières modifications |
