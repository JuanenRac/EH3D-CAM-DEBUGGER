<!-- =============================================================================
EH3D-CAM-DEBUGGER
Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
GPL-3.0-or-later - see LICENSE
============================================================================= -->

<p align="center">
  <img src="images/EH3D_BANNER.svg" alt="EH3D-CAM-DEBUGGER banner" width="100%">
</p>

# <img src="images/brand/icon-64.png" alt="" width="40" height="40" align="absmiddle"> EH3D-CAM-DEBUGGER
<p align="center"><a href="README.md">🇺🇸 English</a> | 🇪🇸 <b>Español</b> | <a href="README_fra.md">🇫🇷 Français</a> | <a href="README_ita.md">🇮🇹 Italiano</a> | <a href="README_deu.md">🇩🇪 Deutsch</a> | <a href="README_zho.md">🇨🇳 中文</a> | <a href="README_jpn.md">🇯🇵 日本語</a> | <a href="README_por.md">🇵🇹 Português</a></p>

### La última mirada a un programa G-code antes de llegar a una máquina: tiempo y alertas

<p align="center">
  <img src="https://img.shields.io/badge/License-GPL%203.0--or--later-blue.svg" alt="GPL 3.0 or later">
  <img src="https://img.shields.io/badge/Stack-Rust-DEA584.svg" alt="Rust">
  <img src="https://img.shields.io/badge/Languages-8-00E5FF.svg" alt="Languages">
  <img src="https://img.shields.io/badge/Version-0.2.1-0f6cbd.svg" alt="Version">
  <img src="https://img.shields.io/badge/Maturity-functional-4CAF50.svg" alt="Maturity">
</p>

---

**Comprobación de honestidad - lo que funciona hoy:** una biblioteca Rust y un programa de línea de comandos (`eh3d-camdebug`) con 298 pruebas que se ejecutan en un ordenador: calcula el tiempo de un programa G-code y encuentra movimientos rápidos al material, movimientos fuera de la mesa, cortes con el husillo parado y cabezales sobre pinzas. Tiene una ventana (se compila con `--features gui`) que abre un programa G-code, dibuja su trayectoria en 2D, recorre los movimientos paso a paso con una tabla de líneas y muestra las alertas y advertencias, pero todavía no se ha visto en una pantalla; no se ha probado en una máquina y no se ha comprobado con una colección de archivos reales.

---

> **Estado de seguridad:** este programa no controla ninguna máquina y no es un sistema de seguridad. Lo que produce debe revisarlo una persona antes de ejecutar nada en una máquina; nada de esto se ha ejecutado en hardware real.


## 📋 De un vistazo

| | |
|---|---|
| Versión | `0.2.1` |
| Madurez | Funcional |
| Pruebas | 298 |
| Pila tecnológica | Rust |
| En hardware real | No probado: nada de esto se ha ejecutado en una máquina |

