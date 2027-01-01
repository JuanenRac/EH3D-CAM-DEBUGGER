// =============================================================================
// EH3D-CAM-DEBUGGER - src/words.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! The findings told in the language of the window. The command line and the report keep the English message of each finding, which other programs read; the window says the same
//! fact, with the same numbers, in the language of the person.

use crate::checks::Finding;
use crate::lang::{fill, Lang};
use eh3d_parser_common::i18n::{headline, Language};

/// What a finding says, as the kind of the fact and its values (already written with the decimals of the English message).
#[derive(Debug, Clone, PartialEq)]
pub enum Fact {
    /// A notice of the reader of G-code, by its code; `hint` says that the program looks like one for a Marlin printer.
    Reader {
        code: &'static str,
        error: bool,
        hint: bool,
    },
    RapidIntoMaterial {
        z: String,
        surface: String,
    },
    SpindleOff,
    /// `M3` or `M4` in force and the speed written as 0.
    SpeedZero,
    /// `M3` or `M4` in force and no speed written yet.
    NoSpeed,
    NoFeed,
    FeedAbove {
        feed: String,
        max: String,
    },
    PlungeAbove {
        down: String,
        feed: String,
        max: String,
    },
    BelowMinZ {
        z: String,
        min: String,
    },
    OutsideTable {
        x: String,
        y: String,
        width: String,
        depth: String,
    },
    OverClamp {
        number: String,
        x: String,
        y: String,
        height: String,
    },
    EndsLow {
        z: String,
        end: String,
    },
    NoEnd,
    /// `G55` to `G59`: the positions are measured from another work origin.
    OtherOrigin {
        system: String,
    },
    /// `G92.1` or `G92.2`.
    OffsetCancelled {
        code: String,
    },
    /// A wait (`G4`) or a pause (`M0`, `M1`) with the laser on at constant power.
    LaserSpot {
        pause: bool,
    },
    LeftOn {
        laser: bool,
    },
    /// `M6` with the spindle on (`running`), or else with the tool below the surface.
    ToolChange {
        running: bool,
    },
    /// `M6` in a program read as GRBL, which does not take it.
    ToolChangeUnsupported,
    /// A move before `G20` or `G21`.
    NoUnits,
    /// A move before `G90` or `G91`.
    NoDistanceMode,
    /// A rapid sideways at the height of the surface.
    RapidAtSurface {
        z: String,
    },
    /// A rapid sideways below the safe height.
    BelowSafeZ {
        z: String,
        safe: String,
    },
    AboveMaxZ {
        z: String,
        max: String,
    },
    /// `M98`: the moves of the subprogram are not followed.
    SubprogramNotChecked,
    /// The program has no move: the checks had nothing to look at.
    NoMove,
    /// `G41`/`G42` could not be followed with the table of cutters.
    CompensationRefused,
    /// `G43` with no `H` word.
    LengthNoH,
    /// `G43 H` of a tool that the table of lengths does not have.
    LengthUnknown {
        h: String,
    },
    /// `G43 H` of another tool than the one loaded.
    LengthOtherTool {
        h: String,
        tool: String,
    },
    /// `G44`.
    LengthNegative,
    /// A move in Z or a cut after a tool change with no `G43`.
    NoLengthAfterChange,
    /// A cut deeper than the tool is long.
    DeeperThanTool {
        depth: String,
        length: String,
    },
}

fn language(lang: Lang) -> Language {
    Language::from_tag(lang.code()).unwrap_or(Language::En)
}

