# Compilation et release automatiques

Quand une modification est fusionnée dans `main` avec un numéro de version plus haut dans `rust/Cargo.toml`, GitHub construit les exécutables (Windows, Linux, macOS) et publie la release. Rien à lancer à la main.

| Workflow | Se déclenche quand | Ce qu'il fait |
|---|---|---|
| `ci.yml` | pull request, fusion dans main | tests web, tests et compilation Rust (Linux, Windows). Aucun fichier produit |
| `build.yml` | fusion dans main, ou manuel | exécutables en artefacts du run (30 jours). Aucune release |
| `release.yml` | fusion dans main qui change `rust/Cargo.toml`, tag `v*`/`V*`, ou manuel | construit, crée la release en brouillon, joint les fichiers, publie |

**Garde-fou** (fusion dans main) : si une release portant le tag `v<version>` existe déjà (brouillon compris), rien n'est reconstruit. Tag poussé et lancement manuel sont explicites : pas de vérification. Au lancement manuel, « publier » décoché laisse la release en brouillon.

## À chaque nouvelle version
1. Changer la version dans `rust/Cargo.toml` (et `Cargo.lock`, `APP_VERSION` dans `app.js`, README). Le changement de `Cargo.toml` déclenche la release et fixe le tag.
2. Ajouter `## x.y.z` dans `CHANGELOG.md` : c'est la description de la release (sinon « Pas de notes de version. »).
3. Fusionner dans `main`.

Si `Cargo.toml` change sans changement de numéro, le garde-fou voit que la release existe et ne fait rien.

La mise à jour automatique de l'application compare ce tag à sa version et vérifie le SHA-256 fourni par GitHub : aucune clé de signature à configurer.