**Ir a:** [Resumen](#-resumen) · [Arquitectura](#-arquitectura) · [Inicio rápido](#-inicio-rápido) · [Pruebas](#-pruebas) · [Estructura](#-estructura-del-repositorio) · [Relacionados](#-proyectos-relacionados)

## 🚦 Estado del proyecto

Cada línea es una parte de este repositorio y la luz dice hasta dónde llega hoy. Se escribe con lo que el repositorio puede demostrar (pruebas, compilaciones, ejecuciones), no con lo previsto.

🟢 Hecho y verificado · 🟡 Funciona, con límites conocidos · 🟠 Hecho a medias o sin verificar · 🔴 Sin hacer o sin funcionar

| Área | Estado | Qué significa aquí |
|---|---|---|
| Núcleo | 🟡 | calcula el tiempo de un programa G-code y encuentra movimientos rápidos al material, movimientos fuera de la mesa, cortes con el husillo parado y cabezales sobre pinzas; probado en un ordenador con entradas normales y dañadas, no con una colección de archivos reales. |
| Línea de comandos | 🟡 | `eh3d-camdebug` ejecuta las mismas funciones que la biblioteca e imprime el resultado; cada error vuelve como mensaje y un código de salida distinto de cero. |
| Pruebas | 🟡 | 298 pruebas pasan (`cargo test`), con casos normales, casos límite y entradas dañadas. Incluyen una simulación con semilla fija de una máquina que ejecuta el programa y se contrasta con el depurador, con fallos inyectados y recuperación. |
| Seguridad | 🟡 | Rust seguro y simple (`forbid(unsafe_code)`): nada entra en pánico con los archivos recibidos y un valor malo es un error con su motivo; sin revisión independiente. |
| Ventana | 🟠 | Escrita (egui, `--features gui`): abrir o soltar un programa, ver su trayectoria en 2D, recorrer los movimientos paso a paso o reproducirlos, una tabla de movimientos, las alertas y advertencias, los ajustes de la máquina y los límites, el diámetro de la fresa y las sujeciones de un proyecto; su lógica está probada, pero todavía no se ha visto en una pantalla. |
| Hardware real | 🔴 | No probado: nada de esto se ha ejecutado en una máquina. |
| Documentación | 🟡 | README en ocho idiomas, el registro de cambios y las dos imágenes dibujadas desde `docs/`. |

## 🎯 Resumen

* **El tiempo** (`src/timeline.rs`): cada movimiento es un trapecio de velocidad de reposo a reposo con la aceleración y la velocidad rápida de la máquina; los arcos se miden a lo largo del arco, un corte sin avance usa uno por defecto y el total se reparte en corte y rápido. Es una cota superior: un controlador real no se detiene entre movimientos. Las esperas de `G4` (`P` en segundos, en milisegundos en Marlin con `S` en segundos) no son movimientos y se suman aparte.
* **La retirada de material** (`src/removal.rs`): el material es una rejilla de celdas que guardan cada una la altura del material que queda, y cada movimiento de corte del programa la talla con la forma plana, esférica o en V de la fresa (un modelo de dos dimensiones y media: sin socavados y sin el vástago). El resultado se compara con una pieza en la misma rejilla y dice lo que falta por cortar y lo que se cortó demasiado hondo. La rejilla, los puntos de las trayectorias y el trabajo tienen tope, y un programa que necesita más se rechaza. Aún no tiene vista 3D (la ventana no la muestra) y no se ha comparado con un corte real. La orden `removal` lo calcula para una pieza plana, y las sujeciones de un trabajo pueden guardarse en un proyecto (`src/job.rs`, `src/eh3dfile.rs`).
* **Las alertas** (`src/checks.rs`): un movimiento rápido (G0) al material o de lado bajo la superficie, un movimiento fuera de la mesa, una Z por debajo de la más baja de la máquina y un cabezal que pasa sobre una pinza por debajo de su altura son alertas (código de salida 1); un corte con el husillo parado, un corte sin avance y un avance por encima de un límite son avisos. Un movimiento recto se prueba de forma exacta contra cada abrazadera, así que se encuentra incluso una más fina que cualquier paso. Un programa sin movimientos no deja nada que comprobar: no es `no findings`, sino un aviso de que la comprobación no es concluyente (código de salida 3; 1 con `--strict`). `inconclusive_exit_zero = yes` en el archivo de `--config` termina esa comprobación con 0, y la salida lo sigue diciendo. Un corte con `M3` o `M4` en vigor y la velocidad escrita como 0 (`S0`) también es una alerta; si aún no se ha dado ninguna `S` es un aviso, porque GRBL deja entonces el husillo parado.
* **Husillo o láser que se queda encendido:** un programa que termina así, sin `M5`, `M2` ni `M30`, es un aviso (una alerta con `--laser`); con `--laser`, una espera (`G4`) o una pausa (`M0`, `M1`) a potencia constante (`M3`) es una alerta.
* **Lo que el lector no pudo entender** (compensación de radio, ciclos fijos, una línea dañada) aparece como alerta con su línea, de modo que un programa mal leído nunca se da por limpio.
* **Arcos, `--strict` y los códigos que mueven el origen:** los límites de la mesa y las bridas se comprueban a lo largo del arco de un G2 o G3, no de su cuerda; `--strict` convierte cada aviso en alerta (código de salida 1), para un flujo que usa el código de salida como barrera antes de la máquina; un programa con G92, G92.1, G92.2, G53, G28, G30 o G10 se señala en vez de pasar por limpio, y también uno que selecciona otro origen de trabajo (G55 a G59), que es una alerta cuando hay una mesa, una brida o un bloque de material con el que compararlo.
* **Lectura y avisos por código:** el programa se lee desde sus bytes (`--max-bytes N` rechaza un archivo que pasa del límite, 256 MiB por defecto; el texto que no es UTF-8 se lee como Latin-1 y se indica con el código `input-not-utf8`); cada hallazgo del lector muestra su código estable, y `--ignore CODE[,CODE]` omite los avisos de esos códigos. Lo que un controlador leería de otra forma no pasa por limpio: `realtime-character` (un comentario con un carácter que GRBL obedece al instante), `feed-mode-unsupported` (`G93`, `G95`) y `word-repeated` (una palabra dos veces o dos códigos del mismo grupo). Un programa para una impresora Marlin leído con el dialecto GRBL por defecto (una palabra `E` o un código de temperatura) nombra `--dialect marlin` en su primer hallazgo sobre ello. Sin dialecto elegido, un programa que es con seguridad para una impresora 3D (un código de temperatura con su valor y un movimiento con palabra `E`, y sin `M3`, `M4` ni `M6`) se lee como Marlin y se dice, en la salida y en la ventana; `--dialect grbl` o la elección de la ventana mandan siempre, y en caso de duda se lee como GRBL.

## 🧩 Papel en EH3D

EH3D-CAM-DEBUGGER es un programa de la EH3D Fabrication Suite. Funciona como biblioteca y línea de comandos y, compilado con `--features gui`, como ventana con el aspecto que comparten los demás programas de la suite. Lee y escribe archivos simples, así que puede usarse solo o entre los demás programas.

## 🏛️ Arquitectura

<p align="center">
  <img src="images/architecture.svg" alt="Arquitectura de EH3D-CAM-DEBUGGER: quién lo usa, qué contiene y de qué depende" width="100%">
</p>


Cómo encajan las partes de este repositorio: quién lo usa, qué contiene y de qué depende. La imagen se dibuja desde `docs/architecture.json` y se comprueba con el código.

## 🖼️ Capturas de pantalla

<p align="center">
  <img src="images/screens/cam-debugger-01-window.png" alt="La ventana con el programa de ejemplo" width="100%">
</p>

<p align="center"><em>La ventana con el programa de ejemplo: el recorrido de los movimientos coloreado por tipo, la alerta marcada en el recorrido, el paso y la lista de movimientos a la derecha, y los hallazgos a la izquierda.</em></p>

## ✨ Funciones

* **Biblioteca y línea de comandos:** cada orden de `eh3d-camdebug` es una función de la biblioteca, así que otro programa de la suite puede llamarla sin lanzar un proceso.
* **Pruebas con entradas dañadas:** las pruebas también dan archivos vacíos, basura, números enormes y archivos cortados, y ninguna puede provocar un pánico.
* **Sin adivinar:** un valor que no tiene sentido es un error que dice cuál y por qué, nunca un resultado que solo lo parece.
* **Sin código unsafe:** `#![forbid(unsafe_code)]` en la biblioteca y el programa.
* **Un avance que falta se dice una vez y se lee el modo láser:** cada movimiento sin avance da un solo aviso (`--ignore feed-missing` lo silencia) y `--laser` lee `M3` o `M4` con `S0` como láser apagado.
* **Un límite de avance de penetración, cómo acaba el programa, un resumen y `--json`:** `--max-plunge MM_MIN` avisa de una penetración (un movimiento de corte que baja al menos tanto como avanza) más rápida que el límite, `--end-z Z` avisa cuando el programa acaba con la herramienta por debajo de Z (en su último movimiento) y `--require-end` avisa cuando no acaba con `M2` o `M30`; ninguna se comprueba si no se pide. `check` imprime además la extensión de todo lo que se movió, cuántos movimientos rápidos, cortes rectos y arcos hay, las herramientas que selecciona el programa y el rango de sus avances de corte, y `check --json` imprime todo eso, los tiempos y cada hallazgo como un único objeto JSON para otros programas, con el mismo código de salida. La ventana también admite estos tres límites. `check` avisa además de un movimiento antes de `G20`/`G21` o `G90`/`G91`, de un rápido lateral a la altura de la superficie o por debajo de `--safe-z Z`, y de `M6` en un programa leído como GRBL; un movimiento por encima de `--max-z Z` y la llamada a un subprograma (`M98`) son alertas. `removal --through MM` indica cuánto puede bajar un corte por debajo del material en bruto, y con `--ignore` se dice cuántos avisos se han omitido. Probado solo en un ordenador.
* **El diámetro de la fresa, para las sujeciones:** `--tool-diameter MM` (0 por defecto, de 0 a 1000) ensancha cada sujeción con el radio de la fresa por todos los lados antes de probar un movimiento contra ella, de modo que se encuentra una fresa que roza una sujeción al lado de su eje; con 0 solo se prueba el eje de la herramienta, como antes. Las esquinas también se ensanchan, así que puede avisarse de una fresa que pasa por una esquina algo más lejos que su radio. La ventana lo tiene como ajuste, dibuja la zona ensanchada alrededor de cada sujeción, y un proyecto `.eh3d` abierto o soltado en ella añade las sujeciones que guarda. Probado solo en un ordenador.
* **Colisiones con las sujeciones, e informe de una retirada:** se avisa de cada sujeción contra la que choca un movimiento, no solo de la primera (como mucho 8 por movimiento). `removal` prueba las sujeciones de `--clamp` y `--project` con la fresa de `--tool` (o `--tool-diameter`): se lista cada movimiento que choca con una, como corte o como rápido, y el código de salida es 1; `removal --json` imprime el material, la comparación y las colisiones como un objeto JSON, `--strict` convierte el material sobrante en alerta y `--to-server` guarda el informe. Probado solo en un ordenador.
* **Ciclos de taladrado, compensación de radio y longitudes de herramienta, cuando tu controlador los tiene:** nada de esto está activo si no lo dices, porque GRBL no tiene ninguna de las tres cosas; sin las opciones esas líneas salen como alertas, como antes. `--cycles` sigue `G81`, `G82` y `G83` como los movimientos que representan (`G73` y de `G84` a `G89` se siguen avisando; la espera de `G82` no entra en el tiempo). La única excepción: con `--dialect planetcnc`, o ese dialecto elegido en la ventana, esos ciclos se siguen siempre y no hace falta `--cycles`. `--cutter D,DIAMETER` sigue `G41` y `G42` como el recorrido del centro de la fresa; una compensación que no se puede seguir entera es una alerta, y `steps` y `removal` se detienen en lugar de usar el recorrido programado (en un programa así no se siguen los ciclos). `--tool-length H,MM` es la tabla de `G43`: un `G43` sin `H`, con una herramienta que no está en la tabla, o un `G44`, es una alerta; la longitud de otra herramienta distinta de la cargada es un aviso; un movimiento en Z tras un cambio de herramienta sin `G43` es una alerta, igual que un corte más profundo que la longitud de la herramienta. La ventana tiene las tres como ajustes. Probado solo en un ordenador.

## 🔒 Seguridad y protección

| Amenaza | Defensa |
|---|---|
| Un archivo dañado, cortado o vacío | sin pánico: las pruebas cortan una entrada válida en cada posición y dan basura |
| Un número sin sentido (negativo, no finito, absurdamente grande) | se rechaza con un error que nombra el valor; nada se redondea hasta parecer plausible |
| Uso inseguro de memoria | Rust seguro y simple con `forbid(unsafe_code)` |

**Lo que no se defiende:** un resultado producido sin errores no es un resultado verificado. Nada de esto conoce los límites de una máquina y el programa no ha tenido revisión independiente. Informe de una vulnerabilidad en privado (véase [SECURITY.md](SECURITY.md)).

## 🔌 Interfaces

La biblioteca es `eh3d_cam_debugger` (`use eh3d_cam_debugger::...`); la línea de comandos es `eh3d-camdebug`. Las órdenes son estas; cada una imprime su resultado por la salida estándar e informa de un error por la salida de errores con un código de salida distinto de cero. Nada sale por la red salvo que se pida el modo servidor (véase Configuración).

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

## ⚙️ Configuración

Lo que elige la persona se da como argumentos de la línea de comandos (véase Interfaces); el único archivo de ajustes es el de `--config FILE` (el enlace con el servidor e `inconclusive_exit_zero`) y cada valor por defecto está escrito en la ayuda de la orden (`eh3d-camdebug help`). Los límites fijos están en el código como constantes con nombre y las pruebas los cubren.

**Modo servidor.** `check --to-server` guarda en el servidor EH3D, como artefacto, el informe JSON de la comprobación (los hallazgos, el tiempo y los recuentos), se imprima el texto o el JSON, y `steps --to-server` guarda la lista de movimientos, para que los demás programas de la suite los encuentren allí. El enlace es el cliente único de la suite (`eh3d-serverclient` de EH3D-COMMON) y sus claves van en el archivo de ajustes: `server_address` (`host:port`; vacío significa apagado), `server_token` (solo escritura, nunca se muestra), `server_machine`, `server_timeout_s` (1 a 120, 15 por defecto), `server_retries` (0 a 5, 2 por defecto), `server_mdns` (`off` por defecto) y `server_max_answer_mib` (1 a 256, 8 por defecto). Las negativas del servidor se explican por su código en el idioma del sistema. `eh3d-camdebug server status --config FILE` muestra los ajustes (el token como `***`) y lo que responde el servidor. No se envía nada sin dirección y el trabajo local nunca depende del servidor.

## 🚀 Inicio rápido

Necesita una cadena de herramientas Rust estable (1.88 o más reciente).

```bash
cargo build --release
cargo test
cargo run --release -- check examples/sample.nc --table 100,80 --clamp 20,-5,30,5,6
cargo run --release --features gui   # the window
cargo run --release --features gui -- --shot screen.png examples/sample.nc   # a picture of the window
```

Para sacar una captura de la ventana sin abrirla a mano, ejecútelo con `--shot ARCHIVO.png` (también `--size WxH`, `--theme forge|dark|light`, `--wait N`, `--lang CODE`, `--open FILE`, `--replace`): se abre con ese tamaño, guarda el PNG, no guarda ajustes y se cierra solo (código de salida 0 si se escribió el archivo, 1 si no, 2 si los argumentos están mal).

## 🧪 Pruebas

El conjunto tiene 298 pruebas (`cargo test`, ejecutadas en Windows y Linux en el CI). Comprueban los casos normales, los casos límite y las entradas dañadas: archivos vacíos, basura y archivos cortados nunca provocan un pánico. El CI ejecuta además `cargo fmt --check`, `cargo clippy` con las advertencias como errores y `python -I tools/ci_validate.py`.

## 🏗️ Compilación y publicación

La versión está en `Cargo.toml` y en `eh3d.project.json`; cada versión tiene su entrada en [CHANGELOG.md](CHANGELOG.md). `build.bat` / `build.sh` compilan el programa, `test.bat` / `test.sh` ejecutan las pruebas y `run.bat` / `run.sh` lo ejecutan con un ejemplo. Las versiones se publican en GitHub.

**Descargas:** Con cada versión de este repositorio se publican programas ya hechos para cada sistema: Windows (64 y 32 bits) y Linux (64 bits). Cada paquete, `cam-debugger-<versión>-<sistema>.zip` o `.tar.gz`, lleva el programa, la licencia, este README, el registro de cambios, el icono y los archivos de ejemplo, y viene con su archivo `.sha256`; la versión también lista todos los archivos con su SHA-256 en `eh3d-release.json`. Cada versión tiene además un archivo `SHA256SUMS` con el SHA-256 de todos sus archivos (`sha256sum -c --ignore-missing SHA256SUMS`); las versiones publicadas antes de añadir este archivo no lo tienen.

**Firmados y comprobables:** los paquetes de una versión se firman con la clave de versiones de EH3D, y el archivo `.sig` de cada paquete se publica a su lado (una firma OpenSSH, espacio de nombres `eh3d-release`). Comprueba una descarga antes de ejecutarla: compara su SHA-256 (`sha256sum -c cam-debugger-<versión>-<sistema>.tar.gz.sha256`, o `Get-FileHash` en Windows) y verifica la firma con `ssh-keygen -Y verify -f allowed_signers -I eh3d-release -n eh3d-release -s <paquete>.sig < <paquete>`, donde `allowed_signers` contiene la línea `eh3d-release <tipo de clave> <clave pública de las versiones de EH3D>`.

## 📂 Estructura del repositorio

<p align="center">
  <img src="images/repository-structure.svg" alt="Estructura del repositorio EH3D-CAM-DEBUGGER" width="100%">
</p>

<details>
<summary>Versión en texto del árbol</summary>

```text
EH3D-CAM-DEBUGGER/
├── src/
│   ├── checks.rs                                una parte de la lógica
│   ├── eh3dfile.rs                              las sujeciones de un trabajo guardadas en un proyecto de la suite
│   ├── lib.rs                                   la biblioteca: lo que usa cada orden
│   ├── main.rs                                  la línea de comandos
│   ├── removal.rs                               la retirada de material como mapa de alturas, comparada con una pieza
│   ├── timeline.rs                              una parte de la lógica
│   ├── gui.rs                                   la ventana (egui, con la característica gui): dibuja el estado y transmite lo que hace la persona
│   ├── job.rs                                   la retirada de material como orden
│   ├── lang.rs                                  las palabras de la ventana en los ocho idiomas
│   ├── shot.rs                                  el modo de captura de la ventana (--shot): sus argumentos, leídos y comprobados sin pantalla
│   ├── window.rs                                el estado de la ventana sin pantalla: programa, ajustes, movimientos y pasos
│   ├── words.rs                                 los hallazgos en los ocho idiomas
│   └── server.rs                                el modo servidor: el resultado del programa guardado en el servidor EH3D como artefacto
├── tests/
│   ├── debugger.rs                              pruebas de la biblioteca y la línea de comandos
│   ├── reading.rs                               pruebas de lectura de archivos: el límite de tamaño, texto que no es UTF-8, avisos por código
│   ├── readme.rs                                pruebas que ejecutan lo que prometen el README y los scripts run
│   ├── window_cli.rs                            pruebas de que una compilación sin la característica gui sigue siendo solo línea de comandos
│   ├── reqs.rs                                  pruebas del registro de requisitos
│   ├── behaviour.rs                             pruebas del depurador en el borde exacto de cada regla: hallazgos, arcos, tiempos
│   ├── machine_twin.rs                          pruebas contra un gemelo de la máquina que ejecuta el programa como un controlador
│   ├── more.rs                                  más pruebas: los tiempos de los movimientos, la máquina rechazada y los arcos
│   ├── program_checks.rs                        pruebas del avance de penetración, el final de un programa, el resumen y `check --json`
│   └── removal_job.rs                           pruebas de `removal` y de las sujeciones guardadas en un proyecto `.eh3d`
├── examples/
│   └── sample.nc                                una muestra para probar el programa
├── docs/
│   ├── architecture.json                        datos de la imagen de Arquitectura
│   ├── NOT_YET.md                               buenas ideas fuera de esta versión, con el porqué y el cuándo
│   ├── REQUIREMENTS.md                          el registro de requisitos: estado, evidencia y la prueba de cada uno
│   ├── SCOPE.md                                 para qué sirve, qué no hará y qué no decide nunca
│   ├── STATUS.md                                qué existe, qué falta y qué sigue abierto
│   ├── THREAT_MODEL.md                          el modelo de amenazas: qué se protege y de qué no se fía
│   ├── structure.json                           datos de la imagen de Estructura
│   └── THIRD_PARTY_NOTICES                      los avisos de terceros: las bibliotecas con las que se compila el programa y sus licencias
├── tools/                                       comprobación del CI y del README y herramientas de imágenes
├── images/                                      banner y las imágenes de Arquitectura y Estructura del repositorio
├── .github/                                     flujos de CI y de publicación, plantillas de issues y pull requests
├── eh3d.project.json                            manifiesto: versión, rol, madurez y comando de compilación
├── Cargo.toml Cargo.lock                        el workspace y sus dependencias fijadas
├── rust-toolchain.toml                          la toolchain de Rust fijada
├── CHANGELOG.md                                 qué cambió en cada versión
├── AGENTS.md                                    las reglas para quien cambie el repositorio
├── SECURITY.md SUPPORT.md                       cómo informar de una vulnerabilidad y dónde preguntar
└── CONTRIBUTING.md CODE_OF_CONDUCT.md LICENSE   cómo contribuir, el código de conducta y la licencia
```

</details>

## 🗺️ Hoja de ruta y límites conocidos

**Límites conocidos hoy**

* La ventana todavía no se ha visto en una pantalla; muestra la trayectoria desde arriba (sin vista 3D). La ventana dice los hallazgos en su idioma; la línea de órdenes y el informe los mantienen en inglés.
* No se ha probado en una máquina ni con una colección de archivos reales y no ha tenido revisión independiente.
* Todavía no hay simulación 3D (la retirada de material es un mapa de alturas, sin vista), y las pinzas son cajas que se describen a mano.

**Siguiente**

* Simular la retirada de material en 3D y comparar el resultado con la pieza, con la ventana de la suite.
* Ver la ventana en una pantalla y terminarla.
* Probarlo con archivos reales y con los demás programas de la suite.

## 🌍 Idiomas

El README y los textos existen en inglés, español, francés, italiano, alemán, chino, japonés y portugués de Portugal.

## 🔗 Proyectos relacionados

* [EH3D-CORE-LIBS](https://github.com/JuanenRac/EH3D-CORE-LIBS): los lectores de Gerber, Excellon y G-code
* [EH3D-ISOCAM](https://github.com/JuanenRac/EH3D-ISOCAM): el fresado de aislamiento del cobre
* [EH3D-ROUTEPRO](https://github.com/JuanenRac/EH3D-ROUTEPRO): el programa de fresado de contorno
* [EH3D-AUTOLEVEL](https://github.com/JuanenRac/EH3D-AUTOLEVEL): el mapa de alturas y la corrección del G-code
* [EH3D-PHOENIX-CNC](https://github.com/JuanenRac/EH3D-PHOENIX-CNC): el programa de control de máquina

## 📚 Documentación

* [Registro de cambios](CHANGELOG.md)
* [Alcance](docs/SCOPE.md): para qué sirve el programa, qué no hará y qué no decide nunca.
* [Requisitos](docs/REQUIREMENTS.md): el registro de capacidades, el estado de cada una y la prueba que la muestra.
* [Estado](docs/STATUS.md): qué existe, qué falta y qué sigue abierto.
* [Modelo de amenazas](docs/THREAT_MODEL.md): qué protege el programa, de qué no se fía y qué queda abierto.
* [Todavía no](docs/NOT_YET.md): buenas ideas que quedan fuera de esta versión.
* [Reglas para cambiar el repositorio](AGENTS.md): las reglas para quien cambie el repositorio.
* [Datos de arquitectura y estructura](docs/architecture.json): los datos con los que se dibujan las dos imágenes.
* [Avisos de terceros](docs/THIRD_PARTY_NOTICES): las bibliotecas con las que se compila el programa, sus licencias y sus avisos de derechos de autor.

## 🤝 Contribuir y comunidad

* Antes de una pull request ejecute `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` y `python -I tools/ci_validate.py`: todo debe pasar. Véanse [CONTRIBUTING.md](CONTRIBUTING.md) y el [código de conducta](CODE_OF_CONDUCT.md).
* El README existe en ocho idiomas: un cambio de texto se hace en los ocho archivos, y las dos imágenes se dibujan desde `docs/architecture.json` y `docs/structure.json` con `tools/make_architecture.py` y `tools/make_structure.py`.
* Informe de una vulnerabilidad en privado: [SECURITY.md](SECURITY.md). Preguntas, ideas e informes: electrohobby3d@gmail.com ([SUPPORT.md](SUPPORT.md)).

## 👤 AUTOR

**JuanenRac (Electro Hobby 3D)** · electrohobby3d@gmail.com

## 📜 LICENCIA

Software: GPL-3.0-or-later. Véase [LICENSE](LICENSE). Los diseños de hardware de la suite usan CERN OHL-S.
