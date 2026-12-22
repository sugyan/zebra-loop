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
  /** The accessible name of the board. */
  board: (n: number) => string;
  /** How to read the tally of a count. */
  tallyNote: string;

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
  checkSome: (marks: number) => string;
  noHint: string;
  /** The loop is closed, and is not the solution. */
  loopBroken: string;

  /** What is red, and which rule it breaks. */
  ruleBroken: string;
  ruleCrowded: string;
  ruleEarly: string;
  ruleNumber: string;
  /** What stands between two sentences. */
  sentenceGap: string;
}

export const TEXTS: Record<Lang, Texts> = {
  en: {
    title: "Zebra Loop",
    howToPlay: "How to play",
    newPuzzle: "New puzzle",
    board: (n) => `Board, ${n}×${n}`,
    tallyNote: "2/4 = two of four crossings drawn",

    autoCrosses: "Auto ×",
    autoCrossesNote:
      "The light × marks are automatic: they go on the remaining sides of a cell that has two lines.",

    undo: "Undo",
    redo: "Redo",
    reset: "Reset",
    check: "Check",
    hint: "Hint",
    used: (times) => `Used ${times} ${times === 1 ? "time" : "times"}`,

    help: "Drag to draw a line; tap (click) a side for ×. Drag or tap again to erase.",
    helpTouch:
      "Drag a finger to draw a line; tap a side for ×. Drag or tap again to erase.",
    solved: "Solved!",
    resetDone: "Board reset. Undo brings the lines and × marks back.",
    resetTitle: "Reset the board?",
    resetMessage: "All lines and × marks go away. Undo brings them back.",
    leaveTitle: "Start a new puzzle?",
    leaveMessage: "The lines and × marks on this board will be lost.",
    leaveConfirm: "New puzzle",
    cancel: "Cancel",
    checkNone: "No line or × on the board contradicts the solution.",
    checkSome: (marks) =>
      marks === 1
        ? "1 mark on the board contradicts the solution (shown dashed)."
        : `${marks} marks on the board contradict the solution (shown dashed).`,
    noHint: "No hint available yet.",
    loopBroken: "The loop is closed, but it breaks a rule (shown in red).",

    ruleBroken: "What is red breaks a rule.",
    ruleCrowded: "A cell has more than two lines.",
    ruleEarly: "A loop closes before every cell is visited.",
    ruleNumber: "A number can no longer be met.",
    sentenceGap: " ",
  },
  ja: {
    title: "Zebra Loop",
    howToPlay: "遊び方",
    newPuzzle: "新しい問題",
    board: (n) => `盤面（${n}×${n}）`,
    tallyNote: "2/4 ＝ 4回のうち、いま2回",

    autoCrosses: "×を自動でつける",
    autoCrossesNote:
      "うすい×は自動でついたものです。線が2本入ったマスの残りの辺につきます。",

    undo: "元に戻す",
    redo: "やり直す",
    reset: "リセット",
    check: "チェック",
    hint: "ヒント",
    used: (times) => `${times}回使いました`,

    help: "ドラッグで線を引きます。辺をタップ（クリック）すると×。もう一度なぞるかタップすると消えます。",
    helpTouch:
      "なぞって線を引きます。辺をタップすると×がつきます。もう一度なぞるかタップすると消えます。",
    solved: "クリア！",
    resetDone:
      "盤面をリセットしました。「元に戻す」を押すと、線と×が戻ります。",
    resetTitle: "盤面をリセットしますか？",
    resetMessage: "線と×がすべて消えます。「元に戻す」を押すと戻ります。",
    leaveTitle: "新しい問題に移りますか？",
    leaveMessage: "この盤面の線と×は失われます。",
    leaveConfirm: "新しい問題へ",
    cancel: "キャンセル",
    checkNone: "いまある線と×に、解答と食い違うものはありません。",
    checkSome: (marks) =>
      `解答と食い違う線・×が ${marks} か所あります（点線で表示）。`,
    noHint: "ヒントはまだ使えません。",
    loopBroken:
      "輪はできていますが、ルールに合わないところがあります（赤で表示）。",

    ruleBroken: "赤いところはルールに合っていません。",
    ruleCrowded: "1つのマスに線が3本以上入っています。",
    ruleEarly: "すべてのマスを通る前に輪が閉じています。",
    ruleNumber: "数字に合わなくなっています。",
    sentenceGap: "",
  },
};
