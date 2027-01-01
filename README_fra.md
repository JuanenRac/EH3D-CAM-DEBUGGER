<!-- =============================================================================
EH3D-CAM-DEBUGGER
Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
GPL-3.0-or-later - see LICENSE
============================================================================= -->

<p align="center">
  <img src="images/EH3D_BANNER.svg" alt="EH3D-CAM-DEBUGGER banner" width="100%">
</p>

# <img src="images/brand/icon-64.png" alt="" width="40" height="40" align="absmiddle"> EH3D-CAM-DEBUGGER
<p align="center"><a href="README.md">🇺🇸 English</a> | <a href="README_spa.md">🇪🇸 Español</a> | 🇫🇷 <b>Français</b> | <a href="README_ita.md">🇮🇹 Italiano</a> | <a href="README_deu.md">🇩🇪 Deutsch</a> | <a href="README_zho.md">🇨🇳 中文</a> | <a href="README_jpn.md">🇯🇵 日本語</a> | <a href="README_por.md">🇵🇹 Português</a></p>

### Le dernier regard sur un programme G-code avant qu'il n'atteigne une machine : temps et alertes

<p align="center">
  <img src="https://img.shields.io/badge/License-GPL%203.0--or--later-blue.svg" alt="GPL 3.0 or later">
  <img src="https://img.shields.io/badge/Stack-Rust-DEA584.svg" alt="Rust">
  <img src="https://img.shields.io/badge/Languages-8-00E5FF.svg" alt="Languages">
  <img src="https://img.shields.io/badge/Version-0.2.1-0f6cbd.svg" alt="Version">
  <img src="https://img.shields.io/badge/Maturity-functional-4CAF50.svg" alt="Maturity">
</p>

---

**Vérification d'honnêteté - ce qui fonctionne aujourd'hui :** une bibliothèque Rust et un programme en ligne de commande (`eh3d-camdebug`) avec 298 tests exécutés sur un ordinateur : calcule le temps d'un programme G-code et trouve les mouvements rapides dans la matière, les mouvements hors de la table, les coupes broche arrêtée et les têtes au-dessus de pinces. Il a une fenêtre (compilée avec `--features gui`) qui ouvre un programme G-code, dessine son trajet en 2D, parcourt les mouvements pas à pas avec un tableau des lignes et montre les alertes et avertissements, mais la fenêtre n'a pas encore été vue sur un écran ; n'a pas été essayé sur une machine et n'a pas été vérifié sur une collection de fichiers réels.

---

> **État de sécurité :** ce programme ne commande aucune machine et n'est pas un système de sécurité. Ce qu'il produit doit être vérifié par une personne avant tout essai sur une machine ; rien ici n'a fonctionné sur du matériel réel.


## 📋 En un coup d'œil

| | |
|---|---|
| Version | `0.2.1` |
| Maturité | Fonctionnel |
| Tests | 298 |
| Pile technique | Rust |
| Sur du matériel réel | Non essayé : rien ici n'a fonctionné sur une machine |

