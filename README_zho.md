<!-- =============================================================================
EH3D-CAM-DEBUGGER
Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
GPL-3.0-or-later - see LICENSE
============================================================================= -->

<p align="center">
  <img src="images/EH3D_BANNER.svg" alt="EH3D-CAM-DEBUGGER banner" width="100%">
</p>

# <img src="images/brand/icon-64.png" alt="" width="40" height="40" align="absmiddle"> EH3D-CAM-DEBUGGER
<p align="center"><a href="README.md">🇺🇸 English</a> | <a href="README_spa.md">🇪🇸 Español</a> | <a href="README_fra.md">🇫🇷 Français</a> | <a href="README_ita.md">🇮🇹 Italiano</a> | <a href="README_deu.md">🇩🇪 Deutsch</a> | 🇨🇳 <b>中文</b> | <a href="README_jpn.md">🇯🇵 日本語</a> | <a href="README_por.md">🇵🇹 Português</a></p>

### G 代码程序到达机器之前的最后检查：时间和警报

<p align="center">
  <img src="https://img.shields.io/badge/License-GPL%203.0--or--later-blue.svg" alt="GPL 3.0 or later">
  <img src="https://img.shields.io/badge/Stack-Rust-DEA584.svg" alt="Rust">
  <img src="https://img.shields.io/badge/Languages-8-00E5FF.svg" alt="Languages">
  <img src="https://img.shields.io/badge/Version-0.2.0-0f6cbd.svg" alt="Version">
  <img src="https://img.shields.io/badge/Maturity-functional-4CAF50.svg" alt="Maturity">
</p>

---

**诚实检查 - 当前真正能运行的内容：** 一个 Rust 库和一个命令行程序（`eh3d-camdebug`），有 298 个在电脑上运行的测试：计算 G 代码程序的时间，并找出快速进入材料、超出工作台、主轴停转时切削以及刀头经过夹具的情况。有一个窗口（用 `--features gui` 构建），可以打开 G 代码程序，以 2D 绘制其路径，借助行表逐步查看每一次移动，并显示警报和警告，但窗口尚未在屏幕上看过，没有在机器上试过，也没有用大量真实文件验证过。

---

> **安全状态：** 本程序不控制任何机器，也不是安全系统。它的输出在机器上运行之前必须由人检查；这里的任何内容都没有在真实硬件上运行过。


## 📋 速览

| | |
|---|---|
| 版本 | `0.2.0` |
| 成熟度 | 可用 |
| 测试 | 298 |
| 技术栈 | Rust |
| 真实硬件 | 未试过：这里的任何内容都没有在机器上运行过 |

