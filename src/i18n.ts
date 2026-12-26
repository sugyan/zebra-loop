import type { Dir } from "./grid";
import type { Difficulty } from "./types";
import { MAX_SEED } from "./utils/seed";

/** The languages of the player. */
export type Lang = "en" | "ja";

/** The language of the browser where the player speaks it, else English. */
export function browserLang(): Lang {
  const language = typeof navigator === "undefined" ? "" : navigator.language;
  return language?.toLowerCase().startsWith("ja") ? "ja" : "en";
}

/** Everything the player says, in one language. */
export interface Texts {
  title: string;
  howToPlay: string;
  newPuzzle: string;
  /** The button beside "Solved!". */
  nextPuzzle: string;
  /** The accessible name of the board. */
  board: (n: number) => string;
  /** How to read the tally of a count. */
  tallyNote: string;

  size: string;
  difficulty: string;
  difficulties: Record<Difficulty, string>;
  seed: string;
  /** What stands in the field for the seed while it is empty. */
  seedRandom: string;
  generate: string;
  generating: string;
  /** The seed of the puzzle on the board, and that of the one before. */
  seedOf: (seed: string) => string;
  lastSeed: (seed: string) => string;
  seedInvalid: string;
  generateFailed: string;
  /**
   * The puzzle has another difficulty than the one asked for. The names of both
   * come as `difficulties` has them.
   */
  notExact: (asked: string, has: string) => string;

  autoCrosses: string;
  autoCrossesNote: string;

  undo: string;
  redo: string;
  reset: string;
  check: string;
  hint: string;
  /** How many times Check or Hint was used. */
  used: (times: number) => string;

  /** How to draw, with a mouse and with a finger. */
  help: string;
  helpTouch: string;
  solved: string;
  resetDone: string;
  /** The questions before Reset and before the puzzle is left. */
  resetTitle: string;
  resetMessage: string;
  leaveTitle: string;
  leaveMessage: string;
  leaveConfirm: string;
  cancel: string;
  checkNone: string;
  /** How many lines and how many crosses on the board are wrong. */
  checkSome: (lines: number, crosses: number) => string;
  /** The engine has no hint, or fails. */
  noHint: string;
  /** The buttons of a hint: on to its reason, set its marks, erase mistakes. */
  showWhy: string;
  apply: string;
  takeOff: string;
  /** The loop is closed, and is not the solution. */
  loopBroken: string;

  /**
   * How the count of a grid line is shared between its places after a dark cell
   * and those after a light one. `splitLead` names the grid line for whoever
   * does not see the board, where the band shows it; it gets the name as a
   * hint has it, which begins with a small letter in English. `splitKind` is what stands
   * between the mark of a kind, which is drawn, and its tally, which is written
   * like the one beside the board, `1/3`: the cell before a place is left of a
   * vertical grid line and above a horizontal one.
   */
  splitLead: (line: string) => string;
  splitKind: (vertical: boolean, dark: boolean) => string;

  /**
   * What is red, and which rule it breaks: how many cells have more than two
   * lines, and how many grid lines are crossed too often (`Over`) or can no
   * longer be crossed often enough (`Short`).
   */
  ruleBroken: string;
  ruleCrowded: (cells: number) => string;
  ruleEarly: string;
  ruleNumberOver: (lines: number) => string;
  ruleNumberShort: (lines: number) => string;
  /** What stands between two sentences, and between a name and its text. */
  sentenceGap: string;
  nameGap: string;

  /** The accessible name of the button on the name of a technique. */
  aboutTechnique: (name: string) => string;