**Aller à  :** [Présentation](#-présentation) · [Architecture](#-architecture) · [Démarrage rapide](#-démarrage-rapide) · [Tests](#-tests) · [Structure](#-structure-du-dépôt) · [Liés](#-projets-liés)

## 🚦 État du projet

Chaque ligne est une partie de ce dépôt et le feu dit où elle en est aujourd'hui. Elle est écrite d'après ce que le dépôt peut montrer (tests, compilations, exécutions), pas d'après ce qui est prévu.

🟢 Fait et vérifié · 🟡 Fonctionne, avec des limites connues · 🟠 À moitié fait ou pas encore vérifié · 🔴 Pas fait ou ne fonctionne pas

| Domaine | État | Ce que cela veut dire ici |
|---|---|---|
| Cœur | 🟡 | calcule le temps d'un programme G-code et trouve les mouvements rapides dans la matière, les mouvements hors de la table, les coupes broche arrêtée et les têtes au-dessus de pinces ; testé sur un ordinateur avec des entrées normales et abîmées, pas avec une collection de fichiers réels. |
| Ligne de commande | 🟡 | `eh3d-camdebug` exécute les mêmes fonctions que la bibliothèque et affiche le résultat ; chaque erreur revient sous forme de message et de code de sortie non nul. |
| Tests | 🟡 | 298 tests passent (`cargo test`), avec des cas normaux, des cas limites et des entrées abîmées. Elles incluent une simulation à graine fixe de une machine qui exécute le programme et que l'on confronte au débogueur, avec pannes injectées et reprise. |
| Sécurité | 🟡 | Rust sûr et simple (`forbid(unsafe_code)`) : rien ne panique sur les fichiers reçus et une mauvaise valeur est une erreur avec sa raison ; pas de revue indépendante. |
| Fenêtre | 🟠 | Écrite (egui, `--features gui`) : ouvrir ou déposer un programme, voir son trajet en 2D, parcourir les mouvements pas à pas ou les lire, un tableau des mouvements, les alertes et avertissements, les réglages de la machine et les limites, le diamètre de la fraise et les brides d'un projet ; sa logique est testée, mais elle n'a pas encore été vue sur un écran. |
| Matériel réel | 🔴 | Non essayé : rien ici n'a été exécuté sur une machine. |
| Documentation | 🟡 | README en huit langues, le journal des modifications et les deux images dessinées depuis `docs/`. |

## 🎯 Présentation

* **Le temps** (`src/timeline.rs`) : chaque mouvement est un trapèze de vitesse de l'arrêt à l'arrêt avec l'accélération et la vitesse rapide de la machine ; les arcs sont mesurés le long de l'arc, une coupe sans avance en utilise une par défaut et le total se partage en coupe et rapide. C'est une borne supérieure : un vrai contrôleur ne s'arrête pas entre les mouvements. Les attentes de `G4` (`P` en secondes, en millisecondes dans Marlin avec `S` en secondes) ne sont pas des déplacements et sont ajoutées à part.
* **L'enlèvement de matière** (`src/removal.rs`) : le brut est une grille de cellules qui gardent chacune la hauteur de la matière restante, et chaque mouvement de coupe du programme la taille avec la forme plate, sphérique ou en V de la fraise (un modèle de deux dimensions et demie : pas de contre-dépouille ni de queue). Le résultat est comparé à une pièce sur la même grille et dit ce qui reste à couper et ce qui a été coupé trop profond. La grille, les points des trajets et le travail sont bornés, et un programme qui en demande plus est refusé. Il n'a pas encore de vue 3D (la fenêtre ne le montre pas) et n'a pas été comparé à une coupe réelle. La commande `removal` le calcule pour une pièce plane, et les brides d'un travail peuvent être gardées dans un projet (`src/job.rs`, `src/eh3dfile.rs`).
* **Les alertes** (`src/checks.rs`) : un mouvement rapide (G0) dans la matière ou de côté sous la surface, un mouvement hors de la table, un Z sous le plus bas de la machine et une tête qui passe au-dessus d'une pince sous sa hauteur sont des alertes (code de sortie 1) ; une coupe broche arrêtée, une coupe sans avance et une avance au-dessus d'une limite sont des avertissements. Un déplacement droit est testé exactement contre chaque bride, de sorte qu'une bride plus fine que n'importe quel pas est quand même trouvée. Un programme sans déplacement ne donne rien à vérifier : ce n'est pas `no findings` mais un avertissement indiquant que la vérification est non concluante (code de sortie 3 ; 1 avec `--strict`). `inconclusive_exit_zero = yes` dans le fichier de `--config` termine une telle vérification avec 0, et la sortie le dit toujours. Une coupe avec `M3` ou `M4` actif et la vitesse écrite à 0 (`S0`) est aussi une alerte ; si aucun `S` n'a encore été donné, c'est un avertissement, car GRBL laisse alors la broche arrêtée.
* **Broche ou laser laissé allumé :** un programme qui se termine ainsi, sans `M5`, `M2` ni `M30`, est un avertissement (une alerte avec `--laser`) ; avec `--laser`, une attente (`G4`) ou une pause (`M0`, `M1`) à puissance constante (`M3`) est une alerte.
* **Ce que le lecteur n'a pas compris** (compensation de rayon, cycles fixes, une ligne abîmée) apparaît comme une alerte avec sa ligne, si bien qu'un programme mal lu n'est jamais déclaré propre.
* **Arcs, `--strict` et codes qui déplacent l'origine :** les limites de la table et les brides sont testées le long de l'arc d'un G2 ou G3, pas le long de sa corde ; `--strict` transforme chaque avertissement en alerte (code de sortie 1), pour un flux qui utilise le code de sortie comme barrière avant la machine ; un programme avec G92, G92.1, G92.2, G53, G28, G30 ou G10 est signalé au lieu de passer pour propre, de même qu'un programme qui sélectionne une autre origine pièce (G55 à G59), ce qui est une alerte quand il y a une table, une bride ou un brut auquel le comparer.
* **Lecture et avis par code :** le programme est lu depuis ses octets (`--max-bytes N` refuse un fichier au-dessus de la limite, 256 MiB par défaut ; le texte non UTF-8 est lu comme du Latin-1 et signalé avec le code `input-not-utf8`) ; chaque constat du lecteur montre son code stable, et `--ignore CODE[,CODE]` omet les avis de ces codes. Ce qu'un contrôleur lirait autrement ne passe pas pour propre : `realtime-character` (un commentaire avec un caractère que GRBL exécute aussitôt), `feed-mode-unsupported` (`G93`, `G95`) et `word-repeated` (un mot écrit deux fois ou deux codes du même groupe). Un programme pour une imprimante Marlin lu avec le dialecte GRBL par défaut (un mot `E` ou un code de température) nomme `--dialect marlin` dans son premier constat à ce sujet. Sans dialecte choisi, un programme destiné à coup sûr à une imprimante 3D (un code de température avec sa valeur et un mouvement avec un mot `E`, et aucun `M3`, `M4` ni `M6`) est lu comme Marlin et cela est dit, dans la sortie et dans la fenêtre ; `--dialect grbl` ou le choix de la fenêtre l'emportent toujours, et dans le doute il est lu comme GRBL.

## 🧩 Rôle dans EH3D

EH3D-CAM-DEBUGGER est un programme de l'EH3D Fabrication Suite. Il fonctionne comme bibliothèque et ligne de commande et, compilé avec `--features gui`, comme fenêtre avec l'aspect commun aux autres programmes de la suite. Il lit et écrit des fichiers simples et peut donc s'utiliser seul ou entre les autres programmes.

## 🏛️ Architecture

<p align="center">
  <img src="images/architecture.svg" alt="Architecture de EH3D-CAM-DEBUGGER : qui l'utilise, ce qu'il contient et de quoi il dépend" width="100%">
</p>


Comment les parties de ce dépôt s'articulent : qui l'utilise, ce qu'il contient et de quoi il dépend. L'image est dessinée depuis `docs/architecture.json` et vérifiée avec le code.

## 🖼️ Captures d'écran

<p align="center">
  <img src="images/screens/cam-debugger-01-window.png" alt="La fenêtre avec le programme d'exemple" width="100%">
</p>

<p align="center"><em>La fenêtre avec le programme d'exemple : le trajet des mouvements coloré par type, l'alerte marquée sur le trajet, l'étape et la liste des mouvements à droite, et les constats à gauche.</em></p>

## ✨ Fonctionnalités

* **Une bibliothèque et une ligne de commande :** chaque commande de `eh3d-camdebug` est une fonction de la bibliothèque ; un autre programme de la suite peut l'appeler sans lancer de processus.
* **Tests avec entrées abîmées :** les tests fournissent aussi des fichiers vides, du bruit, des nombres énormes et des fichiers coupés, et aucun ne doit paniquer.
* **Sans deviner :** une valeur absurde est une erreur qui dit laquelle et pourquoi, jamais un résultat qui n'en a que l'air.
* **Pas de code unsafe :** `#![forbid(unsafe_code)]` dans la bibliothèque et le programme.
* **Une avance manquante est signalée une fois, et le mode laser est lu :** chaque déplacement sans avance donne un seul constat (`--ignore feed-missing` le fait taire), et `--laser` lit `M3` ou `M4` avec `S0` comme un laser éteint.
* **Une limite d'avance de plongée, la fin du programme, un résumé et `--json` :** `--max-plunge MM_MIN` signale une plongée (un mouvement de coupe qui descend au moins autant qu'il avance) plus rapide que la limite, `--end-z Z` signale que le programme se termine avec l'outil sous Z (sur son dernier mouvement) et `--require-end` signale qu'il ne se termine pas par `M2` ou `M30` ; rien de cela n'est vérifié sans être demandé. `check` affiche aussi l'étendue de tout ce qui a bougé, le nombre de déplacements rapides, de coupes droites et d'arcs, les outils que le programme sélectionne et la plage de ses avances de coupe, et `check --json` affiche tout cela, les temps et chaque constat sous la forme d'un seul objet JSON pour d'autres programmes, avec le même code de sortie. La fenêtre prend aussi ces trois limites. `check` avertit en outre d'un déplacement avant `G20`/`G21` ou `G90`/`G91`, d'un rapide latéral à la hauteur de la surface ou sous `--safe-z Z`, et de `M6` dans un programme lu comme GRBL ; un déplacement au-dessus de `--max-z Z` et l'appel d'un sous-programme (`M98`) sont des alertes. `removal --through MM` indique jusqu'où une coupe peut descendre sous le brut, et avec `--ignore` le nombre d'avis omis est indiqué. Testé uniquement sur un ordinateur.
* **Le diamètre de la fraise, pour les brides :** `--tool-diameter MM` (0 par défaut, de 0 à 1000) élargit chaque bride du rayon de la fraise de tous les côtés avant d'y comparer un mouvement, de sorte qu'une fraise qui frôle une bride à côté de son axe est trouvée ; avec 0 seul l'axe de l'outil est testé, comme avant. Les coins sont élargis aussi, donc une fraise qui passe un coin un peu plus loin que son rayon peut être signalée. La fenêtre l'a comme réglage, dessine la zone élargie autour de chaque bride, et un projet `.eh3d` ouvert ou déposé sur elle ajoute les brides qu'il garde. Testé sur un ordinateur seulement.
* **Collisions avec les brides, et rapport d'un enlèvement :** chaque bride touchée par un mouvement est signalée, pas seulement la première (au plus 8 par mouvement). `removal` teste les brides de `--clamp` et `--project` avec la fraise de `--tool` (ou `--tool-diameter`) : chaque mouvement qui en touche une est listé, comme coupe ou comme rapide, et le code de sortie est 1 ; `removal --json` imprime la matière, la comparaison et les collisions en un objet JSON, `--strict` fait de la matière restante une alerte et `--to-server` garde le rapport. Testé sur un ordinateur seulement.
* **Cycles de perçage, compensation de rayon et longueurs d'outil, quand le contrôleur les a :** rien de cela n'est actif si vous ne le dites pas, car GRBL n'a aucun des trois ; sans les options ces lignes sortent en alertes, comme avant. `--cycles` suit `G81`, `G82` et `G83` comme les déplacements qu'ils représentent (`G73` et `G84` à `G89` restent signalés ; la temporisation de `G82` n'est pas dans le temps). La seule exception : avec `--dialect planetcnc`, ou ce dialecte choisi dans la fenêtre, ces cycles sont toujours suivis et `--cycles` est inutile. `--cutter D,DIAMETER` suit `G41` et `G42` comme la trajectoire du centre de la fraise ; une compensation qui ne peut pas être suivie en entier est une alerte, et `steps` et `removal` s'arrêtent au lieu d'utiliser la trajectoire programmée (les cycles ne sont pas suivis dans un tel programme). `--tool-length H,MM` est la table de `G43` : un `G43` sans `H`, avec un outil absent de la table, ou un `G44` est une alerte, la longueur d'un autre outil que celui chargé est un avertissement, un déplacement en Z après un changement d'outil sans `G43` est une alerte, de même qu'une coupe plus profonde que la longueur de l'outil. La fenêtre a les trois comme réglages. Testé sur un ordinateur seulement.

## 🔒 Sécurité et protection

| Menace | Défense |
|---|---|
| Un fichier abîmé, coupé ou vide | pas de panique : les tests coupent une entrée valide à chaque position et fournissent du bruit |
| Un nombre absurde (négatif, non fini, démesuré) | refusé avec une erreur qui nomme la valeur ; rien n'est arrondi en quelque chose de plausible |
| Usage non sûr de la mémoire | Rust sûr et simple avec `forbid(unsafe_code)` |

**Ce qui n'est pas défendu :** un résultat produit sans erreur n'est pas un résultat vérifié. Rien ici ne connaît les limites d'une machine et le programme n'a pas eu de revue indépendante. Signalez une vulnérabilité en privé (voir [SECURITY.md](SECURITY.md)).

## 🔌 Interfaces

La bibliothèque est `eh3d_cam_debugger` (`use eh3d_cam_debugger::...`) ; la ligne de commande est `eh3d-camdebug`. Les commandes sont celles-ci ; chacune affiche son résultat sur la sortie standard et signale une erreur sur la sortie d'erreur avec un code de sortie non nul. Rien ne passe par le réseau sauf si le mode serveur est demandé (voir Configuration).

```text
eh3d-camdebug check FILE.nc [options]     the time, the findings; exit code 1 when there is an alert, 3 when there are only warnings (a program with no move is one: nothing was checked), 2 for a wrong option
eh3d-camdebug steps FILE.nc [options]     every move with its line, length and time
eh3d-camdebug removal FILE.nc --stock X0,Y0,WIDTH,DEPTH,TOP,BOTTOM --tool DIAMETER [options]   the material the program removes, as a heightfield; with --part-z, what is left to cut and what was cut too deep
eh3d-camdebug clamps PROJECT.eh3d [--save FILE.txt]   the clamps the project keeps for the job, or with --save the ones of that file kept in the project
eh3d-camdebug server [status] [--config FILE]   the link to the EH3D server and what it answers
eh3d-camdebug [gui] [FILE.nc]             the window (a build with --features gui); with no arguments it opens
eh3d-camdebug gui [FILE...] --shot OUT.png [--size WxH] [--theme forge|dark|light] [--wait N] [--lang CODE] [--replace]   a picture of the window
options: --accel MM_S2 (500)  --rapid MM_MIN (3000)  --feed MM_MIN (300)  --dialect grbl|marlin|planetcnc  --table WIDTH,DEPTH  --surface Z (0)  --min-z Z  --max-feed MM_MIN  --max-plunge MM_MIN  --end-z Z  --safe-z Z  --max-z Z
         --laser  --clamp X0,Y0,X1,Y1,HEIGHT  --project PROJECT.eh3d  --strict  --ignore CODE[,CODE]  --max-bytes N  --require-end  --tool-diameter MM  --json  --config FILE  --to-server
         --cycles  --cutter D,DIAMETER  --tool-length H,MM
removal: --cell MM (0.5)  --shape flat|ball|vee:ANGLE (flat)  --rapids  --part-z Z  --tolerance MM (0.01)  --through MM (0)  --clamp  --project  --tool-diameter MM  --json  --strict
```

## ⚙️ Configuration

Ce que la personne choisit est donné en arguments de la ligne de commande (voir Interfaces) ; le seul fichier de réglages est celui de `--config FILE` (la liaison avec le serveur et `inconclusive_exit_zero`) et chaque valeur par défaut est écrite dans l'aide de la commande (`eh3d-camdebug help`). Les limites fixes sont des constantes nommées dans le code, couvertes par des tests.

**Mode serveur.** `check --to-server` conserve sur le serveur EH3D, comme artefact, le rapport JSON du contrôle (les constats, le temps et les comptes), que le texte ou le JSON soit affiché, et `steps --to-server` conserve la liste des mouvements, pour que les autres programmes de la suite les trouvent là. La liaison est le client unique de la suite (`eh3d-serverclient` d'EH3D-COMMON) et ses clés se trouvent dans le fichier de réglages : `server_address` (`host:port` ; vide signifie désactivé), `server_token` (en écriture seule, jamais affiché), `server_machine`, `server_timeout_s` (1 à 120, 15 par défaut), `server_retries` (0 à 5, 2 par défaut), `server_mdns` (`off` par défaut) et `server_max_answer_mib` (1 à 256, 8 par défaut). Les refus du serveur sont expliqués par leur code dans la langue du système. `eh3d-camdebug server status --config FILE` affiche les réglages (le jeton sous la forme `***`) et la réponse du serveur. Rien n'est envoyé sans adresse et le travail local ne dépend jamais du serveur.

## 🚀 Démarrage rapide

Il faut une chaîne d'outils Rust stable (1.88 ou plus récente).

```bash
cargo build --release
cargo test
cargo run --release -- check examples/sample.nc --table 100,80 --clamp 20,-5,30,5,6
cargo run --release --features gui   # the window
cargo run --release --features gui -- --shot screen.png examples/sample.nc   # a picture of the window
```

Pour prendre une capture de la fenêtre sans l'ouvrir à la main, lancez-la avec `--shot FICHIER.png` (aussi `--size WxH`, `--theme forge|dark|light`, `--wait N`, `--lang CODE`, `--open FILE`, `--replace`) : elle s'ouvre à cette taille, enregistre le PNG, ne garde aucun réglage et se ferme toute seule (code de sortie 0 si le fichier a été écrit, 1 sinon, 2 si les arguments sont erronés).

## 🧪 Tests

La suite compte 298 tests (`cargo test`, exécutés sous Windows et Linux dans le CI). Ils vérifient les cas normaux, les cas limites et les entrées abîmées : fichiers vides, bruit et fichiers coupés ne font jamais paniquer. Le CI exécute aussi `cargo fmt --check`, `cargo clippy` avec les avertissements comme erreurs et `python -I tools/ci_validate.py`.

## 🏗️ Compilation et publication

La version se trouve dans `Cargo.toml` et `eh3d.project.json` ; chaque version a son entrée dans [CHANGELOG.md](CHANGELOG.md). `build.bat` / `build.sh` compilent le programme, `test.bat` / `test.sh` lancent les tests et `run.bat` / `run.sh` l'exécutent avec un exemple. Les versions sont publiées sur GitHub.

**Téléchargements :** Avec chaque version de ce dépôt sont publiés des programmes prêts à l'emploi pour chaque système : Windows (64 et 32 bits) et Linux (64 bits). Chaque paquet, `cam-debugger-<version>-<système>.zip` ou `.tar.gz`, contient le programme, la licence, ce README, le journal des modifications, l'icône et les fichiers d'exemple, et vient avec son fichier `.sha256` ; la version liste aussi tous les fichiers avec leur SHA-256 dans `eh3d-release.json`. Chaque version a aussi un fichier `SHA256SUMS` avec le SHA-256 de tous ses fichiers (`sha256sum -c --ignore-missing SHA256SUMS`) ; les versions publiées avant l'ajout de ce fichier ne l'ont pas.

**Signés et vérifiables :** les paquets d'une version sont signés avec la clé de publication d'EH3D, et le fichier `.sig` de chaque paquet est publié à côté (une signature OpenSSH, espace de noms `eh3d-release`). Vérifiez un téléchargement avant de l'exécuter : comparez son SHA-256 (`sha256sum -c cam-debugger-<version>-<système>.tar.gz.sha256`, ou `Get-FileHash` sous Windows) et vérifiez la signature avec `ssh-keygen -Y verify -f allowed_signers -I eh3d-release -n eh3d-release -s <paquet>.sig < <paquet>`, où `allowed_signers` contient la ligne `eh3d-release <type de clé> <clé publique des versions d'EH3D>`.

## 📂 Structure du dépôt

<p align="center">
  <img src="images/repository-structure.svg" alt="Structure du dépôt EH3D-CAM-DEBUGGER" width="100%">
</p>

<details>
<summary>Version texte de l'arborescence</summary>

```text
EH3D-CAM-DEBUGGER/
├── src/
│   ├── checks.rs                                une partie de la logique
│   ├── eh3dfile.rs                              les brides d'un travail gardées dans un projet de la suite
│   ├── lib.rs                                   la bibliothèque : ce que chaque commande utilise
│   ├── main.rs                                  la ligne de commande
│   ├── removal.rs                               l'enlèvement de matière en champ de hauteurs, comparé à une pièce
│   ├── timeline.rs                              une partie de la logique
│   ├── gui.rs                                   la fenêtre (egui, avec la fonctionnalité gui) : dessine l'état et transmet ce que fait la personne
│   ├── job.rs                                   l'enlèvement de matière comme commande
│   ├── lang.rs                                  les mots de la fenêtre dans les huit langues
│   ├── shot.rs                                  le mode capture de la fenêtre (--shot) : ses arguments, lus et vérifiés sans écran
│   ├── window.rs                                l'état de la fenêtre sans écran : programme, réglages, mouvements et étapes
│   ├── words.rs                                 les constats dans les huit langues
│   └── server.rs                                le mode serveur : le résultat du programme conservé sur le serveur EH3D comme artefact
├── tests/
│   ├── debugger.rs                              tests de la bibliothèque et de la ligne de commande
│   ├── reading.rs                               tests de lecture des fichiers : la limite de taille, le texte non UTF-8, les avis par code
│   ├── readme.rs                                tests qui exécutent ce que promettent le README et les scripts run
│   ├── window_cli.rs                            tests qu'une compilation sans la fonctionnalité gui reste une ligne de commande
│   ├── reqs.rs                                  tests du registre des exigences
│   ├── behaviour.rs                             tests du débogueur au bord exact de chaque règle : constats, arcs, temps
│   ├── machine_twin.rs                          tests contre un jumeau de la machine qui exécute le programme comme un contrôleur
│   ├── more.rs                                  autres tests : les temps des mouvements, la machine refusée et les arcs
│   ├── program_checks.rs                        tests de l'avance de plongée, de la fin d'un programme, du résumé et de `check --json`
│   └── removal_job.rs                           tests de `removal` et des brides gardées dans un projet `.eh3d`
├── examples/
│   └── sample.nc                                un exemple pour essayer le programme
├── docs/
│   ├── architecture.json                        données de l'image d'Architecture
│   ├── NOT_YET.md                               de bonnes idées hors de cette version, avec pourquoi et quand
│   ├── REQUIREMENTS.md                          le registre des exigences : état, preuve et test de chacune
│   ├── SCOPE.md                                 à quoi il sert, ce qu'il ne fera pas et ce qu'il ne décide jamais
│   ├── STATUS.md                                ce qui existe, ce qui manque et ce qui reste ouvert
│   ├── THREAT_MODEL.md                          le modèle de menaces : ce qui est protégé, ce dont on se méfie
│   ├── structure.json                           données de l'image de Structure
│   └── THIRD_PARTY_NOTICES                      les mentions des tiers : les crates avec lesquelles le programme est construit et leurs licences
├── tools/                                       contrôle de la CI et du README et outils d'images
├── images/                                      bannière et images d'Architecture et de Structure du dépôt
├── .github/                                     workflows de CI et de publication, modèles d'issues et de pull requests
├── eh3d.project.json                            manifeste : version, rôle, maturité et commande de compilation
├── Cargo.toml Cargo.lock                        le workspace et ses dépendances verrouillées
├── rust-toolchain.toml                          la toolchain Rust épinglée
├── CHANGELOG.md                                 ce qui a changé dans chaque version
├── AGENTS.md                                    les règles pour qui modifie le dépôt
├── SECURITY.md SUPPORT.md                       signaler une vulnérabilité et poser des questions
└── CONTRIBUTING.md CODE_OF_CONDUCT.md LICENSE   contribuer, code de conduite et licence
```

</details>

## 🗺️ Feuille de route et limites connues

**Limites connues aujourd'hui**

* La fenêtre n'a pas encore été vue sur un écran ; elle montre le trajet vu de dessus (pas de vue 3D). La fenêtre dit les constats dans sa langue ; la ligne de commande et le rapport les gardent en anglais.
* Il n'a été essayé ni sur une machine ni avec une collection de fichiers réels, et n'a pas eu de revue indépendante.
* Il n'y a pas encore de simulation 3D (l'enlèvement de matière est une carte de hauteurs, sans vue), et les pinces sont des boîtes décrites à la main.

**Ensuite**

* Simuler l'enlèvement de matière en 3D et comparer le résultat à la pièce, avec la fenêtre de la suite.
* Voir la fenêtre sur un écran et la terminer.
* L'essayer avec des fichiers réels et avec les autres programmes de la suite.

## 🌍 Langues

Le README et les textes existent en anglais, espagnol, français, italien, allemand, chinois, japonais et portugais européen.

## 🔗 Projets liés

* [EH3D-CORE-LIBS](https://github.com/JuanenRac/EH3D-CORE-LIBS): les lecteurs de Gerber, Excellon et G-code
* [EH3D-ISOCAM](https://github.com/JuanenRac/EH3D-ISOCAM): le fraisage d'isolation du cuivre
* [EH3D-ROUTEPRO](https://github.com/JuanenRac/EH3D-ROUTEPRO): le programme de fraisage de contour
* [EH3D-AUTOLEVEL](https://github.com/JuanenRac/EH3D-AUTOLEVEL): la carte de hauteurs et la correction du G-code
* [EH3D-PHOENIX-CNC](https://github.com/JuanenRac/EH3D-PHOENIX-CNC): le programme de commande de machine

## 📚 Documentation

* [Journal des modifications](CHANGELOG.md)
* [Périmètre](docs/SCOPE.md): à quoi sert le programme, ce qu'il ne fera pas et ce qu'il ne décide jamais.
* [Exigences](docs/REQUIREMENTS.md): le registre des capacités, l'état de chacune et le test qui la montre.
* [État](docs/STATUS.md): ce qui existe, ce qui manque et ce qui reste ouvert.
* [Modèle de menaces](docs/THREAT_MODEL.md) : ce que le programme protège, ce dont il se méfie et ce qui reste ouvert.
* [Pas encore](docs/NOT_YET.md): de bonnes idées laissées de côté dans cette version.
* [Règles pour modifier le dépôt](AGENTS.md): les règles pour qui modifie le dépôt.
* [Données d'architecture et de structure](docs/architecture.json) : les données qui servent à dessiner les deux images.
* [Mentions des tiers](docs/THIRD_PARTY_NOTICES) : les crates avec lesquelles le programme est construit, leurs licences et leurs mentions de droit d'auteur.

## 🤝 Contribuer et communauté

* Avant une pull request, lancez `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` et `python -I tools/ci_validate.py` : tout doit passer. Voir [CONTRIBUTING.md](CONTRIBUTING.md) et le [code de conduite](CODE_OF_CONDUCT.md).
* Le README existe en huit langues : un changement de texte se fait dans les huit fichiers, et les deux images sont dessinées depuis `docs/architecture.json` et `docs/structure.json` par `tools/make_architecture.py` et `tools/make_structure.py`.
* Signalez une vulnérabilité en privé : [SECURITY.md](SECURITY.md). Questions, idées et rapports : electrohobby3d@gmail.com ([SUPPORT.md](SUPPORT.md)).

## 👤 AUTEUR

**JuanenRac (Electro Hobby 3D)** · electrohobby3d@gmail.com

## 📜 LICENCE

Logiciel : GPL-3.0-or-later. Voir [LICENSE](LICENSE). Les conceptions matérielles de la suite utilisent la CERN OHL-S.
