import type { Colour, StepMark, Technique } from "../engine/hint";
import type { Beside, Blocker, Broken, Gain, Messages } from "./types";

/* The Japanese texts. This file stands alone: all that it imports is types. */

/** The number of a round of a what-if, as it stands on the marks in the picture. */
const round = (index: number) => "①②③④⑤⑥⑦⑧⑨"[index] ?? `${index + 1}.`;

const BESIDE: Record<Beside, string> = {
  above: "上",
  below: "下",
  left: "左",
  right: "右",
};

const BLOCKERS: Record<Blocker, string> = {
  frame: "盤面の端",
  wall: "壁",
  black: "黒マス",
  cross: "×",
};

/** 「壁と×」; the order is that of `BLOCKERS`. */
const blockersText = (blockers: readonly Blocker[]) =>
  (Object.keys(BLOCKERS) as Blocker[])
    .filter((kind) => blockers.includes(kind))
    .map((kind) => BLOCKERS[kind])
    .join("と");

const COLOUR: Record<Colour, string> = { dark: "濃い", light: "薄い" };

const markText = (mark: StepMark) => (mark === "line" ? "線" : "×");

/** 「線が2本」「線が1本と×が2か所」 */
const marksText = (lines: number, crosses: number) =>
  [
    ...(lines === 0 ? [] : [`線が${lines}本`]),
    ...(crosses === 0 ? [] : [`×が${crosses}か所`]),
  ].join("と");

/** 「まちがっている線が1本、×が2か所あります」 */
const wrongText = (lines: number, crosses: number) =>
  `まちがっている${[
    ...(lines === 0 ? [] : [`線が${lines}本`]),
    ...(crosses === 0 ? [] : [`×が${crosses}か所`]),
  ].join("、")}あります`;

/** What `count` places all are. */
const placesText = (count: number) =>
  count === 1
    ? "そこが線です"
    : count === 2
      ? "その両方が線です"
      : "その全部が線です";

const brokenText = (broken: Broken): string => {
  switch (broken.kind) {
    case "too-many-lines":
      return `枠で囲んだ${broken.cell}のマスに、線が${broken.lines}本入ってしまいます`;
    case "too-few-sides":
      return broken.left === 0
        ? `枠で囲んだ${broken.cell}のマスは、通れる辺がなくなります`
        : `枠で囲んだ${broken.cell}のマスは、通れる辺が1本だけになり、輪が通り抜けられません`;
    case "count-exceeded":
      return (
        `${broken.line}を、` +
        (broken.before === 0
          ? ""
          : `もう引いてある${broken.before}回（図で光っている線）と合わせて`) +
        `${broken.drawn}回横切ることになり、数字より多くなってしまいます`
      );
    case "count-out-of-reach": {
      const { line, drawn, open } = broken;
      const left =
        open === 0
          ? `線が${drawn === 0 ? "ないまま" : `${drawn}本だけで`}、横切れる場所がもう残っておらず`
          : drawn === 0
            ? `線がまだなく、横切れる場所も${open}か所だけになり`
            : `線が${drawn}本、まだ横切れる場所が${open}か所だけになり`;
      return `${line}は、${left}、数字に足りません`;
    }
    case "early-loop":
      return `赤で示した${broken.cells}マスだけで輪が閉じてしまい、残りの${broken.missed}マスを通れません`;
  }
};

const NAMES: Record<Technique, string> = {
  "full-cell": "線が2本のマス",
  "two-open-sides": "通れる辺が2本だけ",
  "no-early-loop": "早すぎる輪",
  "line-count": "数がちょうど合う",
  "row-count": "行・列の数え上げ",
  "ways-through": "マスの通り方",
  "two-ways-in": "出入口は2つ",
  "line-colours": "市松の数え上げ（格子線）",
  "area-colours": "市松の数え上げ（範囲）",
  "what-if": "仮定",
  "deep-what-if": "仮定（深読み）",
};