**跳转到：** [概述](#-概述) · [架构](#-架构) · [快速开始](#-快速开始) · [测试](#-测试) · [结构](#-仓库结构) · [相关项目](#-相关项目)

## 🚦 项目状态

每一行是本仓库的一个部分，灯号表示它今天做到了哪一步。内容依据仓库能够展示的证据（测试、构建、运行），而不是计划。

🟢 已完成并验证 · 🟡 可用，有已知限制 · 🟠 部分完成或尚未验证 · 🔴 未完成或不可用

| 领域 | 状态 | 在这里的含义 |
|---|---|---|
| 核心 | 🟡 | 计算 G 代码程序的时间，并找出快速进入材料、超出工作台、主轴停转时切削以及刀头经过夹具的情况；已在电脑上用正常和损坏的输入测试，未用大量真实文件验证。 |
| 命令行 | 🟡 | `eh3d-camdebug` 运行与库相同的函数并打印结果；每个错误都以消息和非零退出码返回。 |
| 测试 | 🟡 | 298 个测试通过（`cargo test`），包含正常情况、边界情况和损坏的输入。其中包括对运行程序并与调试器对照的机器的固定种子模拟，含注入故障与恢复。 |
| 安全 | 🟡 | 纯安全 Rust（`forbid(unsafe_code)`）：处理收到的文件时不会 panic，错误的值会返回带原因的错误；没有独立审查。 |
| 窗口 | 🟠 | 已编写（egui，`--features gui`）：打开或拖入程序、以 2D 查看路径、逐步或连续播放每次移动、移动表、警报和警告、机器设置和范围、铣刀直径以及项目中的夹具；其逻辑已测试，但尚未在屏幕上看过。 |
| 真实硬件 | 🔴 | 未试过：这里的任何内容都没有在机器上运行过。 |
| 文档 | 🟡 | 八种语言的 README、更新日志，以及由 `docs/` 绘制的两张图。 |

## 🎯 概述

* **时间**（`src/timeline.rs`）：每次移动按机器的加速度和快速速度，用从静止到静止的速度梯形计算；圆弧沿弧长计量，没有进给的切削使用默认进给，总时间分为切削和快速两部分。这是上限值：真实的控制器在移动之间不会停下。 `G4` 的等待（`P` 为秒；Marlin 中 `P` 为毫秒、`S` 为秒）不是移动，会单独累加。
* **材料去除**（`src/removal.rs`）：毛坯是一个单元格网格，每个单元格保存剩余材料的高度，程序的每个切削移动都用铣刀的平头、球头或 V 形去切削它（二维半模型：没有底切，也没有刀柄）。结果与同一网格上的零件比较，说明还有多少没切、多少切得太深。网格、路径的点数和计算量都有上限，需要更多的程序会被拒绝。目前还没有 3D 视图（窗口不显示它），也没有与真实切削比较过。命令 `removal` 针对平面零件进行计算，作业的夹具可以保存在项目中（`src/job.rs`、`src/eh3dfile.rs`）。
* **警报**（`src/checks.rs`）：快速移动（G0）进入材料或在表面下横向移动、超出工作台、Z 低于机器最低值，以及刀头低于夹具高度从其上方经过，都是警报（退出码 1）；主轴停转时切削、没有进给的切削和超过限值的进给是警告。直线移动会与每个夹具做精确判断，因此即使夹具比任何步长都薄也能发现。 没有任何移动的程序让检查无内容可查：结果不是 `no findings`，而是一条检查无法定论的警告（退出码 3；使用 `--strict` 时为 1）。在 `--config` 文件中写 `inconclusive_exit_zero = yes` 可让这样的检查以 0 结束，输出仍会说明。 在 `M3` 或 `M4` 生效但转速写为 0（`S0`）时切削同样是警报；如果还没有给出任何 `S`，则是警告，因为此时 GRBL 的主轴保持停止。
* **主轴或激光未关闭：** 程序结束时仍开启且没有 `M5`、`M2` 或 `M30`，会给出警告（使用 `--laser` 时为报警）；使用 `--laser` 时，在恒定功率（`M3`）下等待（`G4`）或暂停（`M0`、`M1`）为报警。
* **读取器无法理解的内容**（刀具半径补偿、固定循环、损坏的行）会作为带行号的警报出现，因此被误读的程序绝不会被报告为没有问题。
* **圆弧、`--strict` 与会移动原点的代码：** 工作台范围和压板沿 G2 或 G3 的圆弧检查，而不是沿其弦；`--strict` 把每个警告都变成警报（退出码 1），适合把退出码当作机器前关卡的流程；含有 G92、G92.1、G92.2、G53、G28、G30 或 G10 的程序会被报告，而不是当作干净通过；选择其他工件原点（G55 至 G59）的程序同样会被报告，当有工作台、压板或毛坯可供比较时为警报。
* **读取与按代码的提示：** 程序从字节读取（`--max-bytes N` 会拒绝超过上限（默认 256 MiB）的文件；非 UTF-8 文本按 Latin-1 读取，并以代码 `input-not-utf8` 报告）；读取器的每条发现都显示其稳定代码，`--ignore CODE[,CODE]` 可省略这些代码的提示。控制器会按另一种方式读取的内容不会被当作没有问题：`realtime-character`（注释中含有 GRBL 会立即执行的字符）、`feed-mode-unsupported`（`G93`、`G95`）和 `word-repeated`（同一个字写了两次，或同一组的两个代码）。按默认的 GRBL 方言读取 Marlin 打印机程序时（含 `E` 字或温度代码），相关的第一条发现会指出 `--dialect marlin`。未选择方言时，确定是给 3D 打印机的程序（带数值的温度代码、带 `E` 指令字的移动，且没有 `M3`、`M4` 或 `M6`）按 Marlin 读取，并在输出和窗口中说明；`--dialect grbl` 或窗口中的选择始终优先，拿不准时按 GRBL 读取。

## 🧩 在 EH3D 中的角色

EH3D-CAM-DEBUGGER 是 EH3D Fabrication Suite 的一个程序。它以库和命令行的形式工作，用 `--features gui` 构建时还是一个与套件其他程序外观一致的窗口。它读写简单的文件，因此可以单独使用，也可以用在其他程序之间。

## 🏛️ 架构

<p align="center">
  <img src="images/architecture.svg" alt="EH3D-CAM-DEBUGGER 的架构：谁在使用、包含什么、依赖什么" width="100%">
</p>


本仓库各部分如何配合：谁使用它、它包含什么、它依赖什么。图由 `docs/architecture.json` 绘制并与代码核对。

## 🖼️ 屏幕截图

<p align="center">
  <img src="images/screens/cam-debugger-01-window.png" alt="载入示例程序的窗口" width="100%">
</p>

<p align="center"><em>载入示例程序的窗口：按类型着色的运动路径，路径上标出的警报，右侧是当前步骤和运动列表，左侧是检查结果。</em></p>

## ✨ 功能

* **库加命令行：** `eh3d-camdebug` 的每个命令都是库中的函数，套件中的其他程序无需启动进程即可调用。
* **损坏输入的测试：** 测试还会输入空文件、乱码、巨大数字和被截断的文件，任何情况都不允许 panic。
* **不猜测：** 没有意义的值是一个说明哪个值、为什么的错误，绝不是只是看起来正确的结果。
* **没有 unsafe 代码：** 库和程序中都有 `#![forbid(unsafe_code)]`。
* **缺少进给只提示一次，并能读取激光模式：** 每个没有进给的移动只给出一条发现（`--ignore feed-missing` 可使其静默），`--laser` 把带 `S0` 的 `M3` 或 `M4` 视为激光关闭。
* **切入进给上限、程序的结束方式、摘要和 `--json`：** `--max-plunge MM_MIN` 会警告快于该上限的切入（向下移动距离不小于沿平面移动距离的切削移动），`--end-z Z` 会在程序结束时刀具低于 Z（在其最后一次移动处）时警告，`--require-end` 会在程序不以 `M2` 或 `M30` 结束时警告；除非提出要求，否则都不会检查。`check` 还会输出所有移动的范围、快速移动、直线切削和圆弧的数量、程序选择的刀具以及切削进给的范围，`check --json` 则将这些内容连同时间和每一项发现作为单个 JSON 对象输出，供其他程序使用，退出码相同。窗口也支持这三个上限。`check` 还会警告在 `G20`/`G21` 或 `G90`/`G91` 之前的移动、在表面高度或低于 `--safe-z Z` 处的横向快速移动，以及按 GRBL 读取的程序中的 `M6`；高于 `--max-z Z` 的移动和子程序调用（`M98`）为警报。`removal --through MM` 指定切削可低于毛坯底面多深，使用 `--ignore` 时会说明省略了多少条提示。仅在计算机上测试过。
* **用于夹具的铣刀直径：** `--tool-diameter MM`（默认 0，范围 0 到 1000）在用移动与夹具比对之前，把每个夹具向四周扩大一个刀具半径，因此能发现在刀轴旁边擦过夹具的铣刀；为 0 时与以前一样只测试刀具轴线。拐角也会被扩大，所以从比半径稍远处经过拐角的铣刀也可能被报告。窗口中有这一设置项，会在每个夹具周围画出扩大后的区域；在窗口中打开或拖入 `.eh3d` 项目会添加其中保存的夹具。仅在计算机上测试过。
* **与夹具的碰撞以及去除报告：** 一次移动碰到的每个夹具都会报告，而不只是第一个（每次移动最多 8 个）。`removal` 用 `--tool` 的铣刀（或 `--tool-diameter`）检查 `--clamp` 和 `--project` 的夹具：每个碰到夹具的移动都会列出并标明是切削还是快速移动，退出码为 1；`removal --json` 以一个 JSON 对象输出材料、比较和碰撞，`--strict` 把残留材料视为警报，`--to-server` 保存报告。仅在计算机上测试过。
* **钻孔循环、刀具半径补偿和刀长（控制器支持时）：** 不指定则一概不启用，因为 GRBL 这三项都没有；不加选项时这些行仍像以前一样作为警报。`--cycles` 按其代表的移动跟踪 `G81`、`G82` 和 `G83`（`G73` 以及 `G84` 到 `G89` 仍会报告；`G82` 的暂停不计入时间）。唯一的例外：使用 `--dialect planetcnc`，或在窗口中选择该方言时，这些循环总会被跟踪，无需 `--cycles`。`--cutter D,DIAMETER` 按铣刀中心路径跟踪 `G41` 和 `G42`；无法完整跟踪的补偿是警报，`steps` 和 `removal` 会停止，而不是使用编程路径（此类程序中不跟踪循环）。`--tool-length H,MM` 是 `G43` 的刀长表：没有 `H` 的 `G43`、表中没有的刀具或 `G44` 是警报，使用了非当前装载刀具的刀长是警告，换刀后未用 `G43` 就做 Z 向移动是警报，切削深度超过刀长也是警报。窗口中也有这三项设置。仅在计算机上测试过。

## 🔒 安全与防护

| 威胁 | 防御 |
|---|---|
| 损坏、被截断或为空的文件 | 不会 panic：测试在每个位置截断有效输入并输入乱码 |
| 没有意义的数字（负数、非有限值、过大的数） | 以指出该值的错误拒绝；不会被舍入成看似合理的值 |
| 不安全的内存使用 | 带 `forbid(unsafe_code)` 的纯安全 Rust |

**没有防御的内容：** 无错误产生的结果不等于经过验证的结果。这里没有任何内容了解机器的极限，程序也没有经过独立审查。请私下报告漏洞（见 [SECURITY.md](SECURITY.md)）。

## 🔌 接口

库为 `eh3d_cam_debugger`（`use eh3d_cam_debugger::...`），命令行为 `eh3d-camdebug`。命令如下；每个命令把结果打印到标准输出，把错误以非零退出码报告到标准错误。除非要求使用服务器模式（见“配置”一节），否则不会使用网络。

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

## ⚙️ 配置

用户的选择通过命令行参数给出（见接口）；唯一的设置文件是 `--config FILE` 指定的文件（与服务器的连接和 `inconclusive_exit_zero`），每个默认值都写在命令的帮助中（`eh3d-camdebug help`）。固定的限制是代码中的具名常量，并有测试覆盖。

**服务器模式。** `check --to-server` 无论输出的是文本还是 JSON，都会把检查的 JSON 报告（发现项、时间和计数）作为工件保存到 EH3D 服务器，`steps --to-server` 则保存移动列表，供套件中的其他程序在那里找到。 连接使用套件统一的客户端（EH3D-COMMON 的 `eh3d-serverclient`），其键写在设置文件中：`server_address`（`host:port`，为空表示关闭）、`server_token`（只写，从不显示）、`server_machine`、`server_timeout_s`（1 到 120，默认 15）、`server_retries`（0 到 5，默认 2）、`server_mdns`（默认 `off`）和 `server_max_answer_mib`（1 到 256，默认 8）。服务器的拒绝会按其代码以系统语言说明。`eh3d-camdebug server status --config FILE` 显示设置（令牌显示为 `***`）和服务器的回答。没有地址就不会发送任何内容，本地工作也从不依赖服务器。

## 🚀 快速开始

需要稳定版 Rust 工具链（1.88 或更新）。

```bash
cargo build --release
cargo test
cargo run --release -- check examples/sample.nc --table 100,80 --clamp 20,-5,30,5,6
cargo run --release --features gui   # the window
cargo run --release --features gui -- --shot screen.png examples/sample.nc   # a picture of the window
```

要在不手动打开窗口的情况下截取窗口图像，请使用 `--shot FILE.png` 运行（还可用 `--size WxH`, `--theme forge|dark|light`, `--wait N`, `--lang CODE`, `--open FILE`, `--replace`）：它按该尺寸打开，保存 PNG，不保留任何设置并自动关闭（写入文件成功时退出码为 0，否则为 1，参数错误时为 2）。

## 🧪 测试

测试套件有 298 个测试（`cargo test`，CI 在 Windows 和 Linux 上运行）。它们检查正常情况、边界情况和损坏的输入：空文件、乱码和被截断的文件绝不会 panic。CI 还运行 `cargo fmt --check`、把警告当作错误的 `cargo clippy` 以及 `python -I tools/ci_validate.py`。

## 🏗️ 构建与发布

版本号位于 `Cargo.toml` 和 `eh3d.project.json`；每个版本在 [CHANGELOG.md](CHANGELOG.md) 中都有条目。`build.bat` / `build.sh` 构建程序，`test.bat` / `test.sh` 运行测试，`run.bat` / `run.sh` 用示例运行。版本发布在 GitHub 上。

**下载：** 本仓库的每个版本都会发布适用于各系统的现成程序：Windows（64 位和 32 位）以及 Linux（64 位）。每个软件包（`cam-debugger-<版本>-<系统>.zip` 或 `.tar.gz`）包含程序、许可证、本 README、更新日志、图标和示例文件，并附带其 `.sha256` 文件；该版本还在 `eh3d-release.json` 中列出所有文件及其 SHA-256。每个版本还带有一个 `SHA256SUMS` 文件，列出其全部文件的 SHA-256（`sha256sum -c --ignore-missing SHA256SUMS`）；在加入此文件之前发布的版本没有它。

**已签名且可校验：** 版本中的软件包使用 EH3D 的发布密钥签名，每个软件包旁边都会发布其 `.sig` 文件（OpenSSH 签名，命名空间 `eh3d-release`）。运行下载的文件之前请先校验：比较其 SHA-256（`sha256sum -c cam-debugger-<版本>-<系统>.tar.gz.sha256`，Windows 上用 `Get-FileHash`），并用 `ssh-keygen -Y verify -f allowed_signers -I eh3d-release -n eh3d-release -s <软件包>.sig < <软件包>` 验证签名，其中 `allowed_signers` 含有一行 `eh3d-release <密钥类型> <EH3D 发布公钥>`。

## 📂 仓库结构

<p align="center">
  <img src="images/repository-structure.svg" alt="EH3D-CAM-DEBUGGER 的仓库结构" width="100%">
</p>

<details>
<summary>目录树的文本版</summary>

```text
EH3D-CAM-DEBUGGER/
├── src/
│   ├── checks.rs                                逻辑的一部分
│   ├── eh3dfile.rs                              保存在套件项目中的作业夹具
│   ├── lib.rs                                   库：每个命令所使用的部分
│   ├── main.rs                                  命令行
│   ├── removal.rs                               以高度场计算的材料去除，并与零件比较
│   ├── timeline.rs                              逻辑的一部分
│   ├── gui.rs                                   窗口（egui，gui 特性）：绘制状态并传递用户的操作
│   ├── job.rs                                   作为命令的材料去除
│   ├── lang.rs                                  窗口的文字（八种语言）
│   ├── shot.rs                                  窗口的截图模式（--shot）：无需屏幕即可读取和检查其参数
│   ├── window.rs                                不需要屏幕的窗口状态：程序、设置、移动和步骤
│   ├── words.rs                                 以八种语言说明发现项
│   └── server.rs                                服务器模式：把程序的结果作为产物保存到 EH3D 服务器
├── tests/
│   ├── debugger.rs                              库和命令行的测试
│   ├── reading.rs                               文件读取测试：大小限制、非 UTF-8 文本、按代码的提示
│   ├── readme.rs                                运行 README 和 run 脚本所承诺内容的测试
│   ├── window_cli.rs                            测试没有 gui 特性的构建仍然只是命令行
│   ├── reqs.rs                                  需求登记册的测试
│   ├── behaviour.rs                             调试器在每条规则边界处的测试：发现、圆弧、时间
│   ├── machine_twin.rs                          对像控制器一样运行程序的机器孪生体的测试
│   ├── more.rs                                  更多测试：移动时间、被拒绝的机器和圆弧
│   ├── program_checks.rs                        下刀进给、程序结束方式、摘要和 `check --json` 的测试
│   └── removal_job.rs                           `removal` 以及保存在 `.eh3d` 项目中的夹具的测试
├── examples/
│   └── sample.nc                                试用的示例
├── docs/
│   ├── architecture.json                        架构图数据
│   ├── NOT_YET.md                               本版本暂不包含的好想法及其原因和时机
│   ├── REQUIREMENTS.md                          需求登记表：每项的状态、证据和测试
│   ├── SCOPE.md                                 用途、不做什么以及永远不由它决定的事
│   ├── STATUS.md                                已有的、缺少的和仍未决定的
│   ├── THREAT_MODEL.md                          威胁模型：保护什么、不信任什么
│   ├── structure.json                           结构图数据
│   └── THIRD_PARTY_NOTICES                      第三方声明：构建程序所用的 crate 及其许可证
├── tools/                                       CI 和 README 检查及绘图工具
├── images/                                      横幅图以及架构和仓库结构图片
├── .github/                                     CI 与发布工作流、Issue 和 PR 模板
├── eh3d.project.json                            清单：版本、角色、成熟度和构建命令
├── Cargo.toml Cargo.lock                        工作区及其锁定的依赖
├── rust-toolchain.toml                          固定的 Rust 工具链
├── CHANGELOG.md                                 每个版本的变更
├── AGENTS.md                                    修改本仓库的人需要遵守的规则
├── SECURITY.md SUPPORT.md                       如何报告漏洞及在哪里提问
└── CONTRIBUTING.md CODE_OF_CONDUCT.md LICENSE   参与贡献、行为准则和许可证
```

</details>

## 🗺️ 路线图与已知限制

**目前已知的限制**

* 窗口尚未在屏幕上看过；它从上方显示路径（没有 3D 视图），窗口用自己的语言显示发现项；命令行和报告保持英文。
* 没有在机器上试过，也没有用大量真实文件验证过，也没有独立审查。
* 还没有 3D 模拟（材料去除是没有视图的高度图），夹具是需要手工描述的长方体。

**下一步**

* 在套件窗口中以 3D 模拟材料去除，并把结果与零件对比。
* 在屏幕上查看窗口并完善它。
* 用真实文件和套件的其他程序进行试用。

## 🌍 语言

README 和文本提供英语、西班牙语、法语、意大利语、德语、汉语、日语和欧洲葡萄牙语版本。

## 🔗 相关项目

* [EH3D-CORE-LIBS](https://github.com/JuanenRac/EH3D-CORE-LIBS): Gerber、Excellon 和 G 代码的读取器
* [EH3D-ISOCAM](https://github.com/JuanenRac/EH3D-ISOCAM): 铜箔隔离铣削
* [EH3D-ROUTEPRO](https://github.com/JuanenRac/EH3D-ROUTEPRO): 轮廓铣削程序
* [EH3D-AUTOLEVEL](https://github.com/JuanenRac/EH3D-AUTOLEVEL): 高度图和 G 代码修正
* [EH3D-PHOENIX-CNC](https://github.com/JuanenRac/EH3D-PHOENIX-CNC): 机器控制程序

## 📚 文档

* [更新日志](CHANGELOG.md)
* [范围](docs/SCOPE.md)： 程序的用途、不做什么，以及永远不由它决定的事。
* [需求](docs/REQUIREMENTS.md)： 功能登记表、每项的状态以及证明它的测试。
* [状态](docs/STATUS.md)： 已有的、缺少的和仍未决定的。
* [威胁模型](docs/THREAT_MODEL.md)： 程序保护什么、不信任什么以及仍未解决的问题。
* [暂不包含](docs/NOT_YET.md)： 本版本暂不包含的好想法。
* [修改仓库的规则](AGENTS.md)： 修改本仓库的人需要遵守的规则。
* [架构与结构数据](docs/architecture.json)：绘制两张图所用的数据。
* [第三方声明](docs/THIRD_PARTY_NOTICES)：构建程序所用的 crate、它们的许可证和版权声明。

## 🤝 参与贡献与社区

* 提交拉取请求前请运行 `cargo fmt --check`、`cargo clippy --all-targets -- -D warnings`、`cargo test` 和 `python -I tools/ci_validate.py`：必须全部通过。见 [CONTRIBUTING.md](CONTRIBUTING.md) 和[行为准则](CODE_OF_CONDUCT.md)。
* README 有八种语言：修改文字要在八个文件中同时进行，两张图由 `tools/make_architecture.py` 和 `tools/make_structure.py` 根据 `docs/architecture.json` 和 `docs/structure.json` 绘制。
* 请私下报告漏洞：[SECURITY.md](SECURITY.md)。问题、想法和报告：electrohobby3d@gmail.com（[SUPPORT.md](SUPPORT.md)）。

## 👤 作者

**JuanenRac (Electro Hobby 3D)** · electrohobby3d@gmail.com

## 📜 许可证

软件：GPL-3.0-or-later。见 [LICENSE](LICENSE)。套件的硬件设计使用 CERN OHL-S。
