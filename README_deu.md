<!-- =============================================================================
EH3D-CAM-DEBUGGER
Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
GPL-3.0-or-later - see LICENSE
============================================================================= -->

<p align="center">
  <img src="images/EH3D_BANNER.svg" alt="EH3D-CAM-DEBUGGER banner" width="100%">
</p>

# <img src="images/brand/icon-64.png" alt="" width="40" height="40" align="absmiddle"> EH3D-CAM-DEBUGGER
<p align="center"><a href="README.md">🇺🇸 English</a> | <a href="README_spa.md">🇪🇸 Español</a> | <a href="README_fra.md">🇫🇷 Français</a> | <a href="README_ita.md">🇮🇹 Italiano</a> | 🇩🇪 <b>Deutsch</b> | <a href="README_zho.md">🇨🇳 中文</a> | <a href="README_jpn.md">🇯🇵 日本語</a> | <a href="README_por.md">🇵🇹 Português</a></p>

### Der letzte Blick auf ein G-Code-Programm, bevor es eine Maschine erreicht: Zeit und Warnungen

<p align="center">
  <img src="https://img.shields.io/badge/License-GPL%203.0--or--later-blue.svg" alt="GPL 3.0 or later">
  <img src="https://img.shields.io/badge/Stack-Rust-DEA584.svg" alt="Rust">
  <img src="https://img.shields.io/badge/Languages-8-00E5FF.svg" alt="Languages">
  <img src="https://img.shields.io/badge/Version-0.2.1-0f6cbd.svg" alt="Version">
  <img src="https://img.shields.io/badge/Maturity-functional-4CAF50.svg" alt="Maturity">
</p>

---

**Ehrlichkeitscheck - was heute wirklich läuft:** eine Rust-Bibliothek und ein Kommandozeilenprogramm (`eh3d-camdebug`) mit 298 Tests, die auf einem Computer laufen: berechnet die Zeit eines G-Code-Programms und findet Eilgänge ins Material, Bewegungen außerhalb des Tisches, Schnitte bei stehender Spindel und Köpfe über Spannern. Es hat ein Fenster (Build mit `--features gui`), das ein G-Code-Programm öffnet, seine Bahn in 2D zeichnet, die Bewegungen Schritt für Schritt mit einer Zeilentabelle durchgeht und die Alarme und Warnungen zeigt, aber das Fenster wurde noch nicht auf einem Bildschirm angesehen; wurde an keiner Maschine ausprobiert und nicht an einer Sammlung echter Dateien geprüft.

---

> **Sicherheitsstatus:** Dieses Programm steuert keine Maschine und ist kein Sicherheitssystem. Was es erzeugt, muss ein Mensch prüfen, bevor etwas an einer Maschine läuft; nichts davon lief auf echter Hardware.


## 📋 Auf einen Blick

| | |
|---|---|
| Version | `0.2.1` |
| Reifegrad | Funktionsfähig |
| Tests | 298 |
| Technologie-Stack | Rust |
| Auf echter Hardware | Nicht erprobt: nichts davon lief an einer Maschine |