  close: string;
  gotIt: string;
  /** The accessible name of the links to the sections of How to play. */
  contents: string;
  /** The rules in How to play. */
  rules: {
    title: string;
    loop: string;
    wall: string;
    count: string;
    noCount: string;
    unique: string;
    checkerboard: string;
    /** Under the picture of the fixture `tutorial6`, and under its solution. */
    example: string;
    exampleSolved: string;
    black: string;
    /** Under the picture of the solution of the fixture `black8`. */
    blackExample: string;
  };
  /** The controls in How to play: the name of each, and what it does. */
  controls: {
    title: string;
    line: string;
    lineText: string;
    erase: string;
    eraseText: string;
    cross: string;
    crossText: string;
    autoCross: string;
    autoCrossText: string;
    tally: string;
    tallyText: string;
    split: string;
    splitText: string;
    red: string;
    redText: string;
    undoText: string;
    resetText: string;
    checkText: string;
    hintText: string;
    keys: string;
    keysText: string;
    moveKeys: string;
    moveKeysText: string;
    lineKeys: string;
    lineKeysText: string;
    crossKeys: string;
    crossKeysText: string;
    splitKeys: string;
    splitKeysText: string;
    escapeKeys: string;
    escapeKeysText: string;
    undoKeys: string;
    undoKeysText: string;
  };
  /**
   * What a screen reader says for somebody at the keys, put together by
   * `utils/speech.ts`. Rows and columns are counted from 1.
   */
  speech: {
    /** How the board is played by key, and what more while a count can be split. */
    help: string;
    helpSplit: string;
    /** The numbers outside the grid: what leads them, and one of them. */
    counts: string;
    countBetweenColumns: (left: number, count: number) => string;
    countBetweenRows: (upper: number, count: number) => string;

    cell: (row: number, column: number) => string;
    blackCell: string;
    /** The directions, and what stands between them and before the last. */
    dirs: Record<Dir, string>;
    comma: string;
    and: string;
    /** What the cell has, and in how many directions `where` it has it. */
    lines: (many: number, where: string) => string;
    crosses: (many: number, where: string) => string;
    walls: (many: number, where: string) => string;
    blackCells: (many: number, where: string) => string;
    edges: (many: number, where: string) => string;

    /** What a key has done. */
    lineDrawn: (where: string) => string;
    lineErased: (where: string) => string;
    crossSet: (where: string) => string;
    crossErased: (where: string) => string;
    undone: string;
    redone: string;
    splitEnded: string;
    /** X or C waits for a direction, or no longer. */
    crossWaits: string;
    crossCancelled: string;
    splitWaits: string;
    splitCancelled: string;
    /** Why a key has done nothing. */
    noCell: (where: string) => string;
    wallInTheWay: (where: string) => string;
    blackInTheWay: (where: string) => string;
    inBlackCell: string;
    noSplit: string;
  };
}