/// The sentence of a template in a language; the order is es, de, fr, it, ja, zh, pt.
fn pick(lang: Lang, texts: [&'static str; 7]) -> Option<&'static str> {
    match lang {
        Lang::En => None,
        other => Some(texts[other as usize - 1]),
    }
}

/// The words of a finding in a language. English, and a finding with no known fact, give its message as it is.
pub fn finding_words(f: &Finding, lang: Lang) -> String {
    translated(f.fact.as_ref(), lang).unwrap_or_else(|| f.message.clone())
}

fn translated(fact: Option<&Fact>, lang: Lang) -> Option<String> {
    let say = |texts: [&'static str; 7], values: &[&str]| Some(fill(pick(lang, texts)?, values));
    match fact? {
        Fact::Reader { code, error, hint } => {
            let notice = headline(code, language(lang))?;
            let texts = if *error {
                [
                    "el lector no pudo entenderlo: {0} [{1}]",
                    "der Leser konnte das nicht verstehen: {0} [{1}]",
                    "le lecteur n'a pas pu le comprendre : {0} [{1}]",
                    "il lettore non è riuscito a capirlo: {0} [{1}]",
                    "リーダーが解釈できません：{0} [{1}]",
                    "读取器无法理解：{0} [{1}]",
                    "o leitor não conseguiu compreender: {0} [{1}]",
                ]
            } else {
                [
                    "el lector dice: {0} [{1}]",
                    "der Leser meldet: {0} [{1}]",
                    "le lecteur signale : {0} [{1}]",
                    "il lettore segnala: {0} [{1}]",
                    "リーダーの通知：{0} [{1}]",
                    "读取器提示：{0} [{1}]",
                    "o leitor diz: {0} [{1}]",
                ]
            };
            let mut out = say(texts, &[notice, code])?;
            if *hint {
                out.push_str(pick(lang, [
                    "; parece un programa para una impresora Marlin: elija el dialecto Marlin (--dialect marlin, o la lista de dialectos de la ventana)",
                    "; das sieht nach einem Programm für einen Marlin-Drucker aus: wählen Sie den Marlin-Dialekt (--dialect marlin oder die Dialektliste des Fensters)",
                    " ; cela ressemble à un programme pour une imprimante Marlin : choisissez le dialecte Marlin (--dialect marlin, ou la liste des dialectes de la fenêtre)",
                    "; sembra un programma per una stampante Marlin: scegliere il dialetto Marlin (--dialect marlin, o l'elenco dei dialetti della finestra)",
                    "。Marlin プリンター用のプログラムのようです。Marlin 方言を選んでください（--dialect marlin、またはウィンドウの方言一覧）",
                    "；这看起来是 Marlin 打印机的程序：请选择 Marlin 方言（--dialect marlin，或窗口中的方言列表）",
                    "; parece um programa para uma impressora Marlin: escolha o dialeto Marlin (--dialect marlin, ou a lista de dialetos da janela)",
                ])?);
            }
            Some(out)
        }
        Fact::RapidIntoMaterial { z, surface } => say(
            [
                "un movimiento rápido (G0) entra en el material: Z {0} está por debajo de la superficie ({1})",
                "ein Eilgang (G0) fährt ins Material: Z {0} liegt unter der Oberfläche ({1})",
                "un déplacement rapide (G0) entre dans la matière : Z {0} est sous la surface ({1})",
                "un movimento rapido (G0) entra nel materiale: Z {0} è sotto la superficie ({1})",
                "早送り（G0）が材料に入ります：Z {0} は表面（{1}）より下です",
                "快速移动（G0）进入材料：Z {0} 低于表面（{1}）",
                "um movimento rápido (G0) entra no material: Z {0} está abaixo da superfície ({1})",
            ],
            &[z, surface],
        ),
        Fact::SpindleOff => say(
            [
                "corta con el husillo parado",
                "es wird bei stehender Spindel geschnitten",
                "coupe avec la broche arrêtée",
                "taglia con il mandrino fermo",
                "スピンドルが停止したまま切削します",
                "主轴停止时进行切削",
                "corta com a árvore parada",
            ],
            &[],
        ),
        Fact::SpeedZero => say(
            [
                "corta con el husillo a velocidad 0 (S0)",
                "es wird mit der Spindeldrehzahl 0 (S0) geschnitten",
                "coupe avec la broche à la vitesse 0 (S0)",
                "taglia con il mandrino a velocità 0 (S0)",
                "スピンドルの回転数が 0（S0）のまま切削します",
                "主轴转速为 0（S0）时进行切削",
                "corta com a árvore à velocidade 0 (S0)",
            ],
            &[],
        ),
        Fact::NoSpeed => say(
            [
                "corta sin velocidad del husillo: M3 o M4 sin S deja el husillo parado en GRBL",
                "es wird ohne Spindeldrehzahl geschnitten: bei M3 oder M4 ohne S steht die Spindel in GRBL",
                "coupe sans vitesse de broche : M3 ou M4 sans S laisse la broche arrêtée dans GRBL",
                "taglia senza velocità del mandrino: M3 o M4 senza S lascia il mandrino fermo in GRBL",
                "スピンドルの回転数がないまま切削します：S のない M3 や M4 では、GRBL のスピンドルは停止したままです",
                "没有主轴转速就进行切削：在 GRBL 中，不带 S 的 M3 或 M4 使主轴保持停止",
                "corta sem velocidade da árvore: M3 ou M4 sem S deixa a árvore parada no GRBL",
            ],
            &[],
        ),
        Fact::NoFeed => say(
            [
                "un movimiento de corte no tiene avance en el programa (se usa el avance por defecto)",
                "eine Schnittbewegung hat keinen Vorschub im Programm (der Standardvorschub wird verwendet)",
                "un mouvement de coupe n'a pas d'avance dans le programme (l'avance par défaut est utilisée)",
                "un movimento di taglio non ha avanzamento nel programma (si usa quello predefinito)",
                "切削移動にプログラム上の送り速度がありません（既定の送り速度を使います）",
                "切削移动在程序中没有进给速度（使用默认进给）",
                "um movimento de corte não tem avanço no programa (usa-se o avanço por omissão)",
            ],
            &[],
        ),
        Fact::FeedAbove { feed, max } => say(
            [
                "el avance de {0} mm/min supera el límite de {1}",
                "der Vorschub von {0} mm/min liegt über der Grenze von {1}",
                "l'avance de {0} mm/min dépasse la limite de {1}",
                "l'avanzamento di {0} mm/min supera il limite di {1}",
                "送り速度 {0} mm/min は上限 {1} を超えています",
                "进给速度 {0} mm/min 超过上限 {1}",
                "o avanço de {0} mm/min está acima do limite de {1}",
            ],
            &[feed, max],
        ),
        Fact::PlungeAbove { down, feed, max } => say(
            [
                "la penetración de {0} mm baja a {1} mm/min, por encima del límite de penetración de {2}",
                "das Eintauchen um {0} mm erfolgt mit {1} mm/min, über der Eintauchgrenze von {2}",
                "la plongée de {0} mm descend à {1} mm/min, au-dessus de la limite de plongée de {2}",
                "l'affondamento di {0} mm scende a {1} mm/min, oltre il limite di affondamento di {2}",
                "{0} mm の突き込みが {1} mm/min で下がり、突き込み上限 {2} を超えています",
                "{0} mm 的下刀以 {1} mm/min 下降，超过下刀上限 {2}",
                "a penetração de {0} mm desce a {1} mm/min, acima do limite de penetração de {2}",
            ],
            &[down, feed, max],
        ),
        Fact::BelowMinZ { z, min } => say(
            [
                "Z {0} está por debajo de la Z mínima de la máquina ({1})",
                "Z {0} liegt unter dem kleinsten Z der Maschine ({1})",
                "Z {0} est sous le Z le plus bas de la machine ({1})",
                "Z {0} è sotto la Z minima della macchina ({1})",
                "Z {0} は機械の最低 Z（{1}）より下です",
                "Z {0} 低于机器的最低 Z（{1}）",
                "Z {0} está abaixo do Z mínimo da máquina ({1})",
            ],
            &[z, min],
        ),
        Fact::OutsideTable { x, y, width, depth } => say(
            [
                "({0}, {1}) está fuera de la mesa de {2} x {3} mm",
                "({0}, {1}) liegt außerhalb des Tisches von {2} x {3} mm",
                "({0}, {1}) est hors de la table de {2} x {3} mm",
                "({0}, {1}) è fuori dal piano di {2} x {3} mm",
                "({0}, {1}) は {2} x {3} mm のテーブルの外です",
                "({0}, {1}) 超出 {2} x {3} mm 的工作台",
                "({0}, {1}) está fora da mesa de {2} x {3} mm",
            ],
            &[x, y, width, depth],
        ),
        Fact::OverClamp { number, x, y, height } => say(
            [
                "el cabezal pasa sobre la sujeción {0} en ({1}, {2}) con Z por debajo de su altura {3}",
                "der Kopf fährt über die Spannpratze {0} bei ({1}, {2}) mit Z unter ihrer Höhe {3}",
                "la tête passe au-dessus de la bride {0} en ({1}, {2}) avec Z sous sa hauteur {3}",
                "la testa passa sopra il morsetto {0} in ({1}, {2}) con Z sotto la sua altezza {3}",
                "ヘッドがクランプ {0} の上を ({1}, {2}) で通過し、Z がその高さ {3} より下です",
                "刀头在 ({1}, {2}) 经过夹具 {0} 上方，Z 低于其高度 {3}",
                "a cabeça passa sobre o grampo {0} em ({1}, {2}) com Z abaixo da sua altura {3}",
            ],
            &[number, x, y, height],
        ),
        Fact::EndsLow { z, end } => say(
            [
                "el programa termina con la herramienta en Z {0}, por debajo de la altura final de {1}",
                "das Programm endet mit dem Werkzeug bei Z {0}, unter der Endhöhe von {1}",
                "le programme se termine avec l'outil à Z {0}, sous la hauteur de fin de {1}",
                "il programma termina con l'utensile a Z {0}, sotto l'altezza finale di {1}",
                "プログラムは工具が Z {0} の位置で終了し、終了高さ {1} より下です",
                "程序结束时刀具位于 Z {0}，低于结束高度 {1}",
                "o programa termina com a ferramenta em Z {0}, abaixo da altura final de {1}",
            ],
            &[z, end],
        ),
        Fact::ToolChangeUnsupported => say(
            [
                "GRBL no admite M6: se detiene ahí con un error, salvo que el programa que envía el archivo cambie él la herramienta",
                "GRBL kennt M6 nicht: es hält dort mit einem Fehler an, sofern das sendende Programm das Werkzeug nicht selbst wechselt",
                "GRBL n'accepte pas M6 : il s'y arrête avec une erreur, sauf si le programme qui envoie le fichier change lui-même l'outil",
                "GRBL non accetta M6: si ferma lì con un errore, a meno che il programma che invia il file cambi da sé l'utensile",
                "GRBL は M6 に対応していません。ファイルを送るプログラムが工具を交換しないかぎり、そこでエラーになって停止します",
                "GRBL 不支持 M6：除非发送文件的程序自己换刀，否则会在此处报错停止",
                "o GRBL não aceita M6: para aí com um erro, salvo se o programa que envia o ficheiro trocar ele próprio a ferramenta",
            ],
            &[],
        ),
        Fact::NoUnits => say(
            [
                "el programa se mueve antes de decir sus unidades (G20 o G21): se suponen milímetros, la máquina usa lo que quedó activo",
                "das Programm bewegt sich, bevor es seine Einheiten nennt (G20 oder G21): Millimeter werden angenommen, die Maschine nutzt das zuletzt Aktive",
                "le programme se déplace avant d'indiquer ses unités (G20 ou G21) : des millimètres sont supposés, la machine utilise ce qui est resté actif",
                "il programma si muove prima di indicare le unità (G20 o G21): si assumono millimetri, la macchina usa ciò che è rimasto attivo",
                "単位（G20 または G21）を指定する前にプログラムが動きます：ミリメートルと仮定しますが、機械は直前の設定を使います",
                "程序在指定单位（G20 或 G21）之前就开始移动：按毫米处理，机器则沿用之前的设置",
                "o programa move-se antes de dizer as unidades (G20 ou G21): assumem-se milímetros, a máquina usa o que ficou ativo",
            ],
            &[],
        ),
        Fact::NoDistanceMode => say(
            [
                "el programa se mueve antes de decir G90 o G91: se suponen posiciones absolutas desde X0 Y0 Z0, la máquina usa lo que quedó activo",
                "das Programm bewegt sich vor G90 oder G91: absolute Positionen ab X0 Y0 Z0 werden angenommen, die Maschine nutzt das zuletzt Aktive",
                "le programme se déplace avant G90 ou G91 : des positions absolues depuis X0 Y0 Z0 sont supposées, la machine utilise ce qui est resté actif",
                "il programma si muove prima di G90 o G91: si assumono posizioni assolute da X0 Y0 Z0, la macchina usa ciò che è rimasto attivo",
                "G90 または G91 を指定する前にプログラムが動きます：X0 Y0 Z0 からの絶対座標と仮定しますが、機械は直前の設定を使います",
                "程序在指定 G90 或 G91 之前就开始移动：按从 X0 Y0 Z0 起的绝对坐标处理，机器则沿用之前的设置",
                "o programa move-se antes de dizer G90 ou G91: assumem-se posições absolutas desde X0 Y0 Z0, a máquina usa o que ficou ativo",
            ],
            &[],
        ),
        Fact::RapidAtSurface { z } => say(
            [
                "un movimiento rápido (G0) se desplaza a la altura de la superficie (Z {0}): toca el material",
                "ein Eilgang (G0) fährt seitlich auf Höhe der Oberfläche (Z {0}): er berührt das Material",
                "un déplacement rapide (G0) se fait à la hauteur de la surface (Z {0}) : il touche la matière",
                "un movimento rapido (G0) si sposta all'altezza della superficie (Z {0}): tocca il materiale",
                "早送り（G0）が表面の高さ（Z {0}）で横に動きます：材料に触れます",
                "快速移动（G0）在表面高度（Z {0}）横向移动：会碰到材料",
                "um movimento rápido (G0) desloca-se à altura da superfície (Z {0}): toca no material",
            ],
            &[z],
        ),
        Fact::BelowSafeZ { z, safe } => say(
            [
                "un movimiento rápido (G0) se desplaza en Z {0}, por debajo de la altura segura de {1}",
                "ein Eilgang (G0) fährt seitlich bei Z {0}, unter der sicheren Höhe von {1}",
                "un déplacement rapide (G0) se fait à Z {0}, sous la hauteur de sécurité de {1}",
                "un movimento rapido (G0) si sposta a Z {0}, sotto l'altezza di sicurezza di {1}",
                "早送り（G0）が安全高さ {1} より下の Z {0} で横に動きます",
                "快速移动（G0）在 Z {0} 横向移动，低于安全高度 {1}",
                "um movimento rápido (G0) desloca-se em Z {0}, abaixo da altura de segurança de {1}",
            ],
            &[z, safe],
        ),
        Fact::AboveMaxZ { z, max } => say(
            [
                "Z {0} está por encima de la Z máxima de la máquina ({1})",
                "Z {0} liegt über dem größten Z der Maschine ({1})",
                "Z {0} est au-dessus du Z le plus haut de la machine ({1})",
                "Z {0} è sopra la Z massima della macchina ({1})",
                "Z {0} は機械の最高 Z（{1}）より上です",
                "Z {0} 高于机器的最高 Z（{1}）",
                "Z {0} está acima do Z máximo da máquina ({1})",
            ],
            &[z, max],
        ),
        Fact::SubprogramNotChecked => say(
            [
                "M98 llama a un subprograma que no se sigue: sus movimientos no se han comprobado",
                "M98 ruft ein Unterprogramm auf, dem nicht gefolgt wird: seine Bewegungen wurden nicht geprüft",
                "M98 appelle un sous-programme qui n'est pas suivi : ses déplacements n'ont pas été vérifiés",
                "M98 chiama un sottoprogramma che non viene seguito: i suoi movimenti non sono stati controllati",
                "M98 は追跡しないサブプログラムを呼び出します：その動作は確認されていません",
                "M98 调用了一个未被跟踪的子程序：其移动未经检查",
                "M98 chama um subprograma que não é seguido: os seus movimentos não foram verificados",
            ],
            &[],
        ),
        Fact::NoMove => say(
            [
                "no concluyente: el programa no tiene ningún movimiento, así que no se ha comprobado nada",
                "nicht schlüssig: das Programm hat keine Bewegung, daher wurde nichts geprüft",
                "non concluant : le programme n'a aucun déplacement, rien n'a donc été vérifié",
                "non conclusivo: il programma non ha alcun movimento, quindi non è stato controllato nulla",
                "判定できません：プログラムに動作がないため、何も確認していません",
                "无法定论：程序没有任何移动，因此未检查任何内容",
                "inconclusivo: o programa não tem nenhum movimento, por isso nada foi verificado",
            ],
            &[],
        ),
        Fact::CompensationRefused => say(
            [
                "no se puede seguir la compensación de radio, así que el recorrido de la herramienta no se ha comprobado",
                "die Fräserradiuskorrektur kann nicht verfolgt werden, daher wurde der Werkzeugweg nicht geprüft",
                "la compensation de rayon ne peut pas être suivie, la trajectoire de l'outil n'a donc pas été vérifiée",
                "la compensazione del raggio non può essere seguita, quindi il percorso dell'utensile non è stato controllato",
                "工具径補正を追跡できないため、工具の経路は確認されていません",
                "无法跟踪刀具半径补偿，因此未检查刀具路径",
                "não é possível seguir a compensação de raio, por isso o percurso da ferramenta não foi verificado",
            ],
            &[],
        ),
        Fact::LengthNoH => say(
            [
                "G43 no tiene la palabra H: el controlador no sabe qué longitud aplicar",
                "G43 hat kein H-Wort: die Steuerung weiß nicht, welche Länge sie anwenden soll",
                "G43 n'a pas de mot H : le contrôleur ne sait pas quelle longueur appliquer",
                "G43 non ha la parola H: il controllo non sa quale lunghezza applicare",
                "G43 に H ワードがありません：制御装置はどの長さを適用するか分かりません",
                "G43 缺少 H 字：控制器不知道应用哪个长度",
                "G43 não tem a palavra H: o controlador não sabe que comprimento aplicar",
            ],
            &[],
        ),
        Fact::LengthUnknown { h } => say(
            [
                "G43 H{0}: la tabla de longitudes no tiene la herramienta {0}",
                "G43 H{0}: die Werkzeuglängentabelle hat kein Werkzeug {0}",
                "G43 H{0} : la table des longueurs n'a pas d'outil {0}",
                "G43 H{0}: la tabella delle lunghezze non ha l'utensile {0}",
                "G43 H{0}：工具長テーブルに工具 {0} がありません",
                "G43 H{0}：刀长表中没有刀具 {0}",
                "G43 H{0}: a tabela de comprimentos não tem a ferramenta {0}",
            ],
            &[h],
        ),
        Fact::LengthOtherTool { h, tool } => say(
            [
                "G43 H{0} aplica la longitud de otra herramienta: está cargada la T{1}",
                "G43 H{0} wendet die Länge eines anderen Werkzeugs an: T{1} ist eingewechselt",
                "G43 H{0} applique la longueur d'un autre outil : T{1} est chargé",
                "G43 H{0} applica la lunghezza di un altro utensile: è caricato T{1}",
                "G43 H{0} は別の工具の長さを適用します：装着中は T{1} です",
                "G43 H{0} 应用了另一把刀具的长度：当前装载的是 T{1}",
                "G43 H{0} aplica o comprimento de outra ferramenta: está carregada a T{1}",
            ],
            &[h, tool],
        ),
        Fact::LengthNegative => say(
            [
                "G44 aplica la compensación de longitud al revés: la herramienta quedaría desviada el doble de su longitud",
                "G44 wendet die Längenkorrektur umgekehrt an: das Werkzeug läge um die doppelte Länge daneben",
                "G44 applique la correction de longueur à l'envers : l'outil serait décalé de deux fois sa longueur",
                "G44 applica la compensazione di lunghezza al contrario: l'utensile sarebbe spostato del doppio della sua lunghezza",
                "G44 は工具長補正を逆向きに適用します：工具が長さの 2 倍ずれます",
                "G44 反向应用刀长补偿：刀具会偏移两倍刀长",
                "G44 aplica a compensação de comprimento ao contrário: a ferramenta ficaria desviada o dobro do seu comprimento",
            ],
            &[],
        ),
        Fact::NoLengthAfterChange => say(
            [
                "el programa mueve en Z o corta tras un cambio de herramienta sin G43: las alturas son las de la herramienta anterior",
                "das Programm bewegt nach einem Werkzeugwechsel ohne G43 in Z oder schneidet: die Höhen gehören zum vorherigen Werkzeug",
                "le programme se déplace en Z ou coupe après un changement d'outil sans G43 : les hauteurs sont celles de l'outil précédent",
                "il programma si muove in Z o taglia dopo un cambio utensile senza G43: le altezze sono quelle dell'utensile precedente",
                "工具交換後に G43 なしで Z 方向に移動または切削します：高さは前の工具のものです",
                "换刀后未使用 G43 就进行 Z 向移动或切削：高度仍属于上一把刀具",
                "o programa move em Z ou corta após uma troca de ferramenta sem G43: as alturas são as da ferramenta anterior",
            ],
            &[],
        ),
        Fact::DeeperThanTool { depth, length } => say(
            [
                "el corte baja {0} mm bajo la superficie, más que los {1} mm de la herramienta: su portaherramientas entraría en el material",
                "der Schnitt reicht {0} mm unter die Oberfläche, mehr als die {1} mm des Werkzeugs: die Werkzeugaufnahme führe ins Material",
                "la coupe descend de {0} mm sous la surface, plus que les {1} mm de l'outil : son porte-outil entrerait dans la matière",
                "il taglio scende di {0} mm sotto la superficie, più dei {1} mm dell'utensile: il portautensile entrerebbe nel materiale",
                "切削が表面から {0} mm 下がり、工具の {1} mm を超えています：ホルダーが材料に入ります",
                "切削低于表面 {0} mm，超过刀具的 {1} mm：刀柄会进入材料",
                "o corte desce {0} mm abaixo da superfície, mais do que os {1} mm da ferramenta: o porta-ferramentas entraria no material",
            ],
            &[depth, length],
        ),
        Fact::OtherOrigin { system } => say(
            [
                "selecciona el origen de trabajo {0}: las posiciones se comprueban tal como están escritas, desde otro origen que G54",
                "es wird der Werkstücknullpunkt {0} gewählt: die Positionen werden wie geschrieben geprüft, von einem anderen Nullpunkt als G54 aus",
                "sélectionne l'origine pièce {0} : les positions sont vérifiées telles qu'écrites, depuis une autre origine que G54",
                "seleziona l'origine di lavoro {0}: le posizioni sono controllate come scritte, da un'origine diversa da G54",
                "ワーク原点 {0} を選択しています：位置は書かれたとおりに確認されますが、G54 とは別の原点からになります",
                "选择了工件原点 {0}：位置按所写内容检查，但原点与 G54 不同",
                "seleciona a origem de trabalho {0}: as posições são verificadas como estão escritas, a partir de outra origem que não a G54",
            ],
            &[system],
        ),
        Fact::OffsetCancelled { code } => say(
            [
                "{0} anula el desplazamiento de G92: la máquina puede moverse desde un origen distinto del comprobado",
                "{0} hebt die Verschiebung von G92 auf: die Maschine fährt möglicherweise von einem anderen Nullpunkt aus als dem geprüften",
                "{0} annule le décalage de G92 : la machine peut se déplacer depuis une autre origine que celle vérifiée",
                "{0} annulla lo spostamento di G92: la macchina può muoversi da un'origine diversa da quella controllata",
                "{0} は G92 のオフセットを取り消します：機械は確認した原点とは別の原点から動く可能性があります",
                "{0} 取消 G92 的偏移：机器的移动原点可能与检查时使用的不同",
                "{0} anula o desvio de G92: a máquina pode mover-se a partir de uma origem diferente da verificada",
            ],
            &[code],
        ),
        Fact::ToolChange { running: true } => say(
            [
                "se cambia la herramienta (M6) con el husillo en marcha",
                "das Werkzeug wird (M6) bei laufender Spindel gewechselt",
                "l'outil est changé (M6) avec la broche en marche",
                "l'utensile viene cambiato (M6) con il mandrino in moto",
                "スピンドルが回ったまま工具交換（M6）します",
                "主轴运转时换刀（M6）",
                "a ferramenta é trocada (M6) com a árvore em rotação",
            ],
            &[],
        ),
        Fact::ToolChange { running: false } => say(
            [
                "se cambia la herramienta (M6) estando por debajo de la superficie",
                "das Werkzeug wird (M6) unterhalb der Oberfläche gewechselt",
                "l'outil est changé (M6) alors qu'il est sous la surface",
                "l'utensile viene cambiato (M6) mentre è sotto la superficie",
                "工具が表面より下にある状態で工具交換（M6）します",
                "刀具低于表面时换刀（M6）",
                "a ferramenta é trocada (M6) quando está abaixo da superfície",
            ],
            &[],
        ),
        Fact::NoEnd => say(
            [
                "el programa no termina con M2 o M30",
                "das Programm endet nicht mit M2 oder M30",
                "le programme ne se termine pas par M2 ou M30",
                "il programma non termina con M2 o M30",
                "プログラムが M2 または M30 で終わっていません",
                "程序没有以 M2 或 M30 结束",
                "o programa não termina com M2 ou M30",
            ],
            &[],
        ),
        Fact::LaserSpot { pause: false } => say(
            [
                "el programa espera (G4) con el láser encendido a potencia constante (M3): quema un punto",
                "das Programm wartet (G4) bei eingeschaltetem Laser mit konstanter Leistung (M3): es brennt einen Punkt",
                "le programme attend (G4) avec le laser allumé à puissance constante (M3) : il brûle un point",
                "il programma attende (G4) con il laser acceso a potenza costante (M3): brucia un punto",
                "レーザーが一定出力（M3）で点灯したまま待機（G4）します：1 点が焼けます",
                "程序在激光以恒定功率（M3）开启时等待（G4）：会烧出一个点",
                "o programa espera (G4) com o laser ligado a potência constante (M3): queima um ponto",
            ],
            &[],
        ),
        Fact::LaserSpot { pause: true } => say(
            [
                "el programa hace una pausa (M0 o M1) con el láser encendido a potencia constante (M3): quema un punto",
                "das Programm pausiert (M0 oder M1) bei eingeschaltetem Laser mit konstanter Leistung (M3): es brennt einen Punkt",
                "le programme fait une pause (M0 ou M1) avec le laser allumé à puissance constante (M3) : il brûle un point",
                "il programma va in pausa (M0 o M1) con il laser acceso a potenza costante (M3): brucia un punto",
                "レーザーが一定出力（M3）で点灯したまま一時停止（M0 または M1）します：1 点が焼けます",
                "程序在激光以恒定功率（M3）开启时暂停（M0 或 M1）：会烧出一个点",
                "o programa faz uma pausa (M0 ou M1) com o laser ligado a potência constante (M3): queima um ponto",
            ],
            &[],
        ),
        Fact::LeftOn { laser: true } => say(
            [
                "el programa termina con el láser encendido: sin M5, M2 ni M30",
                "das Programm endet bei eingeschaltetem Laser: kein M5, M2 oder M30",
                "le programme se termine avec le laser allumé : ni M5, ni M2, ni M30",
                "il programma termina con il laser acceso: nessun M5, M2 o M30",
                "レーザーが点灯したままプログラムが終了します：M5、M2、M30 がありません",
                "程序结束时激光仍开启：没有 M5、M2 或 M30",
                "o programa termina com o laser ligado: sem M5, M2 nem M30",
            ],
            &[],
        ),
        Fact::LeftOn { laser: false } => say(
            [
                "el programa termina con el husillo en marcha: sin M5, M2 ni M30",
                "das Programm endet bei laufender Spindel: kein M5, M2 oder M30",
                "le programme se termine avec la broche en marche : ni M5, ni M2, ni M30",
                "il programma termina con il mandrino in moto: nessun M5, M2 o M30",
                "スピンドルが回ったままプログラムが終了します：M5、M2、M30 がありません",
                "程序结束时主轴仍在运转：没有 M5、M2 或 M30",
                "o programa termina com a árvore em rotação: sem M5, M2 nem M30",
            ],
            &[],
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::checks::{
        add_dialect_hint, add_left_on, add_origin_changes, add_spindle_speed, check, parse_program,
        Clamp, Level, Limits,
    };
    use eh3d_parser_gcode::{Dialect, InputLimits};

    fn findings_of(text: &str, limits: &Limits, laser: bool) -> Vec<Finding> {
        let (program, _) = parse_program(
            text.as_bytes(),
            Some(Dialect::Grbl),
            &InputLimits::default(),
        )
        .unwrap();
        let trace = eh3d_parser_gcode::interpret(&program);
        let mut out = check(&trace, limits);
        add_dialect_hint(&mut out, &program);
        add_spindle_speed(&mut out, &program, &trace, limits.surface_z);
        add_left_on(&mut out, &program, laser);
        add_origin_changes(&mut out, &program, limits);
        out
    }

    #[test]
    fn a_finding_is_told_in_each_of_the_eight_languages() {
        let limits = Limits {
            table: Some((10.0, 10.0)),
            min_z: Some(-2.0),
            max_feed_mm_min: Some(100.0),
            max_plunge_mm_min: Some(50.0),
            end_z: Some(5.0),
            require_end: true,
            clamps: vec![Clamp {
                x0: 4.0,
                y0: -1.0,
                x1: 5.0,
                y1: 1.0,
                height_mm: 8.0,
            }],
            ..Limits::default()
        };
        // every check at least once: a rapid into the board, cuts with the spindle off and no feed, fast feeds, a plunge, too deep, off the table, over a clamp, a low end
        let spindle = "G21 G90\nG0 Z-0.5\nG1 X1\nG1 X2 F500\nG1 Z-3 F200\nG0 Z2\nG0 X20\nM3 S100\nG1 Z1 F50\nM104 S200\n";
        let laser = "G21 G90\nM3 S100\nG4 P1\nM0\nG1 X1 F50\n";
        let mut all = findings_of(spindle, &limits, false);
        all.extend(findings_of(laser, &Limits::default(), true));
        for speed in ["G21 G90\nM3\nG1 Z-1 F50\n", "G21 G90\nM3 S0\nG1 Z-1 F50\n"] {
            all.extend(findings_of(speed, &Limits::default(), false));
        }
        all.extend(findings_of(
            "G21 G90\nG55\nG92.1\nG0 Z1\nM2\n",
            &limits,
            false,
        ));
        assert!(all
            .iter()
            .any(|f| matches!(f.fact, Some(Fact::OtherOrigin { .. }))));
        assert!(all
            .iter()
            .any(|f| matches!(f.fact, Some(Fact::OffsetCancelled { .. }))));
        assert!(all.len() >= 12, "{all:#?}");
        assert!(all.iter().any(|f| f.level == Level::Alert));
        for f in &all {
            assert!(f.fact.is_some(), "no fact for {}", f.message);
            assert_eq!(finding_words(f, Lang::En), f.message);
            for lang in Lang::ALL.into_iter().filter(|l| *l != Lang::En) {
                let words = finding_words(f, lang);
                assert!(
                    words != f.message && !words.contains('{'),
                    "{lang:?}: {words} for {}",
                    f.message
                );
            }
        }
    }

    #[test]
    fn a_finding_of_the_tools_is_told_in_each_of_the_eight_languages() {
        let mut machining = crate::checks::Machining::default();
        machining.cutters.push((1, 6.0));
        machining.lengths.push((1, 1.0));
        machining.lengths.push((2, 30.0));
        let mut all = Vec::new();
        for text in [
            "G21 G90\nT1 M6\nG1 Z-2 F100\nG43 H7\nG43\nG43 H2\nG44 H1\nM2\n",
            "G21 G90\nG41 D9 G1 X5 F100\nM2\n",
        ] {
            let program = eh3d_parser_gcode::parse(text, Dialect::Grbl);
            let followed = crate::checks::follow(&program, false, &machining);
            crate::checks::add_machining(&mut all, &program, &followed, 0.0, &machining);
        }
        assert!(all.len() >= 7, "{all:#?}");
        for f in &all {
            assert_eq!(finding_words(f, Lang::En), f.message);
            for lang in Lang::ALL.into_iter().filter(|l| *l != Lang::En) {
                let words = finding_words(f, lang);
                assert!(
                    words != f.message && !words.contains('{'),
                    "{lang:?}: {words} for {}",
                    f.message
                );
            }
        }
    }

    #[test]
    fn a_finding_with_no_fact_keeps_its_message() {
        let f = Finding {
            line: 1,
            level: Level::Warning,
            message: "as it is".into(),
            fact: None,
        };
        assert_eq!(finding_words(&f, Lang::Ja), "as it is");
    }

    #[test]
    fn the_numbers_of_the_english_message_are_in_every_translation() {
        let limits = Limits {
            max_feed_mm_min: Some(100.0),
            ..Limits::default()
        };
        let all = findings_of("G21 G90\nM3 S1\nG1 X1 F500\nM2\n", &limits, false);
        let feed = all
            .iter()
            .find(|f| matches!(f.fact, Some(Fact::FeedAbove { .. })))
            .unwrap();
        for lang in Lang::ALL {
            let words = finding_words(feed, lang);
            assert!(words.contains("500") && words.contains("100"), "{words}");
        }
    }
}
