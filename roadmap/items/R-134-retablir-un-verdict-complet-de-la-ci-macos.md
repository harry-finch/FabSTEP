---
id: R-134
titre: "Rétablir un verdict complet de la CI macOS"
resume: "Découper les contrôles en quatre jobs et exécuter les suites du moteur en parallèle, sans retirer de test. La CI dépasse son délai de 45 minutes depuis le 17 novembre."
statut: a-tester
jalon: audit
cree: 2026-12-24
maj: 2026-12-24
livree:
---
## But

La CI macOS n’a plus rendu de verdict positif depuis le 17 novembre 2026. La suite est devenue plus longue que le délai de 45 minutes et le job est coupé pendant les tests du workspace. Clippy, l’interface, le bureau et le helper ne sont donc plus contrôlés à distance. Chaque envoi doit de nouveau recevoir un verdict complet.

## Inclus

- Quatre sections dans `scripts/check.sh` (`qualite`, `moteur`, `bureau`, `gros-stl`). Sans argument, le script exécute tout, comme avant.
- Un job de CI par section, avec un résultat lisible séparément.
- Les suites Rust du workspace exécutées plusieurs à la fois, à partir de la liste donnée par Cargo.
- Un profil de test optimisé qui garde les assertions et les contrôles de débordement.
- Pas de nouvelle exécution pour une étiquette dont le commit est déjà contrôlé par sa branche.
- L’option `--unit` corrigée dans les deux README (`mm` ou `inch`).

## Hors périmètre

Suppression ou allègement de tests, changement du moteur géométrique, hausse du délai de 45 minutes, workflows de distribution Windows et Linux, ajout du corpus public R-122 à la CI.

## Dépendances

Aucune pour le développement. La mesure sur les machines de GitHub demande l’envoi de la branche, décidé par l’utilisateur.

## Critères d'acceptation

- `sh scripts/check.sh` exécute tous les contrôles présents avant le changement.
- Le nombre de tests du workspace exécutés est identique avec le lanceur parallèle et avec `cargo test --workspace`.
- Une suite en échec ou interrompue fait échouer la section et affiche son journal.
- Sur GitHub, les quatre jobs se terminent avant 45 minutes avec un résultat vert.

## Vérifications de l'utilisateur

- Envoyer la branche sur GitHub et vérifier que les quatre jobs « Check macOS » sont verts.
