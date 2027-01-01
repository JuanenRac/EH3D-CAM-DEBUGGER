<!-- =============================================================================
EH3D-CAM-DEBUGGER
Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
GPL-3.0-or-later - see LICENSE
============================================================================= -->

<p align="center">
  <img src="images/EH3D_BANNER.svg" alt="EH3D-CAM-DEBUGGER banner" width="100%">
</p>

# <img src="images/brand/icon-64.png" alt="" width="40" height="40" align="absmiddle"> EH3D-CAM-DEBUGGER
<p align="center"><a href="README.md">🇺🇸 English</a> | <a href="README_spa.md">🇪🇸 Español</a> | <a href="README_fra.md">🇫🇷 Français</a> | <a href="README_ita.md">🇮🇹 Italiano</a> | <a href="README_deu.md">🇩🇪 Deutsch</a> | <a href="README_zho.md">🇨🇳 中文</a> | <a href="README_jpn.md">🇯🇵 日本語</a> | 🇵🇹 <b>Português</b></p>

### O último olhar a um programa G-code antes de chegar a uma máquina: tempo e alertas

<p align="center">
  <img src="https://img.shields.io/badge/License-GPL%203.0--or--later-blue.svg" alt="GPL 3.0 or later">
  <img src="https://img.shields.io/badge/Stack-Rust-DEA584.svg" alt="Rust">
  <img src="https://img.shields.io/badge/Languages-8-00E5FF.svg" alt="Languages">
  <img src="https://img.shields.io/badge/Version-0.2.0-0f6cbd.svg" alt="Version">
  <img src="https://img.shields.io/badge/Maturity-functional-4CAF50.svg" alt="Maturity">
</p>

---

**Verificação de honestidade - o que funciona hoje:** uma biblioteca Rust e um programa de linha de comandos (`eh3d-camdebug`) com 298 testes que correm num computador: calcula o tempo de um programa G-code e encontra movimentos rápidos para o material, movimentos fora da mesa, cortes com o fuso parado e cabeçotes sobre grampos. Tem uma janela (compilada com `--features gui`) que abre um programa G-code, desenha a sua trajetória em 2D, percorre os movimentos passo a passo com uma tabela de linhas e mostra os alertas e avisos, mas a janela ainda não foi vista num ecrã; não foi experimentado numa máquina e não foi verificado com uma coleção de ficheiros reais.

---

> **Estado de segurança:** este programa não controla nenhuma máquina e não é um sistema de segurança. O que produz deve ser verificado por uma pessoa antes de se executar algo numa máquina; nada disto correu em hardware real.


## 📋 Num relance

| | |
|---|---|
| Versão | `0.2.0` |
| Maturidade | Funcional |
| Testes | 298 |
| Tecnologias | Rust |
| Em hardware real | Não experimentado: nada disto correu numa máquina |

