<!-- =============================================================================
EH3D-CAM-DEBUGGER
Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
GPL-3.0-or-later - see LICENSE
============================================================================= -->

<p align="center">
  <img src="images/EH3D_BANNER.svg" alt="EH3D-CAM-DEBUGGER banner" width="100%">
</p>

# <img src="images/brand/icon-64.png" alt="" width="40" height="40" align="absmiddle"> EH3D-CAM-DEBUGGER
<p align="center"><a href="README.md">🇺🇸 English</a> | <a href="README_spa.md">🇪🇸 Español</a> | <a href="README_fra.md">🇫🇷 Français</a> | 🇮🇹 <b>Italiano</b> | <a href="README_deu.md">🇩🇪 Deutsch</a> | <a href="README_zho.md">🇨🇳 中文</a> | <a href="README_jpn.md">🇯🇵 日本語</a> | <a href="README_por.md">🇵🇹 Português</a></p>

### L'ultimo sguardo a un programma G-code prima che arrivi a una macchina: tempo e avvisi

<p align="center">
  <img src="https://img.shields.io/badge/License-GPL%203.0--or--later-blue.svg" alt="GPL 3.0 or later">
  <img src="https://img.shields.io/badge/Stack-Rust-DEA584.svg" alt="Rust">
  <img src="https://img.shields.io/badge/Languages-8-00E5FF.svg" alt="Languages">
  <img src="https://img.shields.io/badge/Version-0.2.1-0f6cbd.svg" alt="Version">
  <img src="https://img.shields.io/badge/Maturity-functional-4CAF50.svg" alt="Maturity">
</p>

---

**Verifica di onestà - cosa funziona oggi:** una libreria Rust e un programma a riga di comando (`eh3d-camdebug`) con 298 test eseguiti su un computer: calcola il tempo di un programma G-code e trova movimenti rapidi nel materiale, movimenti fuori dal piano, tagli a mandrino fermo e teste sopra i morsetti. Ha una finestra (compilata con `--features gui`) che apre un programma G-code, ne disegna il percorso in 2D, scorre i movimenti passo passo con una tabella delle righe e mostra allarmi e avvisi, ma la finestra non è ancora stata vista su uno schermo; non è stato provato su una macchina e non è stato verificato su una raccolta di file reali.

---

> **Stato di sicurezza:** questo programma non controlla alcuna macchina e non è un sistema di sicurezza. Ciò che produce deve essere controllato da una persona prima di eseguire qualsiasi cosa su una macchina; nulla di questo ha girato su hardware reale.


## 📋 In breve

| | |
|---|---|
| Versione | `0.2.1` |
| Maturità | Funzionale |
| Test | 298 |
| Stack tecnologico | Rust |
| Su hardware reale | Non provato: nulla di questo ha girato su una macchina |

