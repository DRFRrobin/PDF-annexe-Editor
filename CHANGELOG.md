# Changelog

Règle : à chaque mise à jour, le numéro de version augmente de 0.0.1 (modifier `APP_VERSION` dans `app.js` et ajouter une entrée ici).

## 1.1.28
- **Nouvelle étape « Sommaire » (web et Rust)**, entre Annexio et Export : écrivez pour chaque annexe son **numéro**, son **intitulé** et le **folio où elle commence** ; l'outil crée une ou plusieurs pages A4 de sommaire, écrites **en rouge**. Un tableau trop long passe à la page suivante (titre « (suite) », en-tête répété, pagination 1/2, 2/2…) et un intitulé long revient à la ligne.
- **Deux formats** : tableau (Annexe | Intitulé | Folio) ou **liste** `Annexe 11 : Procédure A . . . . . . F 42`, avec points de conduite et folios alignés à droite. « Annexe » et « F » sont ajoutés d'office. Le choix est mémorisé.
- **Sommaire seul, sans PDF** : bouton « Créer un sommaire seul, sans PDF » à l'étape Fichier (ou clic direct sur l'étape Sommaire) ; l'export crée un nouveau PDF nommé d'après le titre du sommaire. Si un PDF est ouvert ensuite, les lignes écrites sont gardées.
- « Remplir n° et folios » reprend les annexes de l'étape Annexio et le folio ReeMaker de leur première page (ou son numéro de page sans foliotage), sans effacer les intitulés déjà écrits.
- Emplacement au choix : au début, après une page donnée ou à la fin. Titre et taille du texte réglables, aperçu immédiat. Les folios et tampons des autres pages ne changent pas ; les pages de sommaire ne sont pas foliotées. Sans annexe écrite, aucune page n'est ajoutée. Les lignes sont remises à zéro quand un PDF en remplace un autre.
- L'export devient l'étape 5 (`Alt+5`).
- Rust : « œ », « … » et les guillemets courbes sont maintenant écrits correctement dans les tampons (ils devenaient « ? »).

## 1.1.27
- **Release Windows uniquement** : les workflows `release.yml` et `build.yml` ne construisent plus que `annexio-windows-x86_64.exe` (plus de Linux ni de macOS, dont les machines macOS saturées bloquaient la publication). La CI continue de tester sous Linux et Windows. La version 1.1.26 (plusieurs annexes) est livrée dans cette release.

## 1.1.26
- **Plusieurs annexes dans un même PDF (web et Rust)** : à l'étape Annexio, cochez les pages où commence une nouvelle annexe (case « Nouvelle annexe » sous chaque miniature, case de la page courante dans le panneau, touche **N**). À partir d'une page cochée, le numéro d'annexe augmente de 1, le folio repart à 1 et le total est celui de cette annexe : `Annexe 3 Folio 1/3` … `Annexe 4 Folio 1/4` … Sans case cochée, rien ne change. Les cases sont remises à zéro à l'ouverture d'un autre PDF.

## 1.1.25
- **Workflows GitHub (méthode « release automatique »)** : `ci.yml` (PR et main : tests web, tests et compilation Rust sur Linux et Windows), `build.yml` (main ou manuel : exécutables en artefacts 30 jours, sans release), `release.yml` (fusion dans main qui change `rust/Cargo.toml`, tag `v*`/`V*` ou lancement manuel : tag `v<version>` déduit de Cargo.toml, **garde-fou** si la release existe déjà, notes tirées de la section du CHANGELOG, création en brouillon puis publication, fichiers Windows/Linux/macOS joints).

## 1.1.24
- **Rust : compilation optimisée** (LTO complète, 1 unité de génération) pour un exécutable plus rapide ; les dépendances sont aussi optimisées en mode développement (aperçu PDF plus fluide dans les builds de test). Aucun changement fonctionnel.

## 1.1.23
- **Nouveau gabarit du cartouche, fidèle au modèle d'origine** (web et Rust) : police Arial/Helvetica, traits de même épaisseur, ligne 2 coupée vers 65 %, ligne 3 vers 45 %, « Tr 0 » à position fixe à droite de la ligne 1 (il chevauche donc un long nom de site, comme sur l'original), arrêt aligné à droite. Largeur fixe : un texte trop long déborde au lieu d'agrandir la case.
- **Paramètres → Version du cartouche** : **V0** = modèle d'origine avec ses défauts (par défaut) ; **V1** = mise en page adaptative de la version précédente. Réglage mémorisé, appliqué à l'aperçu et au PDF exporté.