export const ja: Messages = {
  title: "Zebra Loop",
  howToPlay: "遊び方",
  newPuzzle: "新しい問題",
  nextPuzzle: "次の問題",
  board: (n) => `盤面（${n}×${n}）`,
  tallyNote: "「2/4」のような表示は、4回のうち2回横切ったという意味です。",

  size: "サイズ",
  difficulty: "難易度",
  difficulties: {
    easy: "やさしい",
    medium: "ふつう",
    hard: "むずかしい",
    expert: "エキスパート",
    master: "マスター",
  },
  seed: "シード",
  seedRandom: "ランダム",
  generate: "問題を作る",
  generating: "作成中…",
  seedOf: (seed) => `シード：${seed}`,
  lastSeed: (seed) => `前回のシード：${seed}`,
  seedInvalid:
    "シードは 0 から 18446744073709551615 までの整数です。空欄にするとランダムに決まります。",
  generateFailed:
    "問題を作れませんでした。もう一度試すか、ページを読み込み直してください。",
  notExact: (asked, has) =>
    `このシードでは「${asked}」の問題が見つかりませんでした。この問題は「${has}」です。`,

  autoCrosses: "×を自動でつける",
  autoCrossesNote:
    "薄い×は自動でついたものです。線が2本入ったマスの残りの辺につきます。",

  undo: "元に戻す",
  redo: "やり直す",
  reset: "リセット",
  check: "チェック",
  hint: "ヒント",
  used: (times) => `${times}回使いました`,

  help: "ドラッグで線を引きます（そのまま戻ると取り消せます）。マスとマスの境目をクリック（タップ）すると×がつきます。線も×も、もう一度同じ操作をすると消えます。",
  helpTouch:
    "なぞって線を引きます（そのまま戻ると取り消せます）。マスとマスの境目をタップすると×がつきます。線も×も、もう一度同じ操作をすると消えます。",
  solved: "クリア！",
  resetDone: "盤面をリセットしました。「元に戻す」を押すと、線と×が戻ります。",
  resetTitle: "盤面をリセットしますか？",
  resetMessage: "線と×がすべて消えます。「元に戻す」を押すと戻ります。",
  leaveTitle: "新しい問題に移りますか？",
  leaveMessage: "この盤面の線と×は失われます。",
  leaveConfirm: "新しい問題へ",
  cancel: "キャンセル",
  checkNone: "いまのところ、まちがいはありません。",
  checkSome: (lines, crosses) =>
    `まちがっている${[
      ...(lines === 0 ? [] : [`線が${lines}本`]),
      ...(crosses === 0 ? [] : [`×が${crosses}か所`]),
    ].join("、")}あります。点線の丸で囲んであります。`,
  noHint: "この盤面に出せるヒントはありません。",
  showWhy: "理由を見る",
  apply: "書き込む",
  takeOff: "消す",
  loopBroken:
    "輪はできていますが、ルールに合わないところがあります（赤で表示）。",

  splitLead: (line) => `${line}の色ごとの内訳：`,
  splitKind: (vertical, dark) =>
    `${vertical ? "左" : "上"}が${dark ? "濃い" : "薄い"}マス：`,

  ruleBroken: "赤はルール違反の印です。",
  ruleCrowded: () => "赤いマスの線が多すぎます（2本までです）。",
  ruleEarly: "すべてのマスを通る前に輪が閉じています。",
  ruleNumberOver: () => "数字より多く横切っている格子線があります。",
  ruleNumberShort: () => "場所が足りず、数字に届かない格子線があります。",
  sentenceGap: "",
  nameGap: "：",

  aboutTechnique: (name) => `「${name}」の説明`,

  close: "閉じる",
  gotIt: "わかりました",
  contents: "目次",
  rules: {
    title: "ルール",
    loop: "すべてのマスをちょうど1回ずつ通る、1本の輪を描きます（黒マスのある盤面では、黒マスだけは通りません）。線はマスの中心から、上下左右のとなりのマスの中心へ進みます。",
    wall: "壁（太線）は越えられません。",
    count:
      "盤面の外の数字は、その位置にある格子線（盤面の端から端まで続くマスの境目の線）を輪が横切る回数です。",
    noCount: "数字のない格子線は、何回横切ってもかまいません。",
    unique: "どの問題にも解答は1つだけで、理詰めで解けます。",
    checkerboard:
      "マスの濃淡（市松模様）はルールではありません。数えるときの目印で、むずかしい問題の手筋で使います。",
    example: "壁が1つ、数字が5つある問題",
    exampleSolved:
      "その解答。輪は、4の格子線を4か所で、6の格子線を6か所すべてで横切っています",
    black:
      "黒マスのある盤面もあります。その場合は、黒マス以外のすべてのマスをちょうど1回ずつ通ります。黒マスには入れません。",
    blackExample: "黒マスが2つある問題の解答",
  },
  controls: {
    title: "操作",
    line: "線を引く",
    lineText:
      "指でなぞるか、マウスでドラッグして、マスからマスへ線を引きます。そのまま来た道を戻ると、戻ったぶんだけ取り消せます。×の上にも引けます。",
    erase: "線を消す",
    eraseText:
      "いったん離してから、引いた線をもう一度なぞると消えます。辺（マスとマスの境目）をタップ（クリック）すると、そこの線だけが消えます。なぞった道のすべてに線があるときだけ消えます。線のない辺が1つでもまじっていれば、そこに線を引き、ほかの線はそのまま残します。消すときも、来た道を戻ると、戻ったぶんだけ取り消せます。",
    cross: "×をつける",
    crossText:
      "辺をタップ（クリック）すると、「輪はここを横切らない」という印の×がつきます。もう一度タップすると消えます。マウスの右クリックなら、線のある辺も×に変えられます。",
    autoCross: "自動の×",
    autoCrossText:
      "線が2本入ったマスの残りの辺には、薄い×が自動でつきます。「×を自動でつける」のスイッチで切り替えられます。",
    tally: "数字のそばの 2/4",
    tallyText:
      "4回のうち、いま2回分の線が引いてあるという意味です。回数がそろうと、数字が薄くなります。",
    split: "盤面の外の数字",
    splitText:
      "数字をクリック（タップ）すると、横切る回数がマスの色でどう分かれるかを表示します。●は格子線の左（行の間の線なら上）が濃いマスの場所、○は薄いマスの場所です。もう一度クリックすると閉じます。",
    red: "赤い表示",
    redText:
      "ルールに合っていないところです。線が3本以上入ったマス（マスとその線が赤くなります）、すべてのマスを通る前に閉じた輪、もう回数を合わせられない数字が赤くなります。線の行く手をふさぐ壁や黒マスも、一瞬赤く光ります。",
    undoText:
      "1手ずつ戻したり、やり直したりします。ひと続きになぞった線は、まとめて1手です。",
    resetText: "線と×をすべて消します。「元に戻す」を押すと戻ります。",
    checkText:
      "いまある線と×を解答と比べます。まちがっているもの（解答にない線と、輪が通るはずの辺につけた×）は、点線の丸で囲まれます。まだ何もかいていない辺のことは教えません。",
    hintText:
      "いまの盤面から理屈で決まる次の一手のうち、いちばんやさしいものを教えます。はじめは、見る場所だけを示します。「理由を見る」か、もう一度「ヒント」を押すと、理由と、そこから決まる線や×を示し、「書き込む」でそれを盤面に書き込めます。まちがった線や×があるときは、代わりにそれを知らせます。ヒントの上にある手筋の名前を押すと、「手筋」にあるその説明が開きます。「チェック」と「ヒント」のボタンについている小さな数字は、この問題で使った回数です。",
    keys: "キーボード",
    keysText:
      "キーボードだけでも遊べます。先に盤面をクリックするか、Tab キーで盤面に移ってください。キーで操作しているあいだは、いまいるマスの四隅に印が出ます。",
    moveKeys: "矢印キー",
    moveKeysText:
      "となりのマスに移ります。壁の向こうにも、黒マスにも移れます。",
    lineKeys: "Shift + 矢印キー",
    lineKeysText:
      "となりのマスへ線を引いて、そこに移ります。すでに線があるときは、その線を消して移ります。",
    crossKeys: "X のあとに矢印キー",
    crossKeysText:
      "その方向の辺に×をつけます。すでに×か線があるときは、それを消します。X を押すとマスの中に矢印が出て、方向を待ちます。Esc でやめられます。",
    splitKeys: "C のあとに矢印キー",
    splitKeysText:
      "そのマスのその方向にある格子線の数字を、数字をクリックしたときと同じように、色ごとの内訳に分けます。もう一度同じ操作をすると閉じます。C を押すとマスの中に矢印が出て、方向を待ちます。Esc でやめられます。",
    escapeKeys: "Esc キー",
    escapeKeysText: "開いているヒントを閉じます。",
    undoKeys: "キーで元に戻す・やり直す",
    undoKeysText:
      "Ctrl+Z で元に戻し、Ctrl+Y か Shift+Ctrl+Z でやり直します（Mac では Cmd+Z と Shift+Cmd+Z）。",
  },
  speech: {
    help: "矢印キーでマスを移動します。Shift を押しながら矢印キーを押すと、となりのマスへ線を引きます。線があれば消します。X のあとに矢印キーを押すと、その方向の辺に×をつけます。×があれば消します。Ctrl+Z で元に戻します。",
    helpSplit:
      "C のあとに矢印キーを押すと、その方向の格子線の数字を色ごとの内訳に分けます。もう一度で閉じます。",
    counts: "盤面の外の数字：",
    countBetweenColumns: (left, count) =>
      `${left}列と${left + 1}列の間は${count}。`,
    countBetweenRows: (upper, count) =>
      `${upper}行と${upper + 1}行の間は${count}。`,

    cell: (row, column) => `${row}行${column}列。`,
    blackCell: "黒マス。",
    dirs: { N: "上", E: "右", S: "下", W: "左" },
    comma: "・",
    and: "・",
    lines: (_, where) => `線：${where}。`,
    crosses: (_, where) => `×：${where}。`,
    walls: (_, where) => `壁：${where}。`,
    blackCells: (_, where) => `黒マス：${where}。`,
    edges: (_, where) => `盤面の端：${where}。`,

    lineDrawn: (where) => `${where}に線を引きました。`,
    lineErased: (where) => `${where}の線を消しました。`,
    crossSet: (where) => `${where}に×をつけました。`,
    crossErased: (where) => `${where}の×を消しました。`,
    undone: "元に戻しました。",
    redone: "やり直しました。",
    splitEnded: "内訳を閉じました。",
    crossWaits: "×をつける辺を矢印キーで選んでください。",
    crossCancelled: "×をつけるのをやめました。",
    splitWaits: "内訳を見る格子線を矢印キーで選んでください。",
    splitCancelled: "内訳を見るのをやめました。",
    noCell: (where) => `${where}にマスはありません。`,
    wallInTheWay: (where) => `できません。${where}は壁です。`,
    blackInTheWay: (where) => `できません。${where}は黒マスです。`,
    inBlackCell: "できません。ここは黒マスです。",
    noSplit: "その方向の格子線には、内訳に分けられる数字がありません。",
  },

  hints: {
    names: NAMES,

    cell: (row, column) => `${row}行${column}列`,
    sideInRow: (row, left) => `${row}行目の${left}列目と${left + 1}列目の間`,
    sideInColumn: (column, upper) =>
      `${column}列目の${upper}行目と${upper + 1}行目の間`,
    lineBetweenColumns: (left) => `${left}列目と${left + 1}列目の間の格子線`,
    lineBetweenRows: (upper) => `${upper}行目と${upper + 1}行目の間の格子線`,
    lineWithCountAt: (vertical, count, index) => {
      const unit = vertical ? "列" : "行";
      return `数字${count}の格子線（${index}${unit}目と${index + 1}${unit}目の間）`;
    },
    row: (column, number) => `${number}${column ? "列" : "行"}目`,
    rectangle: (top, bottom, left, right) => {
      const span = (what: string, from: number, to: number) =>
        from === to ? `${from}${what}目` : `${from}〜${to}${what}目`;
      return `${span("行", top, bottom)}の${span("列", left, right)}`;
    },
    part: (cells) => `${cells}マス`,

    pointers: {
      cell: (cell) => `光っているマス（${cell}）を見てください。`,
      chain: (from, to) =>
        `光っているひとつながりの線と、その両端（${from}と${to}のマス）を見てください。`,
      line: (line) => `${line}を見てください。`,
      row: (row, _, beside) =>
        `${row}と、その${beside.map((side) => BESIDE[side]).join("")}の格子線を見てください。`,
      waysThrough: (cell) =>
        `光っているマス（${cell}）を見てください。まだ通れる辺は、どこへつながっているでしょうか。`,
      part: (cells) =>
        `光っている${cells}マスを見てください。輪はどこから出入りできるでしょうか。`,
      half: (line, half) =>
        `${line}を見てください。その${BESIDE[half]}側にある濃いマスと薄いマスを数えてみましょう。`,
      area: (area) =>
        `枠で囲んだ範囲（${area}）を見てください。濃いマスと薄いマスを数えてみましょう。`,
      side: (side, assumed, deep) =>
        `「?」の辺（${side}）を見てください。ここが${markText(assumed)}だと仮定して、決まるところを順にうめていきます。` +
        (deep
          ? "何段階か進むと、ルールに反するところが出ます。"
          : "すると、すぐにルールに反するところが出ます。"),
    },

    fullCell: (cell, open) =>
      `${cell}のマスには、もう線が2本入っています。輪はどのマスも1回しか通らないので、残りの辺（${open}本）は×です。`,

    twoOpenSides: (cell, blockers, open) => {
      const because = blockersText(blockers);

      return (
        `${cell}のマスには、通れる辺が2本しかありません` +
        (because === "" ? "。" : `（${because}がある方向へは進めません）。`) +
        "輪はその両方を通るので、" +
        (open === 1
          ? "まだ決まっていないほうの辺も線です。"
          : "2本とも線です。")
      );
    },

    noEarlyLoop: (side, cells, missed) =>
      `光っている線は${cells}マスをつないでいて、その両端がとなり合っています。その間（${side}）に線を引くと、残りの${missed}マスを通らないまま輪が閉じてしまいます。だから、この辺は×です。`,

    lineCount: (line, count, { drawn, open, case: end }) => {
      if (end === "reached") {
        return (
          (count === 0
            ? `輪は${line}を一度も横切りません。`
            : `輪は${line}を、もう数字のとおり${drawn}回横切っています。`) +
          `だから、この格子線の残りの場所（${open}か所）は×です。`
        );
      }
      return (
        (drawn === 0
          ? `輪は${line}を${count}回横切ります。`
          : `輪は${line}を、いま${drawn}回横切っていて、あと${count - drawn}回必要です。`) +
        `まだ横切れる場所もちょうど${open}か所なので、${placesText(open)}。`
      );
    },

    rowCount: ({
      row,
      column,
      cells,
      black,
      crossed,
      joins,
      drawn,
      open,
      case: end,
    }) => {
      const name = column ? "列" : "行";
      const crossings = crossed.map(([, count]) => count ?? 0);
      const outside = crossings[0] + crossings[1];
      const [[first, before], [second, after]] = crossed.map(
        ([beside, count]) =>
          [
            count === null
              ? `盤面の${BESIDE[beside]}の端`
              : `${BESIDE[beside]}の格子線`,
            count ?? 0,
          ] as const,
      );
      const over =
        before === 0
          ? `${first}を横切らず、${second}を${after}回横切る`
          : after === 0
            ? `${first}を${before}回横切り、${second}は横切らない`
            : `${first}を${before}回、${second}を${after}回横切る`;
      return (
        `${row}の${cells}マス${black ? "（黒マスは数えません）" : ""}には線が2本ずつ入るので、線の端が全部で${2 * cells}個あります。` +
        `輪は${over}ので、そのうち${outside}個は外へ出る線の端です。` +
        (joins === 0
          ? `これで全部なので、${name}の中には線がありません。`
          : `残りの${2 * cells - outside}個は${name}の中の線の端で、1本に2個ずつなので、線は${joins}本です。`) +
        (end === "reached"
          ? (joins === 0
              ? "だから、"
              : `その${joins}本はもう引いてあるので、`) +
            `${name}の中の残りの場所（${open}か所）は×です。`
          : (drawn === 0
              ? "引ける場所も"
              : `いま${drawn}本あり、あと${joins - drawn}本必要で、引ける場所も`) +
            `ちょうど${open}か所なので、${placesText(open)}。`)
      );
    },

    waysThrough: (cell, cells, missed) =>
      `${cell}のマスで、まだ通れる辺は3本です。そのうち2本は、光っているひとつながりの線の両端につながっています。その両方を通ると、${cells}マスだけで輪が閉じてしまい、残りの${missed}マスを通れません。残りの1本は必ず通るので、線です。`,

    twoWaysIn: (cells, others, open) =>
      `光っている${cells}マスと残りの${others}マスをつなぐ辺は、2本しかありません。輪は片方から入って、もう片方から出るしかないので、` +
      (open === 1 ? "まだ決まっていないほうの辺も線です。" : "2本とも線です。"),

    lineColours: ({
      line,
      count,
      half,
      dark,
      light,
      black,
      colour,
      need,
      drawn,
      open,
      case: end,
    }) => {
      const surplus = Math.abs(dark - light);
      const more = COLOUR[dark > light ? "dark" : "light"];
      const name = COLOUR[colour];
      const at =
        colour === "dark" ? [need, count - need] : [count - need, need];
      // The picture has a halo on the crossings of the colour that are drawn.
      const glow = "（図で光っている線）";
      return (
        `${line}の${BESIDE[half]}側には、濃いマスが${dark}個、薄いマスが${light}個あります${black ? "（黒マスは数えません）" : ""}。` +
        "どのマスにも線は2本入り、この中のマスどうしを結ぶ線は、濃いマスと薄いマスを1個ずつつなぎます。" +
        (surplus === 0
          ? "濃いマスと薄いマスが同じ数なので、濃いマスから横切る回数と、薄いマスから横切る回数も同じです。"
          : `${more}マスが${surplus}個多いので、${more}マスから横切る回数のほうが${2 * surplus}回多くなります。`) +
        `つまり、${count}回のうち、濃いマスからが${at[0]}回、薄いマスからが${at[1]}回です。` +
        (end === "reached"
          ? (need === 0
              ? "だから、"
              : `${name}マスからの${drawn}回${glow}はもう引いてあるので、`) +
            `${name}マスから横切る残りの場所（${open}か所）は×です。`
          : (drawn === 0
              ? `${name}マスからまだ横切れる場所も`
              : `${name}マスからは、いま${drawn}回横切っていて${glow}、あと${need - drawn}回必要です。${name}マスからまだ横切れる場所も`) +
            `ちょうど${open}か所なので、${placesText(open)}。`)
      );
    },

    areaColours: (area, { dark, light, black }, leaving) => {
      const surplus = Math.abs(dark - light);
      const more = COLOUR[dark > light ? "dark" : "light"];
      const { dark: atDark, light: atLight } = leaving;
      const once = surplus === 0 && atDark.drawn === 0 && atLight.drawn === 0;
      /** What crosses the frame at the cells of one colour, and what that can become. */
      const soFar = (colour: Colour) => {
        const { drawn, open } = leaving[colour];
        const from = `${COLOUR[colour]}マスからは、`;
        if (open === 0) {
          return drawn === 0
            ? `${from}枠を越える線も未定の辺もありません。`
            : `${from}${drawn}本が枠を越えていて、未定の辺はありません。`;
        }
        return drawn === 0
          ? `${from}枠を越える線がまだなく、未定の辺が${open}本なので、多くても${open}本です。`
          : `${from}いま${drawn}本が枠を越えていて、未定の辺が${open}本なので、` +
              (open === 1
                ? `${drawn}本か${drawn + 1}本です。`
                : `${drawn}〜${drawn + open}本です。`);
      };
      const decided = (["dark", "light"] as const).flatMap((colour) => {
        const { case: end } = leaving[colour];
        return end === null
          ? []
          : [
              `${COLOUR[colour]}マスの未定の辺は${end === "reached" ? "×" : "線"}`,
            ];
      });
      // The picture has a halo on every line that crosses the frame.
      const glow =
        atDark.drawn + atLight.drawn === 0
          ? ""
          : "枠を越えている線は、図で光っています。";
      return (
        `枠で囲んだ範囲（${area}）には、濃いマスが${dark}個、薄いマスが${light}個あります${black ? "（黒マスは数えません）" : ""}。` +
        "中の線は濃いマスと薄いマスをつなぐので、" +
        (surplus === 0
          ? "濃いマスから外へ出る線と薄いマスから外へ出る線は同じ本数です。"
          : `外へ出る線は、${more}マスからのほうが${2 * surplus}本多くなります。`) +
        (once ? "輪は必ず出入りするので、どちらも1本以上です。" : "") +
        `${glow}${soFar("dark")}${soFar("light")}` +
        (surplus === 0
          ? `同じ本数になるのは、どちらも${atDark.need}本のときだけです。`
          : `${more}マスからのほうが${2 * surplus}本多くなるのは、濃いマスからが${atDark.need}本、薄いマスからが${atLight.need}本のときだけです。`) +
        `だから、${decided.join("、")}です。`
      );
    },

    whatIf: (side, assumed, rounds, broken) => {
      const gain = ({ technique, lines, crosses, line, place }: Gain) =>
        (line === undefined ? "" : `${line}の`) +
        `「${NAMES[technique]}」で${marksText(lines, crosses)}` +
        (place === undefined ? "" : `（${place}）`);
      return [
        `「?」の辺（${side}）が${markText(assumed)}だと仮定します。` +
          (rounds.length === 0
            ? ""
            : "すると、番号の順に次のように決まります。"),
        ...rounds.map(
          (gains, i) => `${round(i)} ${gains.map(gain).join("、")}。`,
        ),
        `${rounds.length === 0 ? "すると、それだけで" : "その結果、"}赤いところでルールに反します。${brokenText(broken)}。`,
        `だから、「?」の辺は${markText(assumed === "line" ? "cross" : "line")}です。`,
      ].join("\n");
    },

    mistakesName: "まちがいがあります",
    mistakes: (lines, crosses) =>
      `${wrongText(lines, crosses)}（点線の丸で囲んであります）。先に消しておきましょう。`,
    revealName: "使える手筋がありません",
    reveal: (side, mark) =>
      `ここからは、どの手筋を使っても先へ進めません。代わりに、解答の${markText(mark)}を1つだけお見せします（${side}）。`,
    solvedName: "完成",
    solved: "輪は完成しています。",

    techniquesTitle: "手筋",
    techniquesIntro:
      "ヒントに出てくる手筋です。どの問題も、その難易度までの手筋だけで解けます。いちばんやさしい問題なら、はじめの4つで足ります。",
    techniquesList: "難易度ごとの手筋",
    techniquesPictures:
      "図の黄色く光っているところがヒントで見る場所で、黄色い線や×が、そこから決まるものです。",
    lessons: {
      "full-cell": [
        "輪はどのマスも1回しか通りません。線が2本入ったマスはもう完成なので、残りの辺はすべて×になります。「×を自動でつける」をオンにしておくと、この×は自動でつきます。",
      ],
      "two-open-sides": [
        "盤面の端・壁・黒マス・×がある方向へは進めません。通れる辺が2本しか残っていないマスは、その2本とも線になります。まずは四隅を見てみましょう。",
      ],
      "no-early-loop": [
        "輪を早く閉じすぎてはいけません。ひとつながりの線の両端がとなり合っているとき、そのあいだの辺は×です（その1本で輪全体が完成する場合を除きます）。",
      ],
      "line-count": [
        "数字と同じ回数だけ横切った格子線は、もうほかの場所では横切れません。残りの場所はすべて×です。",
        "逆に、まだ横切れる場所の数が、足りない回数とちょうど同じなら、輪はその全部で横切ります。",
        "壁のある場所や、黒マスに接する場所は横切れないので、場所の数には入れません。",
      ],
      "row-count": [
        "ここでは、となり合う2マスを結ぶ線を「1本」と数えます。どのマスにも線は2本入るので、行（または列）にある線の端の数は、黒マス以外のマスの数の2倍です。",
        "両側の格子線を1回横切るたびに、この端を1個使います。残った端は行の中の線のもので、線1本に2個ずつあるので、行の中に線が何本あるかがわかります。",
        "両側の格子線に数字があるときに使えます（盤面の端は0回と数えます）。本数がわかれば、格子線の数字と同じように数えます。その本数がもう引いてあれば残りの場所は×で、足りない本数と引ける場所の数が同じなら、その全部が線です。",
      ],
      "ways-through": [
        "まだ線がなく、通れる辺が3本あるマスを探します。そのうち2本がひとつながりの線の両端につながっていたら、その両方を通ることはできません。輪が早く閉じてしまうからです。だから、残りの1本は必ず線になります。",
      ],
      "two-ways-in": [
        "盤面のある部分が残りの部分と2本の辺でしかつながっていないとき、輪は片方から入ってもう片方から出るしかないので、その2本は線になります。壁・黒マス・×でほとんど囲まれた部分を探してみましょう。",
      ],
      "line-colours": [
        "マスは市松模様に色分けされていて、どの線も濃いマスと薄いマスをつなぎます。",
        "数字のある格子線を1本選び、その片側にあるマスだけを見ます。どのマスにも線の端は2個あります。片側のマスどうしを結ぶ線は、濃いマスの端と薄いマスの端を1個ずつ使います。残った端は、格子線を横切る線のものです。つまり、横切る線はどれも、片側の濃いマスか薄いマスのどちらかから出ています。",
        "片側の濃いマスと薄いマスが同じ数なら、残る端の数も同じなので、濃いマスから横切る回数と、薄いマスから横切る回数は同じです。どちらかの色のマスが1個多ければ、その色のマスから横切る回数が、もう一方より2回多くなります。",
        "あとは、格子線の上の場所を色ごとに数えます。片方の色のマスからの回数がもう引いてあれば、その色のマスから横切れる残りの場所は×です。足りない回数と残りの場所の数が同じなら、その全部が線です。",
      ],
      "area-colours": [
        "同じ数え方は、盤面のどんな範囲にも使えます。範囲の中の濃いマスと薄いマスが同数なら、濃いマスから外へ出る線と、薄いマスから外へ出る線は同じ本数です。濃いマスが1個多ければ、濃いマスからのほうが2本多く、2個多ければ4本多くなります。",
        "輪郭のほとんどがもう線か×で決まっていて、未定の辺が1〜2本だけ残っている範囲で役に立ちます。小さなブロックや、数字のある2本の格子線にはさまれた行で試してみましょう。",
      ],
      "what-if": [
        "ある辺を線（または×）だと仮定して、やさしい手筋で決まるところをうめていきます。すぐにルールに反するところが出たら、その辺は仮定の逆です。まわりがたくさん決まりそうな辺で試してみましょう。",
        "このヒントの図では、番号のついた点線と×は、仮に置いてみたものです。番号は決まっていく順番で、ルールに反するところへたどり着くのに必要なものだけを出しています。赤いところが、最後にルールに反する場所です。「書き込む」を押しても、これらは盤面に入りません。入るのは、「?」の辺の仮定の逆（線なら×、×なら線）だけです。",
      ],
      "deep-what-if": [
        "考え方は「仮定」と同じですが、決まるところをうめる作業を3〜4回くり返して、ようやくルールに反するところが出ます。ほかの手筋では進めないときの最後の手段で、必要になるのは、いちばんむずかしい問題だけです。",
      ],
    },
    splitLesson:
      "数字をクリック（タップ）すると、この数え上げを代わりにしてくれます。格子線の左側（横の線なら上側）のマスについて、濃いマスから何回、薄いマスから何回横切るか、そのうち何回がもう引いてあるかを表示し、それぞれの場所に印をつけます。",
  },
};