export const TEXTS: Record<Lang, Texts> = {
  en: {
    title: "Zebra Loop",
    howToPlay: "How to play",
    newPuzzle: "New puzzle",
    nextPuzzle: "Next puzzle",
    board: (n) => `Board, ${n}×${n}`,
    tallyNote: "A number like 2/4 means: 2 of its 4 crossings are drawn.",

    size: "Size",
    difficulty: "Difficulty",
    difficulties: {
      easy: "Easy",
      medium: "Medium",
      hard: "Hard",
      expert: "Expert",
      master: "Master",
    },
    seed: "Seed",
    seedRandom: "random",
    generate: "Generate",
    generating: "Generating…",
    seedOf: (seed) => `Seed: ${seed}`,
    lastSeed: (seed) => `Last seed: ${seed}`,
    seedInvalid: `A seed is a whole number from 0 to ${MAX_SEED}. Leave the field empty for a random one.`,
    generateFailed:
      "The puzzle could not be generated. Try again, or reload the page.",
    notExact: (asked, has) =>
      `No ${asked.toLowerCase()} puzzle was found for this seed; this one is ${has.toLowerCase()}.`,

    autoCrosses: "Auto ×",
    autoCrossesNote:
      "The faint × marks are automatic: they go on the remaining sides of a cell that has two lines.",

    undo: "Undo",
    redo: "Redo",
    reset: "Reset",
    check: "Check",
    hint: "Hint",
    used: (times) => `Used ${times} ${times === 1 ? "time" : "times"}`,

    help: "Drag to draw, drag back to shorten. Click (tap) between two cells for an ×. Click a line or an × to erase it, or drag along the line again.",
    helpTouch:
      "Drag to draw, drag back to shorten. Tap between two cells for an ×. Tap a line or an × to erase it, or drag along the line again.",
    solved: "Solved!",
    resetDone: "Board reset. Undo brings the lines and × marks back.",
    resetTitle: "Reset the board?",
    resetMessage: "All lines and × marks go away. Undo brings them back.",
    leaveTitle: "Start a new puzzle?",
    leaveMessage: "The lines and × marks on this board will be lost.",
    leaveConfirm: "New puzzle",
    cancel: "Cancel",
    checkNone: "Nothing on the board is wrong so far.",
    checkSome: (lines, crosses) => {
      const count = (many: number, one: string, more: string) =>
        many === 0 ? [] : [`${many} ${many === 1 ? one : more}`];
      const what = [
        ...count(lines, "line", "lines"),
        ...count(crosses, "×", "× marks"),
      ].join(" and ");
      return lines + crosses === 1
        ? `${what} on the board is wrong. A dashed ring marks it.`
        : `${what} on the board are wrong. Dashed rings mark them.`;
    },
    noHint: "There is no hint for this board.",
    showWhy: "Show why",
    apply: "Apply",
    takeOff: "Remove",
    loopBroken: "The loop is closed, but it breaks a rule (shown in red).",

    splitLead: (line) => `${line[0].toUpperCase()}${line.slice(1)}, by colour:`,
    splitKind: (vertical, dark) =>
      `${dark ? "dark" : "light"} cell ${vertical ? "on the left" : "above"}: `,

    ruleBroken: "Red shows a broken rule.",
    ruleCrowded: (cells) =>
      cells === 1
        ? "The cell tinted red has too many lines."
        : "The cells tinted red have too many lines.",
    ruleEarly: "A loop closes before every cell is visited.",
    ruleNumberOver: (lines) =>
      lines === 1
        ? "A red grid line is crossed too often."
        : `${lines} red grid lines are crossed too often.`,
    ruleNumberShort: (lines) =>
      lines === 1
        ? "A red grid line has too few places left for its number."
        : `${lines} red grid lines have too few places left for their numbers.`,
    sentenceGap: " ",
    nameGap: ": ",

    aboutTechnique: (name) => `About “${name}”`,

    close: "Close",
    gotIt: "Got it",
    contents: "Contents",
    rules: {
      title: "Rules",
      loop: "Draw one closed loop that passes through every cell exactly once; black cells, where a board has them, are left out. The line runs from the centre of a cell to the centre of a neighbouring cell: up, down, left or right.",
      wall: "The loop cannot cross a wall (thick line).",
      count:
        "A number outside the grid tells how many times the loop crosses that grid line, counted along the whole line from one edge of the board to the other.",
      noCount: "Grid lines without a number can have any count.",
      unique:
        "Every puzzle has exactly one solution, and it can be found by reasoning alone.",
      checkerboard:
        "The cells are tinted like a checkerboard. That is no rule, only a help for counting, which the techniques for the harder puzzles use.",
      example: "A puzzle with one wall and five numbers",
      exampleSolved:
        "The same puzzle solved: the loop crosses the grid line with the 4 at four places, and the one with the 6 at all six",
      black:
        "Some boards have black cells. There the loop passes through every cell except the black ones exactly once and never enters a black cell.",
      blackExample: "A solved puzzle with two black cells",
    },
    controls: {
      title: "Controls",
      line: "Draw a line",
      lineText:
        "Drag through the cells, with a finger or the mouse. Going back the way you came takes back the last steps of the drag. A line also takes the place of an ×.",
      erase: "Erase a line",
      eraseText:
        "Let go and drag along the line again, or click (tap) a side, the border between two cells, to erase the line just there. A drag erases only where there is a line already all the way along it: otherwise it draws the pieces that are missing and keeps the others. Here too, going back takes back the last steps.",
      cross: "Set an ×",
      crossText:
        "Click (tap) a side to note that the loop does not cross it. Click again to take the × away. With a mouse, a right-click puts an × in place of a line too.",
      autoCross: "Automatic ×",
      autoCrossText:
        "Once a cell has two lines, its remaining sides get a faint ×. The switch “Auto ×” turns this off and on.",
      tally: "2/4 beside the board",
      tallyText:
        "Two of the four crossings are drawn. The number turns grey when all of them are drawn.",
      split: "A number",
      splitText:
        "Click (tap) a number outside the grid to see how its crossings split by the colour of the cells: ● where the cell left of the grid line is dark (the cell above it, for a line between rows), ○ where it is light. Click it again to close it.",
      red: "Red",
      redText:
        "Red shows a broken rule: a cell that has more than two lines (the cell is tinted, and its lines are red), a loop that closes before every cell is visited, or a number that can no longer be met. A wall or a black cell that is in the way of your line flashes red.",
      undoText: "One step back or forward. A whole drag is one step.",
      resetText: "Takes all lines and × marks away. Undo brings them back.",
      checkText:
        "Compares your lines and × marks with the solution. A dashed ring marks what is wrong: a line that is not in the solution, or an × where the loop runs. What you have not marked yet is not judged.",
      hintText:
        "Shows the easiest step that can be worked out from the board as it is. First it only shows where to look. “Show why”, or “Hint” once more, gives the reason with the marks that follow, and “Apply” sets them. If a line or an × on the board is wrong, the hint says so instead. The name of the technique at the top of a hint opens its explanation under “Techniques”. The small number on “Check” and on “Hint” counts how often you have used them in this puzzle.",
      keys: "Keyboard",
      keysText:
        "The board can be played by key too. Click it first, or go to it with Tab. While you use the keys, four corners mark the cell you are in.",
      moveKeys: "Arrow key",
      moveKeysText:
        "Goes to the next cell. Walls and black cells do not stop you.",
      lineKeys: "Shift + arrow key",
      lineKeysText:
        "Draws a line into the next cell and goes there, or erases the line that is there already.",
      crossKeys: "X, then an arrow key",
      crossKeysText:
        "Sets an × on the side in that direction. An × or a line that is there goes away. After X, arrows in the cell show that a direction is awaited. Esc ends that.",
      splitKeys: "C, then an arrow key",
      splitKeysText:
        "Splits the number of the grid line on that side of the cell by colour, as a click on the number does, or ends that. After C, arrows in the cell show that a direction is awaited. Esc ends that.",
      escapeKeys: "Esc",
      escapeKeysText: "Closes a hint that is open.",
      undoKeys: "Undo and Redo by key",
      undoKeysText:
        "Ctrl+Z is Undo, and Ctrl+Y or Shift+Ctrl+Z is Redo (on a Mac Cmd+Z and Shift+Cmd+Z).",
    },
    speech: {
      help: "Arrow keys move from cell to cell. Shift with an arrow key draws a line into the next cell, or erases the one that is there. X and then an arrow key sets a cross on the side in that direction, or takes it away. Ctrl+Z is Undo.",
      helpSplit:
        "C and then an arrow key splits the number of the grid line on that side by colour, or ends that.",
      counts: "Numbers outside the grid:",
      countBetweenColumns: (left, count) =>
        `Between columns ${left} and ${left + 1}: ${count}.`,
      countBetweenRows: (upper, count) =>
        `Between rows ${upper} and ${upper + 1}: ${count}.`,

      cell: (row, column) => `Row ${row}, column ${column}.`,
      blackCell: "Black cell.",
      dirs: { N: "up", E: "right", S: "down", W: "left" },
      comma: ", ",
      and: " and ",
      lines: (many, where) => `${many === 1 ? "Line" : "Lines"} ${where}.`,
      crosses: (many, where) => `${many === 1 ? "Cross" : "Crosses"} ${where}.`,
      walls: (many, where) => `${many === 1 ? "Wall" : "Walls"} ${where}.`,
      blackCells: (many, where) =>
        `${many === 1 ? "Black cell" : "Black cells"} ${where}.`,
      edges: (_, where) => `Edge of the board ${where}.`,

      lineDrawn: (where) => `Line drawn ${where}.`,
      lineErased: (where) => `Line erased ${where}.`,
      crossSet: (where) => `Cross set ${where}.`,
      crossErased: (where) => `Cross erased ${where}.`,
      undone: "Undone.",
      redone: "Redone.",
      splitEnded: "Split closed.",
      crossWaits: "Cross: choose a side with an arrow key.",
      crossCancelled: "Cross cancelled.",
      splitWaits: "Split: choose a grid line with an arrow key.",
      splitCancelled: "Split cancelled.",
      noCell: (where) => `No cell ${where}.`,
      wallInTheWay: (where) => `Not possible: wall ${where}.`,
      blackInTheWay: (where) => `Not possible: black cell ${where}.`,
      inBlackCell: "Not possible: this is a black cell.",
      noSplit: "The grid line there has no number that can be split.",
    },
  },
  ja: {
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
    seedInvalid: `シードは 0 から ${MAX_SEED} までの整数です。空欄にするとランダムに決まります。`,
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
    resetDone:
      "盤面をリセットしました。「元に戻す」を押すと、線と×が戻ります。",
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
  },
};
