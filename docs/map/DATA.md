# Données

- Web : `localStorage` clé `annexio.web.v2` → `{ rm, an, som, set, arrets }`. Rust : `settings.txt`, lignes `clé=valeur` (`Settings`).
- Sommaire : `{ style: table|list, title, size, pos: start|after|end, after, rows: [{ num, title, folio }] }` ; textes libres.
- Liés au document, remis à zéro à l'ouverture d'un autre PDF : positions du foliotage, pages « nouvelle annexe », lignes du sommaire (non mémorisées).
