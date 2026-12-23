# Architecture

- Étapes : Fichier (0) → ReeMaker (1) → Annexio (2) → Sommaire (3) → Export (4). ReeMaker, Annexio et Sommaire sont facultatives. Sommaire et Export sont accessibles sans PDF (sommaire seul).
- Rien n'est écrit avant l'export, qui repart des octets d'origine : cartouche, tampon Annexio, puis insertion des pages de sommaire **en dernier** (les index de pages restent ceux du document d'origine).
- Moteurs sans interface (`stamps.js`, `sommaire.js` / `lib.rs`, `reemaker.rs`, `sommaire.rs`), utilisés par l'interface et par les tests.
- Positions des tampons : fractions de la page vue, rotation incluse.
- Aperçu : web = pdf.js + calques HTML, sommaire dessiné sur canvas ; Rust = hayro + egui, sommaire rendu depuis un vrai PDF (`sommaire::standalone`).
- Release : fusion dans `main` avec nouvelle version de `rust/Cargo.toml`, voir `docs/RELEASE.md`.