**Springe zu:** [Überblick](#-überblick) · [Architektur](#-architektur) · [Schnellstart](#-schnellstart) · [Tests](#-tests) · [Struktur](#-struktur-des-repositorys) · [Verwandte](#-verwandte-projekte)

## 🚦 Projektstatus

Jede Zeile ist ein Teil dieses Repositorys, und die Ampel sagt, wie weit er heute ist. Sie beruht auf dem, was das Repository zeigen kann (Tests, Builds, Läufe), nicht auf dem, was geplant ist.

🟢 Fertig und überprüft · 🟡 Funktioniert, mit bekannten Grenzen · 🟠 Teilweise fertig oder noch nicht überprüft · 🔴 Nicht gemacht oder funktioniert nicht

| Bereich | Stand | Was das hier bedeutet |
|---|---|---|
| Kern | 🟡 | berechnet die Zeit eines G-Code-Programms und findet Eilgänge ins Material, Bewegungen außerhalb des Tisches, Schnitte bei stehender Spindel und Köpfe über Spannern; am Computer mit normalen und beschädigten Eingaben getestet, nicht mit einer Sammlung echter Dateien. |
| Kommandozeile | 🟡 | `eh3d-camdebug` führt dieselben Funktionen wie die Bibliothek aus und gibt das Ergebnis aus; jeder Fehler kommt als Meldung mit einem Exit-Code ungleich null zurück. |
| Tests | 🟡 | 298 Tests bestehen (`cargo test`), mit Normalfällen, Grenzfällen und beschädigten Eingaben. Dazu gehört eine Simulation mit festem Seed für eine Maschine, die das Programm ausführt und gegen den Debugger gehalten wird, mit eingespeisten Fehlern und Wiederherstellung. |
| Sicherheit | 🟡 | Reines sicheres Rust (`forbid(unsafe_code)`): nichts gerät bei den übergebenen Dateien in Panik und ein schlechter Wert ist ein Fehler mit Begründung; keine unabhängige Prüfung. |
| Fenster | 🟠 | Geschrieben (egui, `--features gui`): Programm öffnen oder hineinziehen, seine Bahn in 2D sehen, die Bewegungen Schritt für Schritt durchgehen oder abspielen, eine Bewegungstabelle, die Alarme und Warnungen, die Einstellungen der Maschine und die Grenzen, den Fräserdurchmesser und die Spannmittel eines Projekts; die Logik ist getestet, aber noch nicht auf einem Bildschirm angesehen. |
| Echte Hardware | 🔴 | Nicht erprobt: nichts davon wurde an einer Maschine ausgeführt. |
| Dokumentation | 🟡 | README in acht Sprachen, das Changelog und die zwei aus `docs/` gezeichneten Bilder. |

## 🎯 Überblick

* **Die Zeit** (`src/timeline.rs`): Jede Bewegung ist ein Geschwindigkeitstrapez von Ruhe zu Ruhe mit Beschleunigung und Eilganggeschwindigkeit der Maschine; Bögen werden entlang des Bogens gemessen, ein Schnitt ohne Vorschub nutzt einen Standardwert, und die Summe wird in Schnitt und Eilgang geteilt. Das ist eine Obergrenze: eine echte Steuerung hält zwischen Bewegungen nicht an. Die Wartezeiten von `G4` (`P` in Sekunden, in Marlin in Millisekunden mit `S` in Sekunden) sind keine Bewegungen und werden getrennt addiert.
* **Der Materialabtrag** (`src/removal.rs`): das Rohteil ist ein Raster aus Zellen, die je die Höhe des verbliebenen Materials halten, und jede Schneidbewegung des Programms schneidet es mit der flachen, kugeligen oder V-förmigen Form des Fräsers aus (ein Modell von zweieinhalb Dimensionen: keine Hinterschneidung und kein Schaft). Das Ergebnis wird mit einem Teil im selben Raster verglichen und sagt, was noch zu schneiden ist und was zu tief geschnitten wurde. Das Raster, die Punkte der Bahnen und die Arbeit sind begrenzt, und ein Programm, das mehr braucht, wird abgelehnt. Es hat noch keine 3D-Ansicht (das Fenster zeigt es nicht) und wurde nicht mit einem echten Schnitt verglichen. Der Befehl `removal` rechnet es für ein ebenes Teil aus, und die Spannmittel eines Auftrags lassen sich in einem Projekt ablegen (`src/job.rs`, `src/eh3dfile.rs`).
* **Die Alarme** (`src/checks.rs`): ein Eilgang ins Material oder seitlich unter der Oberfläche, eine Bewegung außerhalb des Tisches, ein Z unter dem tiefsten der Maschine und ein Kopf, der unter ihrer Höhe über einen Spanner fährt, sind Alarme (Exit-Code 1); ein Schnitt bei stehender Spindel, ein Schnitt ohne Vorschub und ein Vorschub über einem Limit sind Warnungen. Eine gerade Bewegung wird exakt gegen jede Spannpratze geprüft, sodass auch eine Pratze gefunden wird, die dünner ist als jede Schrittweite. Ein Programm ohne Bewegung gibt den Prüfungen nichts zu prüfen: Es heißt nicht `no findings`, sondern es kommt eine Warnung, dass die Prüfung nicht schlüssig ist (Exitcode 3; 1 mit `--strict`). `inconclusive_exit_zero = yes` in der Datei von `--config` beendet eine solche Prüfung mit 0, und die Ausgabe sagt es weiterhin. Ein Schnitt mit aktivem `M3` oder `M4` und der Drehzahl 0 (`S0`) ist ebenfalls ein Alarm; wurde noch kein `S` angegeben, ist es eine Warnung, denn in GRBL steht die Spindel dann.
* **Eingeschaltete Spindel oder Laser:** Ein Programm, das damit und ohne `M5`, `M2` oder `M30` endet, ist eine Warnung (mit `--laser` ein Alarm); mit `--laser` ist ein Warten (`G4`) oder eine Pause (`M0`, `M1`) bei konstanter Leistung (`M3`) ein Alarm.
* **Was der Leser nicht verstand** (Radiuskorrektur, Bohrzyklen, eine beschädigte Zeile), erscheint als Alarm mit seiner Zeile, sodass ein falsch gelesenes Programm nie als sauber gilt.
* **Bögen, `--strict` und die Codes, die den Nullpunkt verschieben:** Tischgrenzen und Spannpratzen werden entlang des Bogens eines G2 oder G3 geprüft, nicht entlang seiner Sehne; `--strict` macht jede Warnung zum Alarm (Exit-Code 1), für einen Ablauf, der den Exit-Code als Schranke vor der Maschine nutzt; ein Programm mit G92, G92.1, G92.2, G53, G28, G30 oder G10 wird gemeldet, statt als sauber durchzugehen, ebenso eines, das einen anderen Werkstücknullpunkt wählt (G55 bis G59); das ist ein Alarm, wenn es einen Tisch, eine Spannpratze oder ein Rohteil zum Vergleich gibt.
* **Lesen und Meldungen nach Code:** Das Programm wird aus seinen Bytes gelesen (`--max-bytes N` verweigert eine Datei über dem Limit, standardmäßig 256 MiB; Text ohne UTF-8 wird als Latin-1 gelesen und mit dem Code `input-not-utf8` gemeldet); jeder Befund des Lesers zeigt seinen stabilen Code, und `--ignore CODE[,CODE]` lässt die Meldungen dieser Codes weg. Was eine Steuerung anders lesen würde, gilt nicht als sauber: `realtime-character` (ein Kommentar mit einem Zeichen, das GRBL sofort ausführt), `feed-mode-unsupported` (`G93`, `G95`) und `word-repeated` (ein Wort zweimal oder zwei Codes derselben Gruppe). Ein Programm für einen Marlin-Drucker, das mit dem voreingestellten GRBL-Dialekt gelesen wird (ein Wort `E` oder ein Temperaturcode), nennt in seinem ersten Befund dazu `--dialect marlin`. Ohne gewählten Dialekt wird ein Programm, das sicher für einen 3D-Drucker ist (ein Temperaturcode mit Wert und eine Bewegung mit `E`-Wort, und kein `M3`, `M4` oder `M6`), als Marlin gelesen und das wird in der Ausgabe und im Fenster gesagt; `--dialect grbl` oder die Wahl im Fenster gelten immer, und im Zweifel wird als GRBL gelesen.

## 🧩 Rolle in EH3D

EH3D-CAM-DEBUGGER ist ein Programm der EH3D Fabrication Suite. Es arbeitet als Bibliothek und Kommandozeile und, mit `--features gui` gebaut, als Fenster im gemeinsamen Aussehen der Suite. Es liest und schreibt einfache Dateien und lässt sich allein oder zwischen den anderen Programmen nutzen.

## 🏛️ Architektur

<p align="center">
  <img src="images/architecture.svg" alt="Architektur von EH3D-CAM-DEBUGGER: wer es nutzt, was es enthält und wovon es abhängt" width="100%">
</p>


Wie die Teile dieses Repositorys zusammenpassen: wer es nutzt, was es enthält und wovon es abhängt. Das Bild wird aus `docs/architecture.json` gezeichnet und gegen den Code geprüft.

## 🖼️ Screenshots

<p align="center">
  <img src="images/screens/cam-debugger-01-window.png" alt="Das Fenster mit dem Beispielprogramm" width="100%">
</p>

<p align="center"><em>Das Fenster mit dem Beispielprogramm: der Weg der Bewegungen nach Art gefärbt, die Warnung auf dem Weg markiert, rechts der Schritt und die Liste der Bewegungen, links die Befunde.</em></p>

## ✨ Funktionen

* **Bibliothek und Kommandozeile:** Jeder Befehl von `eh3d-camdebug` ist eine Funktion der Bibliothek, sodass ein anderes Programm der Suite ihn ohne Prozessstart aufrufen kann.
* **Tests mit beschädigten Eingaben:** Die Tests füttern auch leere Dateien, Datenmüll, riesige Zahlen und abgeschnittene Dateien; keiner darf in Panik geraten.
* **Kein Raten:** Ein unsinniger Wert ist ein Fehler, der sagt welcher und warum, nie ein Ergebnis, das nur richtig aussieht.
* **Kein unsafe-Code:** `#![forbid(unsafe_code)]` in Bibliothek und Programm.
* **Ein fehlender Vorschub wird einmal gemeldet, und der Lasermodus wird gelesen:** jede Bewegung ohne Vorschub ergibt einen Befund (`--ignore feed-missing` schaltet ihn stumm), und `--laser` liest `M3` oder `M4` mit `S0` als ausgeschalteten Laser.
* **Ein Grenzwert für den Eintauchvorschub, das Programmende, eine Zusammenfassung und `--json`:** `--max-plunge MM_MIN` warnt vor einem Eintauchen (einer schneidenden Bewegung, die mindestens so weit nach unten wie entlang geht), das schneller als die Grenze ist, `--end-z Z` warnt, wenn das Programm mit dem Werkzeug unterhalb von Z endet (bei seiner letzten Bewegung), und `--require-end` warnt, wenn es nicht mit `M2` oder `M30` endet; nichts davon wird geprüft, solange es nicht verlangt wird. `check` gibt außerdem die Ausdehnung von allem, was sich bewegt hat, die Anzahl der Eilgänge, geraden Schnitte und Bögen, die vom Programm gewählten Werkzeuge und den Bereich seiner Schnittvorschübe aus, und `check --json` gibt all das, die Zeiten und jeden Befund als ein einziges JSON-Objekt für andere Programme aus, mit demselben Exit-Code. Das Fenster nimmt diese drei Grenzen ebenfalls an. `check` warnt außerdem vor einer Bewegung vor `G20`/`G21` oder `G90`/`G91`, vor einem seitlichen Eilgang auf Höhe der Oberfläche oder unter `--safe-z Z` und vor `M6` in einem als GRBL gelesenen Programm; eine Bewegung über `--max-z Z` und ein Unterprogrammaufruf (`M98`) sind Alarme. `removal --through MM` legt fest, wie weit ein Schnitt unter das Rohteil gehen darf, und bei `--ignore` wird gesagt, wie viele Hinweise ausgelassen wurden. Nur auf einem Computer getestet.
* **Der Fräserdurchmesser für die Spannmittel:** `--tool-diameter MM` (standardmäßig 0, von 0 bis 1000) verbreitert jedes Spannmittel auf allen Seiten um den Fräserradius, bevor eine Bewegung dagegen geprüft wird; so wird ein Fräser gefunden, der ein Spannmittel neben seiner Achse streift; mit 0 wird wie bisher nur die Werkzeugachse geprüft. Auch die Ecken werden verbreitert, deshalb kann ein Fräser gemeldet werden, der eine Ecke etwas weiter als seinen Radius entfernt passiert. Das Fenster hat ihn als Einstellung, zeichnet die verbreiterte Zone um jedes Spannmittel, und ein darin geöffnetes oder hineingezogenes `.eh3d`-Projekt fügt seine Spannmittel hinzu. Nur auf einem Computer getestet.
* **Kollisionen mit den Spannmitteln und der Bericht eines Abtrags:** gemeldet wird jedes Spannmittel, das eine Bewegung trifft, nicht nur das erste (höchstens 8 je Bewegung). `removal` prüft die Spannmittel von `--clamp` und `--project` mit dem Fräser von `--tool` (oder `--tool-diameter`): jede Bewegung, die eines trifft, wird als Schnitt oder Eilgang aufgeführt, und der Exit-Code ist 1; `removal --json` gibt Material, Vergleich und Kollisionen als ein JSON-Objekt aus, `--strict` macht verbliebenes Material zum Alarm und `--to-server` speichert den Bericht. Nur auf einem Computer getestet.
* **Bohrzyklen, Fräserradiuskorrektur und Werkzeuglängen, wenn die Steuerung sie kann:** nichts davon ist aktiv, ohne dass man es angibt, denn GRBL kennt keines der drei; ohne die Optionen erscheinen diese Zeilen wie bisher als Alarme. `--cycles` verfolgt `G81`, `G82` und `G83` als die Bewegungen, für die sie stehen (`G73` und `G84` bis `G89` werden weiterhin gemeldet; die Verweilzeit von `G82` zählt nicht zur Zeit). Die einzige Ausnahme: mit `--dialect planetcnc` oder diesem im Fenster gewählten Dialekt werden diese Zyklen immer verfolgt, `--cycles` ist nicht nötig. `--cutter D,DIAMETER` verfolgt `G41` und `G42` als Weg der Fräsermitte; eine Korrektur, die nicht vollständig verfolgt werden kann, ist ein Alarm, und `steps` und `removal` brechen ab, statt den programmierten Weg zu verwenden (Zyklen werden in einem solchen Programm nicht verfolgt). `--tool-length H,MM` ist die Tabelle zu `G43`: ein `G43` ohne `H`, mit einem Werkzeug, das nicht in der Tabelle steht, oder ein `G44` ist ein Alarm, die Länge eines anderen als des eingewechselten Werkzeugs eine Warnung, eine Z-Bewegung nach einem Werkzeugwechsel ohne `G43` ein Alarm, ebenso ein Schnitt, der tiefer geht als das Werkzeug lang ist. Das Fenster hat alle drei als Einstellungen. Nur auf einem Computer getestet.

## 🔒 Sicherheit und Schutz

| Bedrohung | Schutz |
|---|---|
| Eine beschädigte, abgeschnittene oder leere Datei | keine Panik: die Tests schneiden gültige Eingaben an jeder Stelle ab und füttern Datenmüll |
| Eine unsinnige Zahl (negativ, nicht endlich, absurd groß) | wird mit einem Fehler abgelehnt, der den Wert nennt; nichts wird zu etwas Plausiblem gerundet |
| Unsichere Speichernutzung | reines sicheres Rust mit `forbid(unsafe_code)` |

**Was nicht abgesichert ist:** Ein fehlerfrei erzeugtes Ergebnis ist kein geprüftes Ergebnis. Nichts hier kennt die Grenzen einer Maschine, und das Programm hatte keine unabhängige Prüfung. Eine Schwachstelle bitte privat melden (siehe [SECURITY.md](SECURITY.md)).

## 🔌 Schnittstellen

Die Bibliothek ist `eh3d_cam_debugger` (`use eh3d_cam_debugger::...`); die Kommandozeile ist `eh3d-camdebug`. Die Befehle sind diese; jeder gibt sein Ergebnis auf der Standardausgabe aus und meldet einen Fehler auf der Fehlerausgabe mit einem Exit-Code ungleich null. Nichts geht über das Netzwerk, außer der Servermodus wird verlangt (siehe Konfiguration).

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

## ⚙️ Konfiguration

Was die Person wählt, wird als Argument der Kommandozeile angegeben (siehe Schnittstellen); die einzige Einstellungsdatei ist die von `--config FILE` (die Verbindung zum Server und `inconclusive_exit_zero`), und jeder Standardwert steht in der Hilfe des Befehls (`eh3d-camdebug help`). Die festen Grenzen stehen als benannte Konstanten im Code und sind durch Tests abgedeckt.

**Servermodus.** `check --to-server` legt den JSON-Bericht der Prüfung (die Befunde, die Zeit und die Zählungen) als Artefakt auf dem EH3D-Server ab, ob der Text oder das JSON ausgegeben wird, und `steps --to-server` legt die Liste der Bewegungen ab, damit die anderen Programme der Suite sie dort finden. Die Verbindung ist der eine Client der Suite (`eh3d-serverclient` aus EH3D-COMMON); ihre Schlüssel stehen in der Einstellungsdatei: `server_address` (`host:port`; leer bedeutet aus), `server_token` (nur schreibbar, wird nie angezeigt), `server_machine`, `server_timeout_s` (1 bis 120, Standard 15), `server_retries` (0 bis 5, Standard 2), `server_mdns` (Standard `off`) und `server_max_answer_mib` (1 bis 256, Standard 8). Die Ablehnungen des Servers werden anhand ihres Codes in der Sprache des Systems erklärt. `eh3d-camdebug server status --config FILE` zeigt die Einstellungen (das Token als `***`) und die Antwort des Servers. Ohne Adresse wird nichts gesendet, und die lokale Arbeit hängt nie vom Server ab.

## 🚀 Schnellstart

Sie brauchen eine stabile Rust-Toolchain (1.88 oder neuer).

```bash
cargo build --release
cargo test
cargo run --release -- check examples/sample.nc --table 100,80 --clamp 20,-5,30,5,6
cargo run --release --features gui   # the window
cargo run --release --features gui -- --shot screen.png examples/sample.nc   # a picture of the window
```

Um ein Bild des Fensters aufzunehmen, ohne es von Hand zu öffnen, starten Sie es mit `--shot DATEI.png` (auch `--size WxH`, `--theme forge|dark|light`, `--wait N`, `--lang CODE`, `--open FILE`, `--replace`): Es öffnet sich in dieser Größe, speichert das PNG, behält keine Einstellungen und schließt sich selbst (Exit-Code 0, wenn die Datei geschrieben wurde, 1, wenn nicht, 2 bei falschen Argumenten).

## 🧪 Tests

Die Suite hat 298 Tests (`cargo test`, in der CI unter Windows und Linux). Sie prüfen Normalfälle, Grenzfälle und beschädigte Eingaben: leere Dateien, Datenmüll und abgeschnittene Dateien lösen nie eine Panik aus. Die CI führt außerdem `cargo fmt --check`, `cargo clippy` mit Warnungen als Fehlern und `python -I tools/ci_validate.py` aus.

## 🏗️ Build und Veröffentlichung

Die Version steht in `Cargo.toml` und in `eh3d.project.json`; jede Version hat ihren Eintrag in [CHANGELOG.md](CHANGELOG.md). `build.bat` / `build.sh` bauen das Programm, `test.bat` / `test.sh` führen die Tests aus und `run.bat` / `run.sh` starten es mit einem Beispiel. Releases erscheinen auf GitHub.

**Downloads:** Mit jeder Version dieses Repositorys werden fertige Programme für jedes System veröffentlicht: Windows (64 und 32 Bit) und Linux (64 Bit). Jedes Paket, `cam-debugger-<Version>-<System>.zip` oder `.tar.gz`, enthält das Programm, die Lizenz, diese README, das Änderungsprotokoll, das Symbol und die Beispieldateien und kommt mit seiner `.sha256`-Datei; die Version listet außerdem jede Datei mit ihrem SHA-256 in `eh3d-release.json` auf. Jede Version hat außerdem eine Datei `SHA256SUMS` mit dem SHA-256 aller ihrer Dateien (`sha256sum -c --ignore-missing SHA256SUMS`); Versionen, die vor der Einführung dieser Datei veröffentlicht wurden, haben sie nicht.

**Signiert und prüfbar:** Die Pakete einer Version werden mit dem Release-Schlüssel von EH3D signiert, und die `.sig`-Datei jedes Pakets liegt daneben (eine OpenSSH-Signatur, Namespace `eh3d-release`). Prüfe einen Download, bevor du ihn startest: Vergleiche seine SHA-256 (`sha256sum -c cam-debugger-<Version>-<System>.tar.gz.sha256`, unter Windows `Get-FileHash`) und prüfe die Signatur mit `ssh-keygen -Y verify -f allowed_signers -I eh3d-release -n eh3d-release -s <Paket>.sig < <Paket>`; `allowed_signers` enthält die Zeile `eh3d-release <Schlüsseltyp> <öffentlicher Schlüssel der EH3D-Releases>`.

## 📂 Struktur des Repositorys

<p align="center">
  <img src="images/repository-structure.svg" alt="Struktur des Repositorys EH3D-CAM-DEBUGGER" width="100%">
</p>

<details>
<summary>Textversion des Baums</summary>

```text
EH3D-CAM-DEBUGGER/
├── src/
│   ├── checks.rs                                ein Teil der Logik
│   ├── eh3dfile.rs                              die Spannmittel eines Auftrags im Projekt der Suite
│   ├── lib.rs                                   die Bibliothek: was jeder Befehl nutzt
│   ├── main.rs                                  die Kommandozeile
│   ├── removal.rs                               der Materialabtrag als Höhenfeld, mit einem Teil verglichen
│   ├── timeline.rs                              ein Teil der Logik
│   ├── gui.rs                                   das Fenster (egui, mit dem Feature gui): zeichnet den Zustand und gibt weiter, was die Person tut
│   ├── job.rs                                   der Materialabtrag als Befehl
│   ├── lang.rs                                  die Wörter des Fensters in den acht Sprachen
│   ├── shot.rs                                  der Bildmodus des Fensters (--shot): seine Argumente, ohne Bildschirm gelesen und geprüft
│   ├── window.rs                                der Zustand des Fensters ohne Bildschirm: Programm, Einstellungen, Bewegungen, Schritte
│   ├── words.rs                                 die Befunde in den acht Sprachen
│   └── server.rs                                der Servermodus: das Ergebnis des Programms wird als Artefakt auf dem EH3D-Server abgelegt
├── tests/
│   ├── debugger.rs                              Tests von Bibliothek und Kommandozeile
│   ├── reading.rs                               Tests zum Lesen von Dateien: Größenlimit, Text ohne UTF-8, Meldungen nach Code
│   ├── readme.rs                                Tests, die ausführen, was README und run-Skripte versprechen
│   ├── window_cli.rs                            Tests, dass ein Build ohne das Feature gui eine reine Kommandozeile bleibt
│   ├── reqs.rs                                  Tests des Anforderungsregisters
│   ├── behaviour.rs                             Tests des Debuggers an der genauen Grenze jeder Regel: Befunde, Bögen, Zeiten
│   ├── machine_twin.rs                          Tests gegen einen Zwilling der Maschine, der das Programm wie eine Steuerung ausführt
│   ├── more.rs                                  weitere Tests: die Zeiten der Bewegungen, die abgelehnte Maschine und die Bögen
│   ├── program_checks.rs                        Tests des Eintauchvorschubs, des Programmendes, der Zusammenfassung und von `check --json`
│   └── removal_job.rs                           Tests von `removal` und der in einem `.eh3d`-Projekt gespeicherten Spannmittel
├── examples/
│   └── sample.nc                                ein Beispiel zum Ausprobieren
├── docs/
│   ├── architecture.json                        Daten des Architektur-Bildes
│   ├── NOT_YET.md                               gute Ideen außerhalb dieser Version, mit Grund und Zeitpunkt
│   ├── REQUIREMENTS.md                          das Register der Anforderungen: Stand, Nachweis und Test jeder einzelnen
│   ├── SCOPE.md                                 wofür es da ist, was es nicht tut und was es nie entscheidet
│   ├── STATUS.md                                was es gibt, was fehlt und was offen ist
│   ├── THREAT_MODEL.md                          das Bedrohungsmodell: was geschützt wird, wem nicht getraut wird
│   ├── structure.json                           Daten des Struktur-Bildes
│   └── THIRD_PARTY_NOTICES                      die Hinweise zu Drittanbietern: die Crates, mit denen das Programm gebaut wird, und ihre Lizenzen
├── tools/                                       CI-Prüfung, README-Prüfung und die Bildwerkzeuge
├── images/                                      Banner und die Bilder von Architektur und Repository-Struktur
├── .github/                                     CI- und Release-Workflows, Vorlagen für Issues und Pull Requests
├── eh3d.project.json                            Manifest: Version, Rolle, Reifegrad und Build-Befehl
├── Cargo.toml Cargo.lock                        der Workspace und seine festgelegten Abhängigkeiten
├── rust-toolchain.toml                          die festgelegte Rust-Toolchain
├── CHANGELOG.md                                 was sich in jeder Version geändert hat
├── AGENTS.md                                    die Regeln für alle, die das Repository ändern
├── SECURITY.md SUPPORT.md                       Schwachstellen melden und Fragen stellen
└── CONTRIBUTING.md CODE_OF_CONDUCT.md LICENSE   Mitwirken, Verhaltenskodex und Lizenz
```

</details>

## 🗺️ Roadmap und bekannte Grenzen

**Bekannte Grenzen heute**

* Das Fenster wurde noch nicht auf einem Bildschirm angesehen; es zeigt die Bahn von oben (keine 3D-Ansicht). Das Fenster nennt die Befunde in seiner Sprache; die Befehlszeile und der Bericht behalten sie auf Englisch.
* Es wurde weder an einer Maschine noch mit einer Sammlung echter Dateien erprobt und hatte keine unabhängige Prüfung.
* Es gibt noch keine 3D-Simulation (der Materialabtrag ist ein Höhenfeld ohne Ansicht), und die Spanner sind Quader, die man von Hand beschreibt.

**Als Nächstes**

* Den Materialabtrag in 3D simulieren und das Ergebnis mit dem Teil vergleichen, mit dem Fenster der Suite.
* Das Fenster auf einem Bildschirm ansehen und fertigstellen.
* Mit echten Dateien und den anderen Programmen der Suite ausprobieren.

## 🌍 Sprachen

README und Texte gibt es auf Englisch, Spanisch, Französisch, Italienisch, Deutsch, Chinesisch, Japanisch und europäischem Portugiesisch.

## 🔗 Verwandte Projekte

* [EH3D-CORE-LIBS](https://github.com/JuanenRac/EH3D-CORE-LIBS): die Leser für Gerber, Excellon und G-Code
* [EH3D-ISOCAM](https://github.com/JuanenRac/EH3D-ISOCAM): das Isolationsfräsen von Kupfer
* [EH3D-ROUTEPRO](https://github.com/JuanenRac/EH3D-ROUTEPRO): das Konturfräsprogramm
* [EH3D-AUTOLEVEL](https://github.com/JuanenRac/EH3D-AUTOLEVEL): die Höhenkarte und die Korrektur von G-Code
* [EH3D-PHOENIX-CNC](https://github.com/JuanenRac/EH3D-PHOENIX-CNC): das Maschinensteuerungsprogramm

## 📚 Dokumentation

* [Changelog](CHANGELOG.md)
* [Umfang](docs/SCOPE.md): wofür das Programm da ist, was es nicht tut und was es nie entscheidet.
* [Anforderungen](docs/REQUIREMENTS.md): das Register der Fähigkeiten, der Stand jeder einzelnen und der Test, der sie zeigt.
* [Stand](docs/STATUS.md): was es gibt, was fehlt und was noch offen ist.
* [Bedrohungsmodell](docs/THREAT_MODEL.md): was das Programm schützt, wem es nicht traut und was offen bleibt.
* [Noch nicht](docs/NOT_YET.md): gute Ideen, die in dieser Version fehlen.
* [Regeln für Änderungen am Repository](AGENTS.md): die Regeln für alle, die das Repository ändern.
* [Architektur- und Strukturdaten](docs/architecture.json): die Daten, aus denen die beiden Bilder gezeichnet werden.
* [Hinweise zu Drittanbietern](docs/THIRD_PARTY_NOTICES): die Crates, mit denen das Programm gebaut wird, ihre Lizenzen und Urheberrechtshinweise.

## 🤝 Mitwirken und Community

* Vor einem Pull Request `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` und `python -I tools/ci_validate.py` ausführen: alles muss bestehen. Siehe [CONTRIBUTING.md](CONTRIBUTING.md) und den [Verhaltenskodex](CODE_OF_CONDUCT.md).
* Die README gibt es in acht Sprachen: Eine Textänderung erfolgt in allen acht Dateien, und die zwei Bilder werden aus `docs/architecture.json` und `docs/structure.json` mit `tools/make_architecture.py` und `tools/make_structure.py` gezeichnet.
* Eine Schwachstelle privat melden: [SECURITY.md](SECURITY.md). Fragen, Ideen und Berichte: electrohobby3d@gmail.com ([SUPPORT.md](SUPPORT.md)).

## 👤 AUTOR

**JuanenRac (Electro Hobby 3D)** · electrohobby3d@gmail.com

## 📜 LIZENZ

Software: GPL-3.0-or-later. Siehe [LICENSE](LICENSE). Die Hardware-Entwürfe der Suite verwenden die CERN OHL-S.