## 1.1.22
- **Nom du PDF exporté (web et Rust)** : il commence maintenant par les folios du cartouche ReeMaker — `Folio 36 à 54 de REE JPJ 701 Tr 0 Ind A.pdf` (`Folio 36 de …` s'il n'y a qu'une page). Ce sont les folios posés par ReeMaker (première et dernière page foliotée), pas ceux du tampon Annexio. Sans foliotage, le nom reste `REE … Tr … Ind ….pdf`.
- Nouvelle variable `{folios}` du modèle (« 36 à 54 ») ; modèle par défaut : `[Folio {folios} de ][REE {ree}][ Tr {tranche}][ Ind {indice}]`. L'ancien modèle par défaut, s'il était mémorisé, est remplacé automatiquement ; un modèle personnalisé n'est pas touché.

## 1.1.21
- **Application Rust : même parcours que la version web** — barre à chevrons Fichier → ReeMaker → Annexio → Export (Alt+1…4), ⚙ Paramètres en fenêtre (apparence, tampons, modèle de nom, mises à jour, raccourcis).
- Étape **ReeMaker** : cartouche à 3 lignes dessiné en vectoriel dans le PDF (rotation de page gérée), foliotage page par page (clic = placer, Entrée / clic droit = valider, Passer, Précédente, Pivoter, Tampon −/+, garder la position, Annuler), folios continus sans trou, zoom, orientation 0/90/180/270° ou **automatique** (sens de lecture du texte lu dans le contenu de la page).
- Étape **Annexio** : le tampon « Annexe X Folio n/N » existant (désormais placé en bas à gauche par défaut). Étape **Export** : récapitulatif et **nom automatique** `REE … Tr … Ind ….pdf` (modèle réglable) ; un seul PDF avec les deux tampons.
- Miniatures (pastille = page tamponnée), zoom, annuler/rétablir sur l'étape Annexio, réglages ReeMaker mémorisés.
- Version web : inchangée (seul le numéro suit).

## 1.1.20
- **Nom du PDF exporté automatique** d'après ReeMaker : « REE {ree} Tr {tranche} Ind {indice} » (ex. `REE JPJ 701 Tr 0 Ind A.pdf`, `Tr 1,2` si plusieurs tranches). Les parties vides disparaissent ; si ReeMaker est ignoré ou sans REE/indice, le nom reste « <original>_folioté.pdf ». Le nom se met à jour tout seul tant qu'on ne l'a pas modifié à la main (bouton « ↺ Nom automatique »).
- Modèle de nom réglable dans ⚙ (variables {ree} {tranche} {indice} {site} {arret} {cycle} {nom} {folio1} {folio2} ; `[ … ]` = partie facultative).
- À l'export, le navigateur ouvre la vraie boîte « Enregistrer sous » avec ce nom (Chrome, Edge) ; sinon téléchargement classique.

## 1.1.19
- Cartouche ReeMaker : le numéro de tranche est précédé de « Tr » (« Site de … Tr 0 », « Tr 1, 2 », « Tr 1-4 »).

## 1.1.18
- **Version web** : nouvelle interface en 4 étapes à chevrons (Fichier → ReeMaker → Annexio → Export), façon logiciel de montage (proposition A). Aperçu commun avec miniatures, zoom (Ctrl+molette) et calques visibles ; thème Système / Clair / Sombre ; réglages mémorisés.
- Nouvelle étape **ReeMaker** : cartouche à 3 lignes (site + tranche, REE + indice, folio + type d'arrêt), foliotage page par page (clic = placer, Entrée / clic droit = valider, Passer, Précédente, garder la position), folios continus, zoom, orientation 0/90/180/270° ou **automatique** (sens de lecture du texte de la page), pages pivotées gérées.
- L'étape **Annexio** reprend le tampon « Annexe X Folio n/N » existant (modèle, folio, total, taille, pages, positions rapides). L'export cumule les deux tampons dans un seul PDF.
- Code de dessin isolé dans `stamps.js`, avec tests (`node tests/stamps.test.js`).
- Hypothèses par défaut (à confirmer) : plusieurs tranches cochées → « 1, 2 » (ou « 1-4 » si consécutives) ; le cycle n'apparaît dans le cartouche que si la case est cochée ; clic droit ou Entrée valident ; un folio par page foliotée (les pages passées ne consomment pas de numéro). Non repris pour l'instant : tampons personnalisés. La version Rust n'est pas encore modifiée.

## 1.1.17
- Application Rust : mise à jour automatique. Au démarrage, Annexio vérifie en arrière-plan s'il existe une release plus récente ; un bandeau propose « Mettre à jour » (ou « Plus tard »). Le fichier est téléchargé, contrôlé (taille + empreinte SHA-256 fournie par GitHub), puis remplace l'exécutable (l'ancien devient `.old`, supprimé au lancement suivant). Bouton « Redémarrer maintenant ». Désactivable dans Paramètres → Application, avec bouton « Rechercher une mise à jour ». Disponible à partir de cette version : les versions précédentes doivent être remplacées à la main une fois.

## 1.1.16
- Le logiciel s'appelle désormais **Annexio** (web et Rust) : titre, fenêtre, exécutable `annexio-<système>`, bibliothèque, métadonnées de l'exe. Les réglages de l'ancien dossier `AnnexePDF` sont repris automatiquement. L'adresse du dépôt et du site web ne changent pas.

## 1.1.15
- Application Rust : thème Système / Clair / Sombre et taille de l'interface réglable (80–200 %, Ctrl + / Ctrl − aussi), mémorisés.

## 1.1.14
- Application Rust : zoom de l'aperçu (boutons, Ctrl+molette, « Page entière » / « Largeur »), colonne de miniatures (pastille rouge = page tamponnée), réglages et fichiers récents mémorisés, annuler / rétablir (Ctrl+Z / Ctrl+Y), messages d'erreur plus clairs, refus d'écraser le fichier d'origine.

## 1.1.13
- Application Rust : barre du bas toujours visible (« Générer le PDF… », état, boutons « Ouvrir le PDF » / « Ouvrir le dossier » après génération), raccourcis (Ctrl+O, Ctrl+S, Ctrl+W, Échap, Début/Fin), positions rapides (coins, centre, marge), flèches pour ajuster le tampon (Maj : ×10), info-bulles, modèles de texte, boutons Toutes / Paires / Impaires / Page courante. Les flèches ↑ ↓ déplacent désormais le tampon (pages : molette, Page préc./suiv.).

## 1.1.12
- Application Rust : suppression de tout lien avec GitHub (lien du dépôt et système de mise à jour intégré, qui interrogeait GitHub). L'application ne fait plus aucune requête réseau.

## 1.1.11
- Nouveau logo (icône de l'exe Windows, de la fenêtre Rust, favicon et en-tête de l'app web).

## 1.1.10
- Application Rust : la largeur du panneau de gauche se règle en glissant sa bordure (le curseur devient ↔).

## 1.1.9
- Application Rust : la molette de la souris (ou ↑ ↓ / Page préc. / Page suiv.) fait défiler les pages dans l'aperçu.

## 1.1.8
- Mise à jour intégrée à l'application : bouton « Rechercher une mise à jour » (manuel, aucun appel réseau au démarrage). Télécharge le fichier de la dernière release GitHub pour votre système, vérifie sa taille, remplace l'exécutable et propose de redémarrer.
- Barre d'onglets en haut de l'application : « Fichier » et « Paramètres ».
- Version Rust : plus de version en ligne de commande (application graphique uniquement) ; la release publie `pdf-annexe-<système>`.

## 1.1.7
- Interface graphique complète (Rust, egui) : ouverture/glisser-déposer d'un PDF, aperçu, rectangle rouge déplaçable, réglages, génération. Les releases contiennent l'application (`pdf-annexe-<système>`) et la ligne de commande (`pdf-annexe-cli-<système>`).

## 1.1.6
- Workflow de release : accepte les tags `v*` et `V*`, et peut être lancé à la main sur un tag existant.

## 1.1.5
- Workflow GitHub Actions : à chaque tag `vX.Y.Z`, compile `pdf-annexe` (Windows .exe, Linux, macOS) et publie une release.

## 1.1.4
- Ajout d'une version Rust (`rust/`) : bibliothèque, CLI et liaison WebAssembly.

## 1.1.3
- README : retrait du lien « Code source sur GitHub ».

## 1.1.2
- Bouton « Ouvrir le dépôt GitHub » bien visible dans le panneau de l'app.
- Correction : la page blanche n'apparaît plus avant le chargement d'un PDF.

## 1.1.1
- Ajout d'un lien vers le dépôt GitHub (app et README).

## 1.1.0
- Version initiale numérotée : tampon rouge « Annexe X Folio n/N », 100 % local.