**Vai a:** [Panoramica](#-panoramica) · [Architettura](#-architettura) · [Avvio rapido](#-avvio-rapido) · [Test](#-test) · [Struttura](#-struttura-del-repository) · [Correlati](#-progetti-correlati)

## 🚦 Stato del progetto

Ogni riga è una parte di questo repository e il semaforo dice a che punto è oggi. È scritta in base a ciò che il repository può mostrare (test, compilazioni, esecuzioni), non a ciò che è previsto.

🟢 Fatto e verificato · 🟡 Funziona, con limiti noti · 🟠 Fatto a metà o non ancora verificato · 🔴 Non fatto o non funzionante

| Area | Stato | Cosa significa qui |
|---|---|---|
| Nucleo | 🟡 | calcola il tempo di un programma G-code e trova movimenti rapidi nel materiale, movimenti fuori dal piano, tagli a mandrino fermo e teste sopra i morsetti; provato su un computer con input normali e danneggiati, non con una raccolta di file reali. |
| Riga di comando | 🟡 | `eh3d-camdebug` esegue le stesse funzioni della libreria e stampa il risultato; ogni errore torna come messaggio e codice di uscita diverso da zero. |
| Test | 🟡 | 298 test passano (`cargo test`), con casi normali, casi limite e input danneggiati. Includono una simulazione a seme fisso di una macchina che esegue il programma e viene confrontata con il debugger, con guasti iniettati e ripristino. |
| Sicurezza | 🟡 | Rust sicuro e semplice (`forbid(unsafe_code)`): nulla va in panico con i file ricevuti e un valore errato è un errore con il suo motivo; nessuna revisione indipendente. |
| Finestra | 🟠 | Scritta (egui, `--features gui`): aprire o trascinare un programma, vederne il percorso in 2D, scorrere i movimenti passo passo o riprodurli, una tabella dei movimenti, allarmi e avvisi, le impostazioni della macchina e i limiti, il diametro della fresa e i bloccaggi di un progetto; la sua logica è testata, ma non è ancora stata vista su uno schermo. |
| Hardware reale | 🔴 | Non provato: nulla di questo è stato eseguito su una macchina. |
| Documentazione | 🟡 | README in otto lingue, il changelog e le due immagini disegnate da `docs/`. |

## 🎯 Panoramica

* **Il tempo** (`src/timeline.rs`): ogni movimento è un trapezio di velocità da fermo a fermo con l'accelerazione e la velocità rapida della macchina; gli archi si misurano lungo l'arco, un taglio senza avanzamento ne usa uno predefinito e il totale si divide in taglio e rapido. È un limite superiore: un controllore reale non si ferma tra i movimenti. Le attese di `G4` (`P` in secondi, in millisecondi in Marlin con `S` in secondi) non sono movimenti e vengono sommate a parte.
* **La rimozione di materiale** (`src/removal.rs`): il grezzo è una griglia di celle che tengono ciascuna l'altezza del materiale rimasto, e ogni movimento di taglio del programma la scolpisce con la forma piana, sferica o a V della fresa (un modello a due dimensioni e mezzo: nessun sottosquadro e nessun gambo). Il risultato è confrontato con un pezzo sulla stessa griglia e dice cosa resta da tagliare e cosa è stato tagliato troppo in profondità. La griglia, i punti dei percorsi e il lavoro hanno un limite, e un programma che ne richiede di più è rifiutato. Non ha ancora una vista 3D (la finestra non lo mostra) e non è stato confrontato con un taglio reale. Il comando `removal` lo calcola per un pezzo piano, e i bloccaggi di un lavoro possono essere tenuti in un progetto (`src/job.rs`, `src/eh3dfile.rs`).
* **Gli avvisi** (`src/checks.rs`): un movimento rapido (G0) nel materiale o di lato sotto la superficie, un movimento fuori dal piano, una Z sotto la più bassa della macchina e una testa che passa sopra un morsetto sotto la sua altezza sono allarmi (codice di uscita 1); un taglio a mandrino fermo, un taglio senza avanzamento e un avanzamento sopra un limite sono avvertenze. Un movimento rettilineo viene verificato esattamente contro ogni staffa, quindi si trova anche una staffa più sottile di qualsiasi passo. Un programma senza movimenti non lascia nulla da controllare: non è `no findings` ma un avviso che il controllo è non conclusivo (codice di uscita 3; 1 con `--strict`). `inconclusive_exit_zero = yes` nel file di `--config` chiude con 0 un controllo di questo tipo, e l'output lo dice ancora. Anche un taglio con `M3` o `M4` attivo e la velocità scritta 0 (`S0`) è un allarme; se non è ancora stata data nessuna `S` è un'avvertenza, perché GRBL lascia allora il mandrino fermo.
* **Mandrino o laser lasciato acceso:** un programma che termina così, senza `M5`, `M2` o `M30`, è un avviso (un allarme con `--laser`); con `--laser`, un'attesa (`G4`) o una pausa (`M0`, `M1`) a potenza costante (`M3`) è un allarme.
* **Ciò che il lettore non ha capito** (compensazione del raggio, cicli fissi, una riga danneggiata) appare come allarme con la sua riga, così un programma letto male non è mai dato per pulito.
* **Archi, `--strict` e codici che spostano l'origine:** i limiti del piano e i morsetti sono verificati lungo l'arco di un G2 o G3, non lungo la sua corda; `--strict` trasforma ogni avviso in allarme (codice di uscita 1), per un flusso che usa il codice di uscita come barriera prima della macchina; un programma con G92, G92.1, G92.2, G53, G28, G30 o G10 viene segnalato invece di passare per pulito, e così uno che seleziona un'altra origine di lavoro (da G55 a G59), che è un allarme quando c'è un piano, un morsetto o un grezzo con cui confrontarlo.
* **Lettura e avvisi per codice:** il programma viene letto dai suoi byte (`--max-bytes N` rifiuta un file oltre il limite, 256 MiB di default; il testo non UTF-8 viene letto come Latin-1 e segnalato con il codice `input-not-utf8`); ogni rilievo del lettore mostra il suo codice stabile, e `--ignore CODE[,CODE]` omette gli avvisi di quei codici. Ciò che un controllore leggerebbe in altro modo non passa per pulito: `realtime-character` (un commento con un carattere che GRBL esegue subito), `feed-mode-unsupported` (`G93`, `G95`) e `word-repeated` (una parola due volte o due codici dello stesso gruppo). Un programma per una stampante Marlin letto con il dialetto GRBL predefinito (una parola `E` o un codice di temperatura) nomina `--dialect marlin` nel suo primo rilievo al riguardo. Senza un dialetto scelto, un programma che è sicuramente per una stampante 3D (un codice di temperatura con il suo valore e un movimento con una parola `E`, e nessun `M3`, `M4` o `M6`) viene letto come Marlin e lo si dice, nell'output e nella finestra; `--dialect grbl` o la scelta nella finestra valgono sempre, e nel dubbio viene letto come GRBL.

## 🧩 Ruolo in EH3D

EH3D-CAM-DEBUGGER è un programma della EH3D Fabrication Suite. Funziona come libreria e riga di comando e, compilato con `--features gui`, come finestra con l'aspetto comune agli altri programmi della suite. Legge e scrive file semplici, quindi può essere usato da solo o tra gli altri programmi.

## 🏛️ Architettura

<p align="center">
  <img src="images/architecture.svg" alt="Architettura di EH3D-CAM-DEBUGGER: chi lo usa, che cosa contiene e da che cosa dipende" width="100%">
</p>


Come si incastrano le parti di questo repository: chi lo usa, cosa contiene e da cosa dipende. L'immagine è disegnata da `docs/architecture.json` e verificata con il codice.

## 🖼️ Schermate

<p align="center">
  <img src="images/screens/cam-debugger-01-window.png" alt="La finestra con il programma di esempio" width="100%">
</p>

<p align="center"><em>La finestra con il programma di esempio: il percorso dei movimenti colorato per tipo, l'avviso segnato sul percorso, il passo e l'elenco dei movimenti a destra, e i rilievi a sinistra.</em></p>

## ✨ Funzionalità

* **Libreria e riga di comando:** ogni comando di `eh3d-camdebug` è una funzione della libreria, così un altro programma della suite può chiamarla senza avviare un processo.
* **Test con input danneggiati:** i test forniscono anche file vuoti, spazzatura, numeri enormi e file tagliati, e nessuno può andare in panico.
* **Nessuna ipotesi:** un valore privo di senso è un errore che dice quale e perché, mai un risultato che sembra solo giusto.
* **Nessun codice unsafe:** `#![forbid(unsafe_code)]` nella libreria e nel programma.
* **Un avanzamento mancante è segnalato una volta e si legge il modo laser:** ogni movimento senza avanzamento dà una sola segnalazione (`--ignore feed-missing` la mette a tacere) e `--laser` legge `M3` o `M4` con `S0` come laser spento.
* **Un limite di avanzamento in affondo, come finisce il programma, un riepilogo e `--json`:** `--max-plunge MM_MIN` segnala un affondo (un movimento di taglio che scende almeno quanto avanza) più veloce del limite, `--end-z Z` segnala quando il programma finisce con l'utensile sotto Z (sul suo ultimo movimento) e `--require-end` segnala quando non finisce con `M2` o `M30`; nulla di tutto ciò viene controllato se non richiesto. `check` stampa inoltre l'estensione di tutto ciò che si è mosso, quanti movimenti rapidi, tagli rettilinei e archi ci sono, gli utensili che il programma seleziona e l'intervallo dei suoi avanzamenti di taglio, e `check --json` stampa tutto questo, i tempi e ogni rilievo come un unico oggetto JSON per altri programmi, con lo stesso codice di uscita. Anche la finestra accetta questi tre limiti. `check` avvisa inoltre di un movimento prima di `G20`/`G21` o `G90`/`G91`, di un rapido laterale all'altezza della superficie o sotto `--safe-z Z`, e di `M6` in un programma letto come GRBL; un movimento sopra `--max-z Z` e la chiamata di un sottoprogramma (`M98`) sono allarmi. `removal --through MM` dice di quanto un taglio può scendere sotto il grezzo, e con `--ignore` viene detto quanti avvisi sono stati omessi. Provato solo su un computer.
* **Il diametro della fresa, per i bloccaggi:** `--tool-diameter MM` (0 di default, da 0 a 1000) allarga ogni bloccaggio del raggio della fresa su ogni lato prima di provarvi contro un movimento, così si trova una fresa che sfiora un bloccaggio a lato del suo asse; con 0 si prova solo l'asse dell'utensile, come prima. Anche gli angoli sono allargati, quindi può essere segnalata una fresa che passa un angolo un po' più lontano del suo raggio. La finestra lo ha come impostazione, disegna la zona allargata attorno a ogni bloccaggio, e un progetto `.eh3d` aperto o trascinato su di essa aggiunge i bloccaggi che contiene. Provato solo su un computer.
* **Collisioni con i bloccaggi e rapporto di una rimozione:** viene segnalato ogni bloccaggio urtato da un movimento, non solo il primo (al massimo 8 per movimento). `removal` prova i bloccaggi di `--clamp` e `--project` con la fresa di `--tool` (o `--tool-diameter`): ogni movimento che ne urta uno è elencato, come taglio o come rapido, e il codice di uscita è 1; `removal --json` stampa il materiale, il confronto e le collisioni come un oggetto JSON, `--strict` rende un'allerta il materiale rimasto e `--to-server` conserva il rapporto. Provato solo su un computer.
* **Cicli di foratura, compensazione del raggio e lunghezze utensile, quando il controllo li ha:** nulla di tutto questo è attivo se non lo si dice, perché GRBL non ha nessuno dei tre; senza le opzioni quelle righe risultano allarmi, come prima. `--cycles` segue `G81`, `G82` e `G83` come i movimenti che rappresentano (`G73` e da `G84` a `G89` sono ancora segnalati; la sosta di `G82` non è nel tempo). L'unica eccezione: con `--dialect planetcnc`, o con quel dialetto scelto nella finestra, quei cicli sono sempre seguiti e `--cycles` non serve. `--cutter D,DIAMETER` segue `G41` e `G42` come percorso del centro della fresa; una compensazione che non può essere seguita per intero è un allarme, e `steps` e `removal` si fermano invece di usare il percorso programmato (in un programma simile i cicli non vengono seguiti). `--tool-length H,MM` è la tabella di `G43`: un `G43` senza `H`, con un utensile che non è in tabella, o un `G44` è un allarme, la lunghezza di un utensile diverso da quello caricato è un avviso, un movimento in Z dopo un cambio utensile senza `G43` è un allarme, come un taglio più profondo della lunghezza dell'utensile. La finestra ha tutti e tre come impostazioni. Provato solo su un computer.

## 🔒 Sicurezza e protezione

| Minaccia | Difesa |
|---|---|
| Un file danneggiato, tagliato o vuoto | nessun panico: i test tagliano un input valido in ogni posizione e forniscono spazzatura |
| Un numero privo di senso (negativo, non finito, assurdamente grande) | rifiutato con un errore che nomina il valore; nulla viene arrotondato in qualcosa di plausibile |
| Uso non sicuro della memoria | Rust sicuro e semplice con `forbid(unsafe_code)` |

**Cosa non è difeso:** un risultato prodotto senza errori non è un risultato verificato. Nulla qui conosce i limiti di una macchina e il programma non ha avuto revisione indipendente. Segnalate una vulnerabilità in privato (vedi [SECURITY.md](SECURITY.md)).

## 🔌 Interfacce

La libreria è `eh3d_cam_debugger` (`use eh3d_cam_debugger::...`); la riga di comando è `eh3d-camdebug`. I comandi sono questi; ciascuno stampa il risultato sull'output standard e segnala un errore sull'output di errore con un codice di uscita diverso da zero. Nulla passa dalla rete se non si chiede la modalità server (vedi Configurazione).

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

## ⚙️ Configurazione

Ciò che la persona sceglie si passa come argomenti della riga di comando (vedi Interfacce); l'unico file di impostazioni è quello di `--config FILE` (il collegamento con il server e `inconclusive_exit_zero`) e ogni valore predefinito è scritto nella guida del comando (`eh3d-camdebug help`). I limiti fissi sono costanti con nome nel codice, coperte da test.

**Modalità server.** `check --to-server` conserva sul server EH3D, come artefatto, il rapporto JSON del controllo (i rilievi, il tempo e i conteggi), sia che venga stampato il testo o il JSON, e `steps --to-server` conserva l'elenco dei movimenti, così gli altri programmi della suite li trovano lì. Il collegamento è l'unico client della suite (`eh3d-serverclient` di EH3D-COMMON) e le sue chiavi stanno nel file delle impostazioni: `server_address` (`host:port`; vuoto significa spento), `server_token` (solo scrittura, mai mostrato), `server_machine`, `server_timeout_s` (da 1 a 120, 15 predefinito), `server_retries` (da 0 a 5, 2 predefinito), `server_mdns` (`off` predefinito) e `server_max_answer_mib` (da 1 a 256, 8 predefinito). I rifiuti del server vengono spiegati dal loro codice nella lingua del sistema. `eh3d-camdebug server status --config FILE` mostra le impostazioni (il token come `***`) e la risposta del server. Senza indirizzo non viene inviato nulla e il lavoro locale non dipende mai dal server.

## 🚀 Avvio rapido

Serve una toolchain Rust stabile (1.88 o più recente).

```bash
cargo build --release
cargo test
cargo run --release -- check examples/sample.nc --table 100,80 --clamp 20,-5,30,5,6
cargo run --release --features gui   # the window
cargo run --release --features gui -- --shot screen.png examples/sample.nc   # a picture of the window
```

Per fare un'immagine della finestra senza aprirla a mano, eseguila con `--shot FILE.png` (anche `--size WxH`, `--theme forge|dark|light`, `--wait N`, `--lang CODE`, `--open FILE`, `--replace`): si apre con quella dimensione, salva il PNG, non conserva impostazioni e si chiude da sola (codice di uscita 0 se il file è stato scritto, 1 se no, 2 per argomenti errati).

## 🧪 Test

La suite ha 298 test (`cargo test`, eseguiti su Windows e Linux nella CI). Verificano i casi normali, i casi limite e gli input danneggiati: file vuoti, spazzatura e file tagliati non causano mai un panico. La CI esegue anche `cargo fmt --check`, `cargo clippy` con gli avvisi come errori e `python -I tools/ci_validate.py`.

## 🏗️ Compilazione e rilascio

La versione sta in `Cargo.toml` e in `eh3d.project.json`; ogni versione ha la sua voce in [CHANGELOG.md](CHANGELOG.md). `build.bat` / `build.sh` compilano il programma, `test.bat` / `test.sh` eseguono i test e `run.bat` / `run.sh` lo eseguono con un esempio. Le versioni sono pubblicate su GitHub.

**Download:** Con ogni versione di questo repository vengono pubblicati programmi già pronti per ogni sistema: Windows (64 e 32 bit) e Linux (64 bit). Ogni pacchetto, `cam-debugger-<versione>-<sistema>.zip` o `.tar.gz`, contiene il programma, la licenza, questo README, il registro delle modifiche, l'icona e i file di esempio, e viene con il suo file `.sha256`; la versione elenca anche ogni file con il suo SHA-256 in `eh3d-release.json`. Ogni versione ha anche un file `SHA256SUMS` con lo SHA-256 di tutti i suoi file (`sha256sum -c --ignore-missing SHA256SUMS`); le versioni pubblicate prima dell'aggiunta di questo file non lo hanno.

**Firmati e verificabili:** i pacchetti di una versione sono firmati con la chiave dei rilasci di EH3D, e il file `.sig` di ogni pacchetto è pubblicato accanto (una firma OpenSSH, namespace `eh3d-release`). Verifica un download prima di eseguirlo: confronta il suo SHA-256 (`sha256sum -c cam-debugger-<versione>-<sistema>.tar.gz.sha256`, oppure `Get-FileHash` su Windows) e verifica la firma con `ssh-keygen -Y verify -f allowed_signers -I eh3d-release -n eh3d-release -s <pacchetto>.sig < <pacchetto>`, dove `allowed_signers` contiene la riga `eh3d-release <tipo di chiave> <chiave pubblica dei rilasci di EH3D>`.

## 📂 Struttura del repository

<p align="center">
  <img src="images/repository-structure.svg" alt="Struttura del repository EH3D-CAM-DEBUGGER" width="100%">
</p>

<details>
<summary>Versione testuale dell'albero</summary>

```text
EH3D-CAM-DEBUGGER/
├── src/
│   ├── checks.rs                                una parte della logica
│   ├── eh3dfile.rs                              i bloccaggi di un lavoro tenuti in un progetto della suite
│   ├── lib.rs                                   la libreria: ciò che usa ogni comando
│   ├── main.rs                                  la riga di comando
│   ├── removal.rs                               la rimozione di materiale come campo di altezze, confrontata con un pezzo
│   ├── timeline.rs                              una parte della logica
│   ├── gui.rs                                   la finestra (egui, con la funzione gui): disegna lo stato e inoltra ciò che fa la persona
│   ├── job.rs                                   la rimozione di materiale come comando
│   ├── lang.rs                                  le parole della finestra nelle otto lingue
│   ├── shot.rs                                  la modalità immagine della finestra (--shot): i suoi argomenti, letti e verificati senza schermo
│   ├── window.rs                                lo stato della finestra senza schermo: programma, impostazioni, movimenti e passi
│   ├── words.rs                                 i rilievi nelle otto lingue
│   └── server.rs                                la modalità server: il risultato del programma conservato sul server EH3D come artefatto
├── tests/
│   ├── debugger.rs                              test della libreria e della riga di comando
│   ├── reading.rs                               test di lettura dei file: il limite di dimensione, testo non UTF-8, avvisi per codice
│   ├── readme.rs                                test che eseguono ciò che promettono il README e gli script run
│   ├── window_cli.rs                            test che una compilazione senza la funzione gui resti una riga di comando
│   ├── reqs.rs                                  test del registro dei requisiti
│   ├── behaviour.rs                             test del debugger al limite esatto di ogni regola: rilievi, archi, tempi
│   ├── machine_twin.rs                          test contro un gemello della macchina che esegue il programma come un controllore
│   ├── more.rs                                  altri test: i tempi dei movimenti, la macchina rifiutata e gli archi
│   ├── program_checks.rs                        test dell'avanzamento di tuffo, della fine di un programma, del riepilogo e di `check --json`
│   └── removal_job.rs                           test di `removal` e dei fissaggi conservati in un progetto `.eh3d`
├── examples/
│   └── sample.nc                                un esempio per provare il programma
├── docs/
│   ├── architecture.json                        dati dell'immagine di Architettura
│   ├── NOT_YET.md                               buone idee fuori da questa versione, con il perché e il quando
│   ├── REQUIREMENTS.md                          il registro dei requisiti: stato, evidenza e test di ciascuno
│   ├── SCOPE.md                                 a cosa serve, cosa non farà e cosa non decide mai
│   ├── STATUS.md                                cosa esiste, cosa manca e cosa è ancora aperto
│   ├── THREAT_MODEL.md                          il modello delle minacce: cosa si protegge, di cosa non ci si fida
│   ├── structure.json                           dati dell'immagine di Struttura
│   └── THIRD_PARTY_NOTICES                      gli avvisi di terze parti: i crate con cui è costruito il programma e le loro licenze
├── tools/                                       controllo della CI e del README e strumenti per le immagini
├── images/                                      banner e le immagini di Architettura e Struttura del repository
├── .github/                                     workflow di CI e di rilascio, modelli di issue e pull request
├── eh3d.project.json                            manifesto: versione, ruolo, maturità e comando di compilazione
├── Cargo.toml Cargo.lock                        il workspace e le sue dipendenze bloccate
├── rust-toolchain.toml                          la toolchain Rust fissata
├── CHANGELOG.md                                 cosa è cambiato in ogni versione
├── AGENTS.md                                    le regole per chi modifica il repository
├── SECURITY.md SUPPORT.md                       come segnalare una vulnerabilità e dove chiedere
└── CONTRIBUTING.md CODE_OF_CONDUCT.md LICENSE   come contribuire, codice di condotta e licenza
```

</details>

## 🗺️ Roadmap e limiti noti

**Limiti noti oggi**

* La finestra non è ancora stata vista su uno schermo; mostra il percorso dall'alto (nessuna vista 3D). La finestra dice i rilievi nella sua lingua; la riga di comando e il rapporto li tengono in inglese.
* Non è stato provato su una macchina né con una raccolta di file reali e non ha avuto revisione indipendente.
* Non c'è ancora simulazione 3D (la rimozione di materiale è una mappa di altezze, senza vista), e i morsetti sono scatole descritte a mano.

**Prossimi passi**

* Simulare l'asportazione di materiale in 3D e confrontare il risultato con il pezzo, con la finestra della suite.
* Vedere la finestra su uno schermo e finirla.
* Provarlo con file reali e con gli altri programmi della suite.

## 🌍 Lingue

Il README e i testi esistono in inglese, spagnolo, francese, italiano, tedesco, cinese, giapponese e portoghese europeo.

## 🔗 Progetti correlati

* [EH3D-CORE-LIBS](https://github.com/JuanenRac/EH3D-CORE-LIBS): i lettori di Gerber, Excellon e G-code
* [EH3D-ISOCAM](https://github.com/JuanenRac/EH3D-ISOCAM): la fresatura di isolamento del rame
* [EH3D-ROUTEPRO](https://github.com/JuanenRac/EH3D-ROUTEPRO): il programma di fresatura del contorno
* [EH3D-AUTOLEVEL](https://github.com/JuanenRac/EH3D-AUTOLEVEL): la mappa delle altezze e la correzione del G-code
* [EH3D-PHOENIX-CNC](https://github.com/JuanenRac/EH3D-PHOENIX-CNC): il programma di controllo della macchina

## 📚 Documentazione

* [Changelog](CHANGELOG.md)
* [Ambito](docs/SCOPE.md): a cosa serve il programma, cosa non farà e cosa non decide mai.
* [Requisiti](docs/REQUIREMENTS.md): il registro delle capacità, lo stato di ciascuna e il test che la mostra.
* [Stato](docs/STATUS.md): cosa esiste, cosa manca e cosa è ancora aperto.
* [Modello delle minacce](docs/THREAT_MODEL.md): cosa protegge il programma, di cosa non si fida e cosa resta aperto.
* [Non ancora](docs/NOT_YET.md): buone idee lasciate fuori da questa versione.
* [Regole per modificare il repository](AGENTS.md): le regole per chi modifica il repository.
* [Dati di architettura e struttura](docs/architecture.json): i dati da cui si disegnano le due immagini.
* [Avvisi di terze parti](docs/THIRD_PARTY_NOTICES): i crate con cui è costruito il programma, le loro licenze e le note di copyright.

## 🤝 Contribuire e comunità

* Prima di una pull request eseguite `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` e `python -I tools/ci_validate.py`: tutto deve passare. Vedi [CONTRIBUTING.md](CONTRIBUTING.md) e il [codice di condotta](CODE_OF_CONDUCT.md).
* Il README esiste in otto lingue: una modifica al testo si fa in tutti e otto i file, e le due immagini sono disegnate da `docs/architecture.json` e `docs/structure.json` con `tools/make_architecture.py` e `tools/make_structure.py`.
* Segnalate una vulnerabilità in privato: [SECURITY.md](SECURITY.md). Domande, idee e segnalazioni: electrohobby3d@gmail.com ([SUPPORT.md](SUPPORT.md)).

## 👤 AUTORE

**JuanenRac (Electro Hobby 3D)** · electrohobby3d@gmail.com

## 📜 LICENZA

Software: GPL-3.0-or-later. Vedi [LICENSE](LICENSE). I progetti hardware della suite usano la CERN OHL-S.