**Ir para:** [Visão geral](#-visão-geral) · [Arquitetura](#-arquitetura) · [Início rápido](#-início-rápido) · [Testes](#-testes) · [Estrutura](#-estrutura-do-repositório) · [Relacionados](#-projetos-relacionados)

## 🚦 Estado do projeto

Cada linha é uma parte deste repositório e a luz diz até onde chega hoje. É escrita com o que o repositório consegue demonstrar (testes, compilações, execuções), não com o que está previsto.

🟢 Feito e verificado · 🟡 Funciona, com limites conhecidos · 🟠 Feito a meio ou ainda por verificar · 🔴 Por fazer ou a não funcionar

| Área | Estado | O que significa aqui |
|---|---|---|
| Núcleo | 🟡 | calcula o tempo de um programa G-code e encontra movimentos rápidos para o material, movimentos fora da mesa, cortes com o fuso parado e cabeçotes sobre grampos; testado num computador com entradas normais e danificadas, não com uma coleção de ficheiros reais. |
| Linha de comandos | 🟡 | `eh3d-camdebug` executa as mesmas funções da biblioteca e imprime o resultado; cada erro volta como mensagem e código de saída diferente de zero. |
| Testes | 🟡 | 298 testes passam (`cargo test`), com casos normais, casos-limite e entradas danificadas. Incluem uma simulação com semente fixa de uma máquina que executa o programa e é confrontada com o depurador, com falhas injetadas e recuperação. |
| Segurança | 🟡 | Rust seguro e simples (`forbid(unsafe_code)`): nada entra em pânico com os ficheiros recebidos e um valor mau é um erro com o seu motivo; sem revisão independente. |
| Janela | 🟠 | Escrita (egui, `--features gui`): abrir ou largar um programa, ver a sua trajetória em 2D, percorrer os movimentos passo a passo ou reproduzi-los, uma tabela de movimentos, os alertas e avisos, as definições da máquina e os limites, o diâmetro da fresa e as fixações de um projeto; a sua lógica está testada, mas ainda não foi vista num ecrã. |
| Hardware real | 🔴 | Não experimentado: nada disto foi executado numa máquina. |
| Documentação | 🟡 | README em oito idiomas, o registo de alterações e as duas imagens desenhadas a partir de `docs/`. |

## 🎯 Visão geral

* **O tempo** (`src/timeline.rs`): cada movimento é um trapézio de velocidade de repouso a repouso com a aceleração e a velocidade rápida da máquina; os arcos medem-se ao longo do arco, um corte sem avanço usa um por omissão e o total reparte-se em corte e rápido. É um limite superior: um controlador real não pára entre movimentos. As esperas de `G4` (`P` em segundos, em milissegundos no Marlin com `S` em segundos) não são movimentos e somam-se à parte.
* **A remoção de material** (`src/removal.rs`): o bruto é uma grelha de células que guardam cada uma a altura do material que resta, e cada movimento de corte do programa talha-a com a forma plana, esférica ou em V da fresa (um modelo de duas dimensões e meia: sem rebaixos e sem a haste). O resultado é comparado com uma peça na mesma grelha e diz o que falta cortar e o que foi cortado demasiado fundo. A grelha, os pontos dos percursos e o trabalho têm limite, e um programa que precise de mais é recusado. Ainda não tem vista 3D (a janela não a mostra) e não foi comparado com um corte real. O comando `removal` calcula-o para uma peça plana, e as fixações de um trabalho podem ser guardadas num projeto (`src/job.rs`, `src/eh3dfile.rs`).
* **Os alertas** (`src/checks.rs`): um movimento rápido (G0) para o material ou de lado abaixo da superfície, um movimento fora da mesa, um Z abaixo do mais baixo da máquina e um cabeçote que passa sobre um grampo abaixo da sua altura são alertas (código de saída 1); um corte com o fuso parado, um corte sem avanço e um avanço acima de um limite são avisos. Um movimento reto é testado de forma exata contra cada grampo, pelo que se encontra mesmo um mais fino do que qualquer passo. Um programa sem movimentos não deixa nada para verificar: não é `no findings`, mas um aviso de que a verificação é inconclusiva (código de saída 3; 1 com `--strict`). `inconclusive_exit_zero = yes` no ficheiro de `--config` termina uma verificação destas com 0, e a saída continua a dizê-lo. Um corte com `M3` ou `M4` ativo e a velocidade escrita como 0 (`S0`) também é um alerta; se ainda não foi dado nenhum `S`, é um aviso, porque o GRBL deixa então o fuso parado.
* **Fuso ou laser deixado ligado:** um programa que termina assim, sem `M5`, `M2` ou `M30`, é um aviso (um alerta com `--laser`); com `--laser`, uma espera (`G4`) ou uma pausa (`M0`, `M1`) com potência constante (`M3`) é um alerta.
* **O que o leitor não conseguiu entender** (compensação de raio, ciclos fixos, uma linha danificada) aparece como alerta com a sua linha, de modo que um programa mal lido nunca é dado como limpo.
* **Arcos, `--strict` e os códigos que movem a origem:** os limites da mesa e as grampos verificam-se ao longo do arco de um G2 ou G3, não da sua corda; `--strict` transforma cada aviso em alerta (código de saída 1), para um fluxo que usa o código de saída como barreira antes da máquina; um programa com G92, G92.1, G92.2, G53, G28, G30 ou G10 é assinalado em vez de passar por limpo, tal como um que seleciona outra origem de trabalho (G55 a G59), o que é um alerta quando há uma mesa, um grampo ou um bloco de material com que o comparar.
* **Leitura e avisos por código:** o programa é lido a partir dos seus bytes (`--max-bytes N` recusa um ficheiro acima do limite, 256 MiB por omissão; o texto que não é UTF-8 é lido como Latin-1 e indicado com o código `input-not-utf8`); cada achado do leitor mostra o seu código estável, e `--ignore CODE[,CODE]` omite os avisos desses códigos. O que um controlador leria de outra forma não passa por limpo: `realtime-character` (um comentário com um carácter que o GRBL obedece de imediato), `feed-mode-unsupported` (`G93`, `G95`) e `word-repeated` (uma palavra duas vezes ou dois códigos do mesmo grupo). Um programa para uma impressora Marlin lido com o dialeto GRBL por omissão (uma palavra `E` ou um código de temperatura) nomeia `--dialect marlin` no seu primeiro achado sobre isso. Sem dialeto escolhido, um programa que é seguramente para uma impressora 3D (um código de temperatura com o seu valor e um movimento com palavra `E`, e sem `M3`, `M4` ou `M6`) é lido como Marlin e isso é dito, na saída e na janela; `--dialect grbl` ou a escolha na janela mandam sempre, e em caso de dúvida é lido como GRBL.

## 🧩 Papel no EH3D

EH3D-CAM-DEBUGGER é um programa da EH3D Fabrication Suite. Funciona como biblioteca e linha de comandos e, compilado com `--features gui`, como janela com o aspeto que os outros programas da suíte partilham. Lê e escreve ficheiros simples, por isso pode ser usado sozinho ou entre os outros programas.

## 🏛️ Arquitetura

<p align="center">
  <img src="images/architecture.svg" alt="Arquitetura de EH3D-CAM-DEBUGGER: quem o usa, o que contém e de que depende" width="100%">
</p>


Como as partes deste repositório se encaixam: quem o usa, o que contém e de que depende. A imagem é desenhada a partir de `docs/architecture.json` e verificada com o código.

## 🖼️ Capturas de ecrã

<p align="center">
  <img src="images/screens/cam-debugger-01-window.png" alt="A janela com o programa de exemplo" width="100%">
</p>

<p align="center"><em>A janela com o programa de exemplo: o percurso dos movimentos colorido por tipo, o alerta marcado no percurso, o passo e a lista de movimentos à direita, e as conclusões à esquerda.</em></p>

## ✨ Funcionalidades

* **Biblioteca e linha de comandos:** cada comando de `eh3d-camdebug` é uma função da biblioteca, por isso outro programa da suíte pode chamá-la sem lançar um processo.
* **Testes com entradas danificadas:** os testes também dão ficheiros vazios, lixo, números enormes e ficheiros cortados, e nenhum pode entrar em pânico.
* **Sem adivinhar:** um valor sem sentido é um erro que diz qual e porquê, nunca um resultado que apenas parece certo.
* **Sem código unsafe:** `#![forbid(unsafe_code)]` na biblioteca e no programa.
* **Um avanço em falta diz-se uma vez e lê-se o modo laser:** cada movimento sem avanço dá uma só constatação (`--ignore feed-missing` silencia-a) e `--laser` lê `M3` ou `M4` com `S0` como laser desligado.
* **Um limite de avanço de penetração, como termina o programa, um resumo e `--json`:** `--max-plunge MM_MIN` avisa de uma penetração (um movimento de corte que desce pelo menos tanto quanto avança) mais rápida do que o limite, `--end-z Z` avisa quando o programa termina com a ferramenta abaixo de Z (no seu último movimento) e `--require-end` avisa quando não termina com `M2` ou `M30`; nenhuma delas é verificada se não for pedida. `check` imprime ainda a extensão de tudo o que se moveu, quantos movimentos rápidos, cortes retos e arcos existem, as ferramentas que o programa seleciona e o intervalo dos seus avanços de corte, e `check --json` imprime tudo isso, os tempos e cada deteção como um único objeto JSON para outros programas, com o mesmo código de saída. A janela também aceita estes três limites. `check` avisa ainda de um movimento antes de `G20`/`G21` ou `G90`/`G91`, de um rápido lateral à altura da superfície ou abaixo de `--safe-z Z`, e de `M6` num programa lido como GRBL; um movimento acima de `--max-z Z` e a chamada de um subprograma (`M98`) são alertas. `removal --through MM` diz até onde um corte pode descer abaixo do material em bruto, e com `--ignore` indica-se quantos avisos foram omitidos. Testado apenas num computador.
* **O diâmetro da fresa, para as fixações:** `--tool-diameter MM` (0 por omissão, de 0 a 1000) alarga cada fixação com o raio da fresa em todos os lados antes de testar um movimento contra ela, de modo que se encontra uma fresa que roça uma fixação ao lado do seu eixo; com 0 só se testa o eixo da ferramenta, como antes. Os cantos também são alargados, por isso pode ser assinalada uma fresa que passa um canto um pouco mais longe do que o seu raio. A janela tem-no como definição, desenha a zona alargada à volta de cada fixação, e um projeto `.eh3d` aberto ou largado nela acrescenta as fixações que guarda. Testado apenas num computador.
* **Colisões com as fixações, e relatório de uma remoção:** é assinalada cada fixação em que um movimento bate, não apenas a primeira (no máximo 8 por movimento). `removal` testa as fixações de `--clamp` e `--project` com a fresa de `--tool` (ou `--tool-diameter`): cada movimento que bate numa é listado, como corte ou como rápido, e o código de saída é 1; `removal --json` escreve o material, a comparação e as colisões como um objeto JSON, `--strict` torna o material que sobra um alerta e `--to-server` guarda o relatório. Testado apenas num computador.
* **Ciclos de furação, compensação de raio e comprimentos de ferramenta, quando o controlador os tem:** nada disto está ativo se não o disser, porque o GRBL não tem nenhuma das três coisas; sem as opções essas linhas surgem como alertas, como antes. `--cycles` segue `G81`, `G82` e `G83` como os movimentos que representam (`G73` e de `G84` a `G89` continuam a ser assinalados; a pausa do `G82` não entra no tempo). A única exceção: com `--dialect planetcnc`, ou esse dialeto escolhido na janela, esses ciclos são sempre seguidos e `--cycles` não é preciso. `--cutter D,DIAMETER` segue `G41` e `G42` como o percurso do centro da fresa; uma compensação que não pode ser seguida por inteiro é um alerta, e `steps` e `removal` param em vez de usar o percurso programado (num programa assim os ciclos não são seguidos). `--tool-length H,MM` é a tabela do `G43`: um `G43` sem `H`, com uma ferramenta que não está na tabela, ou um `G44` é um alerta, o comprimento de outra ferramenta que não a carregada é um aviso, um movimento em Z após uma troca de ferramenta sem `G43` é um alerta, tal como um corte mais fundo do que o comprimento da ferramenta. A janela tem as três como definições. Testado apenas num computador.

## 🔒 Segurança e proteção

| Ameaça | Defesa |
|---|---|
| Um ficheiro danificado, cortado ou vazio | sem pânico: os testes cortam uma entrada válida em cada posição e dão lixo |
| Um número sem sentido (negativo, não finito, absurdamente grande) | recusado com um erro que nomeia o valor; nada é arredondado para algo plausível |
| Uso inseguro de memória | Rust seguro e simples com `forbid(unsafe_code)` |

**O que não é defendido:** um resultado produzido sem erros não é um resultado verificado. Nada aqui conhece os limites de uma máquina e o programa não teve revisão independente. Comunique uma vulnerabilidade em privado (ver [SECURITY.md](SECURITY.md)).

## 🔌 Interfaces

A biblioteca é `eh3d_cam_debugger` (`use eh3d_cam_debugger::...`); a linha de comandos é `eh3d-camdebug`. Os comandos são estes; cada um imprime o resultado na saída padrão e comunica um erro na saída de erros com um código de saída diferente de zero. Nada passa pela rede, a não ser que se peça o modo servidor (ver Configuração).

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

## ⚙️ Configuração

O que a pessoa escolhe é dado como argumentos da linha de comandos (ver Interfaces); o único ficheiro de definições é o de `--config FILE` (a ligação ao servidor e `inconclusive_exit_zero`) e cada valor por omissão está escrito na ajuda do comando (`eh3d-camdebug help`). Os limites fixos são constantes com nome no código, cobertas por testes.

**Modo servidor.** `check --to-server` guarda no servidor EH3D, como artefacto, o relatório JSON da verificação (as deteções, o tempo e as contagens), quer se imprima o texto quer o JSON, e `steps --to-server` guarda a lista de movimentos, para que os outros programas da suite os encontrem lá. A ligação é o cliente único da suite (`eh3d-serverclient` do EH3D-COMMON) e as suas chaves ficam no ficheiro de definições: `server_address` (`host:port`; vazio significa desligado), `server_token` (só de escrita, nunca é mostrado), `server_machine`, `server_timeout_s` (1 a 120, 15 por omissão), `server_retries` (0 a 5, 2 por omissão), `server_mdns` (`off` por omissão) e `server_max_answer_mib` (1 a 256, 8 por omissão). As recusas do servidor são explicadas pelo seu código no idioma do sistema. `eh3d-camdebug server status --config FILE` mostra as definições (o token como `***`) e o que o servidor responde. Não se envia nada sem endereço e o trabalho local nunca depende do servidor.

## 🚀 Início rápido

Precisa de uma cadeia de ferramentas Rust estável (1.88 ou mais recente).

```bash
cargo build --release
cargo test
cargo run --release -- check examples/sample.nc --table 100,80 --clamp 20,-5,30,5,6
cargo run --release --features gui   # the window
cargo run --release --features gui -- --shot screen.png examples/sample.nc   # a picture of the window
```

Para tirar uma captura da janela sem a abrir à mão, execute-o com `--shot FICHEIRO.png` (também `--size WxH`, `--theme forge|dark|light`, `--wait N`, `--lang CODE`, `--open FILE`, `--replace`): abre-se com esse tamanho, guarda o PNG, não guarda definições e fecha-se sozinho (código de saída 0 se o ficheiro foi escrito, 1 se não, 2 se os argumentos estiverem errados).

## 🧪 Testes

O conjunto tem 298 testes (`cargo test`, executados em Windows e Linux no CI). Verificam os casos normais, os casos-limite e as entradas danificadas: ficheiros vazios, lixo e ficheiros cortados nunca provocam pânico. O CI executa ainda `cargo fmt --check`, `cargo clippy` com avisos como erros e `python -I tools/ci_validate.py`.

## 🏗️ Compilação e publicação

A versão está em `Cargo.toml` e em `eh3d.project.json`; cada versão tem a sua entrada em [CHANGELOG.md](CHANGELOG.md). `build.bat` / `build.sh` compilam o programa, `test.bat` / `test.sh` executam os testes e `run.bat` / `run.sh` executam-no com um exemplo. As versões são publicadas no GitHub.

**Transferências:** Com cada versão deste repositório são publicados programas já feitos para cada sistema: Windows (64 e 32 bits) e Linux (64 bits). Cada pacote, `cam-debugger-<versão>-<sistema>.zip` ou `.tar.gz`, leva o programa, a licença, este README, o registo de alterações, o ícone e os ficheiros de exemplo, e vem com o seu ficheiro `.sha256`; a versão também lista todos os ficheiros com o seu SHA-256 em `eh3d-release.json`. Cada versão tem também um ficheiro `SHA256SUMS` com o SHA-256 de todos os seus ficheiros (`sha256sum -c --ignore-missing SHA256SUMS`); as versões publicadas antes de este ficheiro ser acrescentado não o têm.

**Assinados e verificáveis:** os pacotes de uma versão são assinados com a chave de versões da EH3D, e o ficheiro `.sig` de cada pacote é publicado ao lado (uma assinatura OpenSSH, espaço de nomes `eh3d-release`). Verifique uma transferência antes de a executar: compare o seu SHA-256 (`sha256sum -c cam-debugger-<versão>-<sistema>.tar.gz.sha256`, ou `Get-FileHash` no Windows) e verifique a assinatura com `ssh-keygen -Y verify -f allowed_signers -I eh3d-release -n eh3d-release -s <pacote>.sig < <pacote>`, onde `allowed_signers` contém a linha `eh3d-release <tipo de chave> <chave pública das versões da EH3D>`.

## 📂 Estrutura do repositório

<p align="center">
  <img src="images/repository-structure.svg" alt="Estrutura do repositório EH3D-CAM-DEBUGGER" width="100%">
</p>

<details>
<summary>Versão em texto da árvore</summary>

```text
EH3D-CAM-DEBUGGER/
├── src/
│   ├── checks.rs                                uma parte da lógica
│   ├── eh3dfile.rs                              as fixações de um trabalho guardadas num projeto da suite
│   ├── lib.rs                                   a biblioteca: o que cada comando usa
│   ├── main.rs                                  a linha de comandos
│   ├── removal.rs                               a remoção de material como campo de alturas, comparada com uma peça
│   ├── timeline.rs                              uma parte da lógica
│   ├── gui.rs                                   a janela (egui, com a funcionalidade gui): desenha o estado e transmite o que a pessoa faz
│   ├── job.rs                                   a remoção de material como comando
│   ├── lang.rs                                  as palavras da janela nos oito idiomas
│   ├── shot.rs                                  o modo de captura da janela (--shot): os seus argumentos, lidos e verificados sem ecrã
│   ├── window.rs                                o estado da janela sem ecrã: programa, definições, movimentos e passos
│   ├── words.rs                                 os achados nas oito línguas
│   └── server.rs                                o modo servidor: o resultado do programa guardado no servidor EH3D como artefacto
├── tests/
│   ├── debugger.rs                              testes da biblioteca e da linha de comandos
│   ├── reading.rs                               testes de leitura de ficheiros: o limite de tamanho, texto que não é UTF-8, avisos por código
│   ├── readme.rs                                testes que executam o que o README e os scripts run prometem
│   ├── window_cli.rs                            testes de que uma compilação sem a funcionalidade gui continua a ser só linha de comandos
│   ├── reqs.rs                                  testes do registo de requisitos
│   ├── behaviour.rs                             testes do depurador no limite exato de cada regra: achados, arcos, tempos
│   ├── machine_twin.rs                          testes contra um gémeo da máquina que executa o programa como um controlador
│   ├── more.rs                                  mais testes: os tempos dos movimentos, a máquina recusada e os arcos
│   ├── program_checks.rs                        testes do avanço de mergulho, do fim de um programa, do resumo e de `check --json`
│   └── removal_job.rs                           testes de `removal` e das fixações guardadas num projeto `.eh3d`
├── examples/
│   └── sample.nc                                um exemplo para experimentar o programa
├── docs/
│   ├── architecture.json                        dados da imagem de Arquitetura
│   ├── NOT_YET.md                               boas ideias fora desta versão, com o porquê e o quando
│   ├── REQUIREMENTS.md                          o registo de requisitos: estado, evidência e teste de cada um
│   ├── SCOPE.md                                 para que serve, o que não fará e o que nunca decide
│   ├── STATUS.md                                o que existe, o que falta e o que continua em aberto
│   ├── THREAT_MODEL.md                          o modelo de ameaças: o que se protege e em que não se confia
│   ├── structure.json                           dados da imagem de Estrutura
│   └── THIRD_PARTY_NOTICES                      os avisos de terceiros: os crates com que o programa é compilado e as suas licenças
├── tools/                                       verificação da CI e do README e ferramentas de imagens
├── images/                                      banner e as imagens de Arquitetura e Estrutura do repositório
├── .github/                                     fluxos de CI e de publicação, modelos de issues e pull requests
├── eh3d.project.json                            manifesto: versão, papel, maturidade e comando de compilação
├── Cargo.toml Cargo.lock                        o workspace e as suas dependências fixadas
├── rust-toolchain.toml                          a toolchain de Rust fixada
├── CHANGELOG.md                                 o que mudou em cada versão
├── AGENTS.md                                    as regras para quem altera o repositório
├── SECURITY.md SUPPORT.md                       como comunicar uma vulnerabilidade e onde perguntar
└── CONTRIBUTING.md CODE_OF_CONDUCT.md LICENSE   como contribuir, o código de conduta e a licença
```

</details>

## 🗺️ Roteiro e limites conhecidos

**Limites conhecidos hoje**

* A janela ainda não foi vista num ecrã; mostra a trajetória vista de cima (sem vista 3D). A janela diz os achados na sua língua; a linha de comandos e o relatório mantêm-nos em inglês.
* Não foi experimentado numa máquina nem com uma coleção de ficheiros reais e não teve revisão independente.
* Ainda não há simulação 3D (a remoção de material é um mapa de alturas, sem vista), e os grampos são caixas descritas à mão.

**A seguir**

* Simular a remoção de material em 3D e comparar o resultado com a peça, com a janela da suíte.
* Ver a janela num ecrã e terminá-la.
* Experimentá-lo com ficheiros reais e com os outros programas da suíte.

## 🌍 Idiomas

O README e os textos existem em inglês, espanhol, francês, italiano, alemão, chinês, japonês e português europeu.

## 🔗 Projetos relacionados

* [EH3D-CORE-LIBS](https://github.com/JuanenRac/EH3D-CORE-LIBS): os leitores de Gerber, Excellon e G-code
* [EH3D-ISOCAM](https://github.com/JuanenRac/EH3D-ISOCAM): a fresagem de isolamento do cobre
* [EH3D-ROUTEPRO](https://github.com/JuanenRac/EH3D-ROUTEPRO): o programa de fresagem de contorno
* [EH3D-AUTOLEVEL](https://github.com/JuanenRac/EH3D-AUTOLEVEL): o mapa de alturas e a correção do G-code
* [EH3D-PHOENIX-CNC](https://github.com/JuanenRac/EH3D-PHOENIX-CNC): o programa de controlo de máquina

## 📚 Documentação

* [Registo de alterações](CHANGELOG.md)
* [Âmbito](docs/SCOPE.md): para que serve o programa, o que não fará e o que nunca decide.
* [Requisitos](docs/REQUIREMENTS.md): o registo das capacidades, o estado de cada uma e o teste que a mostra.
* [Estado](docs/STATUS.md): o que existe, o que falta e o que continua em aberto.
* [Modelo de ameaças](docs/THREAT_MODEL.md): o que o programa protege, em que não confia e o que fica em aberto.
* [Ainda não](docs/NOT_YET.md): boas ideias que ficam fora desta versão.
* [Regras para alterar o repositório](AGENTS.md): as regras para quem altera o repositório.
* [Dados de arquitetura e estrutura](docs/architecture.json): os dados a partir dos quais as duas imagens são desenhadas.
* [Avisos de terceiros](docs/THIRD_PARTY_NOTICES): os crates com que o programa é compilado, as suas licenças e os seus avisos de direitos de autor.

## 🤝 Contribuir e comunidade

* Antes de um pull request execute `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` e `python -I tools/ci_validate.py`: tudo tem de passar. Veja [CONTRIBUTING.md](CONTRIBUTING.md) e o [código de conduta](CODE_OF_CONDUCT.md).
* O README existe em oito idiomas: uma alteração ao texto faz-se nos oito ficheiros, e as duas imagens são desenhadas a partir de `docs/architecture.json` e `docs/structure.json` por `tools/make_architecture.py` e `tools/make_structure.py`.
* Comunique uma vulnerabilidade em privado: [SECURITY.md](SECURITY.md). Perguntas, ideias e relatos: electrohobby3d@gmail.com ([SUPPORT.md](SUPPORT.md)).

## 👤 AUTOR

**JuanenRac (Electro Hobby 3D)** · electrohobby3d@gmail.com

## 📜 LICENÇA

Software: GPL-3.0-or-later. Ver [LICENSE](LICENSE). Os projetos de hardware da suite usam a CERN OHL-S.
