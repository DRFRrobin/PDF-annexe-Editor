# Fichiers

## Web
- `index.html` : panneaux des 5 étapes (`.step[data-step]`), paramètres · `style.css` : thèmes clair/sombre
- `app.js` : état `S`, étapes, aperçu, formulaires (`FIELDS`), export (`exportPdf`)
- `stamps.js` : cartouche, tampon Annexe (`annexInfo`), plages, nom du fichier
- `sommaire.js` : `layout`, `insert`, `merge`, `nextRow`
- `tests/*.test.js` : tests Node · `vendor/` : pdf-lib, pdf.js

## Rust (`rust/src/`)
- `lib.rs` : tampon Annexe, polices, WinAnsi · `reemaker.rs` : cartouche, nom, `export` cumulé · `sommaire.rs` : équivalent de `sommaire.js`
- `gui.rs` : `App`, clavier, barre du bas · `steps.rs` : panneaux · `workflow.rs` : étapes, foliotage, export · `preview.rs` : miniatures, aperçu
- `settings.rs` : réglages · `update.rs` : mise à jour auto · `wasm.rs` : liaison WebAssembly

## Autres
- `.github/workflows/` : `ci.yml`, `build.yml`, `release.yml` · `docs/` : RELEASE.md, maquettes
