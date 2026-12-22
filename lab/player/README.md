# Sample player

A single-file page for trying lab puzzles by hand, on a desktop or on a phone. It
has no external resources: styles, script and samples all live in one HTML file.
The only build step is a small Node script that embeds a samples file.

| File | Purpose |
|---|---|
| `player.html` | The page template. The samples go into its `<script id="samples">` block. |
| `build.mjs` | Embeds a samples file into the template. |
| `demo-samples.json` | Hand-made samples for working on the page: every clue kind on a 6×6 and on a 10×10 board. Variant names and rule sentences are placeholders. |
| `tests/` | Checks that drive the page in Chromium through Playwright. |

## Building a page

```sh
node lab/player/build.mjs <samples.json> <out.html>
```

For the demo samples:

```sh
mkdir -p dist
node lab/player/build.mjs lab/player/demo-samples.json dist/demo.html
```

The result is standalone: open it from the file system or put it on any static
host. `player.html` itself only says that it has to be built. A fragment selects
a sample, as in `demo.html#demo-posts-6`, when the page loads and when a link
changes the fragment of the open page; the address follows the puzzle selector.

The page checks the samples when it loads. A sample it cannot use is left out and
listed at the bottom of the page with the reason; if nothing is usable, the page
says why instead of staying blank. `steps`, `meta`, `label` and `puzzle.clues` may
be missing, a variant may have its name, rules and tips and a sample its label in
one language only, and a sample may name a variant that is not declared (it then
has no rule text). A rule or tip without text is left out, one with a
condition the page does not know is always shown, and both are listed at the
bottom of the page as well. A stored solution that does not satisfy its own
puzzle is pointed out in red under the controls.

## Playing

The page shows the rule sentences of the current variant, the board, and below or
beside it the controls. On a first visit it is in Japanese when the language of
the browser (`navigator.language`) starts with `ja`, and in English otherwise.
`JA`/`EN` switches the language; a language chosen there is remembered and wins
over the browser from then on. Japanese text breaks its lines between phrases in
a browser that can tell them (`word-break: auto-phrase`), so that no line begins
inside a word or holds a lone 「す。」; other browsers break it as they always do.

The header holds the variant selector and the language switch, then the puzzle
selector and the **Rules** button. On a narrow screen these are two rows, so that
no name is cut; with room to spare they are one. Under them a small line
says what the marks of the list mean, once a puzzle has one (see below). The first selector chooses the
variant; the second lists the puzzles of that variant only, by their label in
the language of the page. Another variant keeps the level: it brings the puzzle
of that variant last played on this visit (the last one the player made a move
on), else the one with the tag of the puzzle on screen (the part of the id
after the id of the variant and a hyphen, `8-hard` of `fords-8-hard`), else its
first puzzle, the tutorial of a samples file.

A rule sentence can carry a condition and then shows only for a puzzle that meets
it, so the rules never speak of walls, black cells or arrows on a board that has
none. The tips of the variant stand under the rules in a lighter colour, each
behind 「コツ：」 or "Tip:"; a tip can carry a condition as a rule can. A tip
whose own first words end in that lead word (「むずかしい問題のコツ：…」,
「ややむずかしい問題のコツ：…」) is not given it a second time: its own opening
stands as the lead.

Between the rules and the tips the panel says 「どの問題も答えは1通りです。」 /
"Every puzzle has exactly one answer." The page does not check that; it takes
it from where the samples come from. `lab verify` proves for every sample of a
file that it has one solution, so the sentence holds for a file that passed
it. It is not a promise of the hand-made demo samples or of the test boards:
two loops fit the plain test board, and the page says so when the other one is
drawn.

Example figures go with the sentences: tiny boards with a loop on them, drawn by
the painter of the board, so a figure looks like the board it explains. The first
shows the base rule as the puzzle has it (with a wall, round black cells, with
the clockwise arrows of a puzzle with a direction); then every kind of clue on
the board brings its own:

- corner numbers: a 3, two ways of a 2 and a 1; a 0 on a board that has a 0;
  a 3 beside a wall on a board that has walls;
- ledges: the same ledge twice, with the four teeth of a ledge on the board,
  crossed the allowed way (✓) and by a line that runs the other way, with
  its direction marks, against the teeth (✗, in the warning colour);
- a direction of travel: two neighbouring lines that run in opposite
  directions;
- arrows: an arrow as a piece of the loop, with the line going on at both ends;
- line counts: a grid line with its count on a finished loop, and beside it a
  loop in progress whose count reads `2/4`, which is where the page says how
  to read that: 「2/4 ＝ 4回のうち、いま2回」 / "2/4 = two of four crossings
  drawn". The same line stands under the board. The number stands in the
  margin of a figure as it does beside the board, at the end of its tick;
  the grid line it belongs to is traced in the colour of a hint.
- regions: one passed in one go (✓) and one entered twice (✗).

The tips on show bring figures as well, after those of the clues. A tip
that speaks of grid points inside and outside the loop (「交点」 and then
「内側」, or "grid point" and then "inside", as the hard tips of corner
numbers and one-way do) brings the loop of the first figure with its grid
points marked as 「内側・外側を表示」 marks them, a wall between two points
outside and an × between two inside: 「● 輪の内側 ○ 輪の外側：線の両側の交点は別の側、壁や×の両端は同じ側」.
A tip that speaks of the lines that join the cells of a row (「行（または列）の中でマスどうしをつなぐ線」,
or "lines that join the cells of a row", as the tip of the count along a
row of line counts does) brings the same loop with the grid line above
its bottom row numbered 2, drawn and traced as in the figure of a line
count, and the four cells of that row in one tint with an outline round
them, as under a hint that looks at a part of the board: the loop crosses
the line twice and joins the cells by three lines, 「例：外枠沿いの行。となりの格子線の数字が2なので、行の中の線は 4 − 1 ＝ 3 本」 /
"Example: a row along the frame. The grid line next to it has the number
2, so the row holds 4 − 1 = 3 lines" (the sum is joined by spaces that do
not break, so that it stays on one line).
A tip that speaks of the checkerboard along one side of a grid line
(「市松」 and then 「格子線の片側」, or "checkerboard" and then "one side of a
grid line", as the tips of fairly hard puzzles of line counts do) brings
the same loop with the grid line down its middle numbered 2, drawn and
traced as in the figure of a line count, and all the cells on one side of
it painted as under the hint of a count of colours: 4 dark and 4 light
cells, from which the loop crosses the line once from a dark cell and once
from a light one, 「例：数字2の格子線。片側のマスは濃い・薄いが同数なので、濃いマスから1回、薄いマスから1回」.
A tip that speaks of a part of the board with k more dark cells than light
ones (「濃いマス」 and then 「2k」, or "dark cells" and then "2k", as the hard
tips of walls only, line counts and lakes do) brings the same loop with an
area of three by three cells painted as under the hint of a count of
colours: 4 dark and 5 light cells, 3 lines leaving it from light cells and
1 from a dark one, 「例：濃いマス4個・薄いマス5個の範囲では、外へ出る線は薄いマスからのほうが2本多い」.
The tip of line counts on any part of the board names a row or column
between two numbered grid lines as a part worth trying, in other words than
those of the tip of a row: it brings the area and not the row. The tip of the
base rule that every variant has first (「輪を早く閉じすぎてはいけません。…」 /
"Never close a loop early: …") brings no figure.
The words are those of the tips, not of a list of tips: a samples file
gives a tip no id.
A tip with a condition brings its figure where it shows. The marks ● and ○
in the words are drawn as on the board.

What a figure shows is printed under it in the language of the page; the words
of the first figure follow the board (「例：黒マス以外のすべてのマスを通る輪（時計回りに進む）」
on a board with black cells and a direction). Every figure is a square drawing
on a card of its own, 104 px wide in a window of 700 px and more and at least
88 px on a phone, and its grid is darker than that of the board, so that one
sees which border a line crosses. On a phone the figures stand under the
sentences, four to a row on a screen of 390 px; a figure that is alone stands
beside the sentences. From 980 px on they stand beside the sentences in rows of
equal length, up to five in a row, or in rows under them, whichever leaves the
panel lowest: the board under the panel shrinks with every line the panel
grows by, and five figures beside long sentences squeeze them into many
lines. Of two arrangements as low, the one with fewer rows beside the
sentences is taken. The page arranges them anew when the window changes.

The **Rules** button folds rules, tips and figures away and brings them back.
Every variant keeps its own: folded away, the rules of a variant stay so for
its other puzzles, while the player visits other variants and across a reload
(the preference `folded` names the variants, one to a line, so the single
name that it held before reads as before). They show again by themselves
whenever a puzzle brings a rule sentence, a tip or a figure that the panel has
not shown yet: all of them for a variant the player has not read, the
sentence about walls on the first board with a wall, the figure of a 0 on the
first board with a 0. For that the page remembers what the
panel has shown while it was open, whichever language it was read in.

On a phone the board takes the full width of the screen. In a wider window it is
at most about 640 px wide with cells of at most 80 px, so a 6×6 board is 480 px
wide and a 10×10 board about 600 px. In a window of 700 px and more the board
also shrinks, down to 40 px per cell, to keep the whole page in view. From 980 px
on the rules stand across the top, with the board below them on the left and the
controls beside it.

| Input | Effect |
|---|---|
| Drag from cell to cell | Draws segments along the way, in one stroke through as many cells as you like. A stroke that only runs along existing segments erases them. As soon as it steps over a side without a segment it is a drawing stroke: the segments it erased so far come back and it draws from there on, so a line is extended by starting anywhere on it. Walls and blocked cells take no segment; the stroke carries on behind them, and the wall or the black cell that refused it lights up for a moment, so that the gesture is not taken to have failed. Drawing over an × replaces it. |
| Tap or click the middle of a side | Toggles an ×. On a side with a segment it removes the segment. |
| Right-click a side | Toggles an ×, also on a side with a segment. |
| Ctrl/Cmd+Z, Shift+Ctrl/Cmd+Z or Ctrl+Y | Undo, redo. Every action is one step, a whole stroke included. |

**Reset** clears the board and the clock, at once and without a question; the
status line then says how to take it back: 「盤面をリセットしました。「元に戻す」を押すと、線と×が戻ります。」 /
"Board reset. Undo brings the lines and × marks back." What a puzzle has earned
stays (see below). **Check** marks the
segments and × marks that contradict the stored solution and says how many
there are; it says nothing about sides without a mark. Its marker is dashes,
not a colour: a line that contradicts the solution is drawn dashed in the
colour it has, and an × that does stands in a dashed ring. The message names
the marker, 「解答と食い違う線・×が N か所あります（点線で表示）。」 / "N marks on the
board contradict the solution (shown dashed)." Red stays the colour of what
breaks a rule, so a line can be red, dashed, or both, and dashes can be told
from a whole line without telling colours apart, on white and on a tint.
**Hint** shows the next
step of the sample's `steps` trace that is not on the board yet, as a ghost of
every mark the step will put there, drawn over what is on the board: a
see-through orange segment between two cell centres for a line, an × on an
orange disc for an ×. Where the × is proposed on a one-way side that the step
rests on, the disc is a ring with next to nothing in it, so that the teeth
under it, which the note of the step is about, stay to be read. With it come the technique and the note of the step, and
a picture of what the step looks at (see "What a hint shows" below). Pressing
Hint again puts the step on the board. Without a trace, or after its last step,
a hint is one segment of the solution. A step builds on what is on the board, so while the board holds marks
that contradict the solution, Hint shows no step: it marks them as Check does
and says 「盤面にまちがった線や×が N か所あります（点線で表示）。先にそれを直しましょう。」 /
"N marks on the board are wrong (shown dashed). Fix them first." That uses up no
hint. A hint on show goes away when Check or the question before the solution
takes its place. **Solution** asks first, then shows the loop, stops the clock
and marks the run as revealed.

### What a hint shows

The note of a step says why; the page shows it as written and draws what it
speaks of, from the `focus` of the step. All of it is in the orange of a hint
and lies under the marks of the player and under the ghosts of the hint, so it
never hides what the hint proposes.

- **Cells** are tinted and further **sides** traced. A side that the hint puts
  a mark on is not traced as well. A cell of a tinted region is known by its
  colour and keeps its hue: it is made a little darker instead of taking the
  orange.
- **The clue the step rests on** (`focus.clues`) is marked: a ring round a
  number at a grid point; a grid line with a count traced from frame to frame
  in one piece, with the number in the margin on a mark of its own; a tinted
  region outlined once more, wider; a glow under a wall, a ledge, an arrow or
  a dashed bar. A file that names no clues (an older one) still has the number
  ringed where a step with the id `count` looks at a single grid point that
  has a number.
- **Grid points** show on which side of the loop they lie, as far as the page
  knows it from the marks at that moment, whether or not 「内側・外側を表示」 is
  on: a filled dot for inside and a white dot with a dark edge for outside,
  each on a disc of the hint's colour, and a smaller plain ring where the page
  does not know. Points on the frame are outside. Round a number the mark is
  a ring in the colour of its side, so that the number stays to be read; a
  number at a point of which the page knows nothing gets no mark, because a
  ring in the colour of a hint round it would read as the ring of a clue the
  step rests on. These marks lie above the walls and the frame. They follow
  the board: a mark set while the hint is on show can turn a ring into a dot.
- **A region** (the cells of a step with the id `colour-count` or
  `two-ways-in`) gets an outline round all of its cells. For `colour-count`
  the cells are a checkerboard in two shades: a cell is dark when its row and
  its column, both counted from 0, add up to an even number, so the top-left
  cell of the board is dark. The light shade is a mere tint of the hint's
  colour, the dark one a deeper, duller amber at half strength, so that a
  glance tells them apart, while a line, an ×, the grid and the bright orange
  of what the hint proposes stay readable on both. That is the convention of the notes, which give
  the numbers of dark and light cells. A region that is a tinted region the
  step rests on has one outline, that of the tinted region, and its cells stay
  as they are under it; as a checkerboard they are two shades of the region's
  own colour, the dark cells darker and the light cells lighter, and the line
  under the note shows those two shades.

Under the note a line names the marks that are on the board, each behind the
mark it stands for: 「交点：● 輪の内側　○ 輪の外側　◦ まだ分からない」 /
"Grid points: ● inside the loop  ○ outside the loop  ◦ not known yet" for grid
points, as far as each kind shows, and 「■ 濃いマス　□ 薄いマス」 /
"■ dark cells  □ light cells" for a checkerboard. The swatches of the two
shades are painted as the cells are, the colour of a hint over the white of
the board, so that they look like the cells and not like the page around them.

The note of a step describes the board as the steps before it leave it. A
note that counts (a step with the id `colour-count`, or `count` where its note
quotes a number) can then be false of a board on which the player has gone
ahead of the trace. The page tells that from the step and the board alone:
where a side that the step marks or looks at (`marks`, `focus.sides`) carries
a mark, an automatic × included, that no earlier step puts there, a line in
the style of the legend stands right under the note: 「※ 文中の本数は、ヒントの手順どおりに進めた盤面でのものです。」 /
"Note: the numbers in this sentence are those of the board on the hint's own
route." It comes and goes with such a mark while the hint is on show; a
board that holds no mark but those of the steps before has no such line.

Under the buttons is the status line with the clock beside it. Whenever it has
something new to say (a hint, what Check found, a solved puzzle), the page
moves so that the line is in view, and with it the board that the line speaks
of: where the page stands past the top of the board, because a longer line
pushed it there or a finger did, the board comes back as far as the line
stays in view. A hint keeps the board whole in the window, the numbers above
it included, under a note of any length: where the board, the buttons and
the message would not fit in one window, the line 「もう一度「ヒント」を押すと盤面に反映します。」 /
"Press Hint again to put it on the board." goes first, and if that is not
enough the note stands in a box of whole lines and scrolls there, with a fade
and a chevron at the lower edge for as long as there is more below; the lines
under the note stay whole. The line under the board that explains `2/4`
stays, because it stands above the buttons, and a line that went there would
move the Hint button between the press that shows a hint and the one that
puts it on the board. In a window too low for the board and three lines of
the note, the line goes first. While there is
nothing else to say, the line tells how to draw a line, how to set an × and how
to take either away again, in the words of the pointer at hand: where a finger
is the pointer (`pointer: coarse`) it reads 「なぞって線を引きます。辺をタップすると×がつきます。もう一度なぞるかタップすると消えます。」 /
"Drag a finger to draw a line; tap a side for ×. Drag or tap again to erase.",
and elsewhere it speaks of dragging, and of a tap or a click. The clock starts
with the first mark and stops when the loop is complete; the line then says
that the puzzle is solved and with how many hints, and the time shows once, on
the clock. A loop that
differs from the stored solution but satisfies every clue counts as solved too,
and the page says so. A loop that passes through every open cell and breaks a
clue is not solved, and the page says that as well:
「輪はできていますが、ルールに合わないところがあります（赤で表示）。」 / "The loop is
closed, but it breaks a rule (shown in red)." What it breaks is in the warning
colour whatever the assists say, because nothing more can come once the loop is
closed: a number that is not met, a tinted region that is not passed in one go,
a line that crosses a ledge against its teeth or runs against an arrow. The clock follows the clock of
the system and goes on while the page is in the background. Should the system's
clock be set back, the stretch that is being played counts for less or for
nothing, never for less than nothing: the time on the page is not negative.

On the board:

- a **wall** is a thick dark bar, a **blocked cell** is dark;
- a **post** is a disc with its number on a grid point;
- a **one-way side** is a ledge: a lighter bar with teeth on the face the loop
  arrives at, so it can only be crossed towards the teeth. The four teeth stand
  in two pairs that leave the middle of the side free, so a line that crosses
  the ledge hides none of them;
- an **arrow** is a given piece of the loop: a dark segment from the centre of
  its cell to the centre of the cell it points at, as wide as the loop, with an
  arrowhead on the side it crosses. That segment is on the board from the start
  and counts as a line everywhere: for the finished loop, the automatic ×, the
  numbers, the direction of travel, Check and Hint. It cannot be erased or
  crossed out, a stroke may run along it, Reset leaves it, and a hint never
  offers it;
- a **line count** sits in the margin, centred on its grid line and joined to
  it by a tick of about a quarter of a cell, and that grid line is drawn a
  shade stronger than those without a number, so that the number is seen to
  belong to a line and not to a row of cells. It is the number alone (`2`)
  until the loop crosses its grid line for the first time, and `drawn/wanted`
  from then on (`1/2`, `2/2`). Numbers above the board that would touch take
  turns on two rows, each at the end of its tick, and a line under the board
  says how to read them (「2/4 ＝ 4回のうち、いま2回」 / "2/4 = two of four
  crossings drawn"). Where the clockwise arrows stand in the margin, the tick
  ends before them;
- a **count** is a dashed bar over its sides with the number beside it;
- a **lake** is a tinted group of cells with an inset outline. Every lake of a
  board has a look of its own, a tint with a pattern, as long as the twelve
  looks last; a board with more lakes uses a look again where the nearest lake
  of that look is farthest away;
- four arrows round the frame show that the loop runs clockwise whenever there
  is a one-way side or an arrow: one along the middle of each side of the
  frame, a good deal longer than a cell, so that it belongs to its side and is
  not taken for a clue of a column or a row. Such a board has a wider margin
  round its frame, and the arrows stand in the middle of it, clear of the
  frame and of the edge. The first figure of the rules has the same four.

While drawing, a post, count, line count or lake that can no longer be satisfied
turns red (too many segments, or too few sides left), and a satisfied post, count
or line count fades. A line count that turns red takes its grid line with it,
which is red from frame to frame, so that the place to look at is on the board
and not only in the margin.

Lines that break the base rule turn red at once as well, whatever the assists
say: all the lines of a cell where three or more meet, and every line of a
closed loop that is not the one loop through every open cell (a loop closed
too early, or one of several). An arrow that is part of such a cell or loop is
red with it. This reads the marks only, never the solution.

On the board red is the colour of a broken rule and of nothing else (but for
the moment in which a wall or a black cell lights up because it refused a
stroke), and whatever is red is said in words as well. While something on the board is red,
a line in the same colour stands under what the status line has to say (the
help line, a message, a hint or the question before the solution), never in
its place: 「赤いところはルールに合っていません。」 / "What is red breaks a
rule.", and after it which rule, one sentence for each kind that is on the
board:

| Red on the board | 日本語 | English |
|---|---|---|
| the lines of a cell where three or more meet | 1つのマスに線が3本以上入っています。 | A cell has more than two lines. |
| a loop closed too early, or one of several | すべてのマスを通る前に輪が閉じています。 | A loop closes before every cell is visited. |
| a number with too many lines, or one that can no longer be reached | 数字に合わなくなっています。 | A number can no longer be met. |
| a tinted region | 色のついた領域をひと筆で通れなくなっています。 | A tinted region can no longer be passed in one go. |
| a line that goes against a direction that shows | 線の向きが合っていません。 | A line runs the wrong way. |

Under the message about a closed loop that breaks a clue, which says the first
sentence already, only the rule follows. The line reads what is red on the
screen, so a line against a ledge is named only while the direction marks, or
the closed loop, make it red.

### Nothing moves under the pointer

The status stands above the switches, and a switch can change what it says: a
line turns red with 「内側・外側を表示」, a number can no longer be met with
「数字がそろったら×」. A second press on the same spot has to find the same
switch, so the page keeps four things still:

- The status always has the room of the help line and of two more lines. The
  line about what is red comes and goes in that room and moves nothing.
- A press of a switch never changes the height of the status, whatever it
  says at that moment (a hint with its legend, three broken rules at once).
  What the press adds takes its room from the text above it, which stands in
  a box of its own and scrolls there, with a fade and a chevron at the lower
  edge of the box for as long as there is more below; what the press takes
  away leaves its room empty. With the next move on the board or press of a
  button the status is as high as what it says again.
- A press of a switch leaves the board its size. Where the board is fitted to
  what stands under it, it is fitted to a legend that came or went when the
  window changes or another puzzle comes, not under the pointer.
- The page never ends above the bottom of the window. When a line goes while
  the window stands on the last part of the page (the legend of a switch on a
  phone), the page keeps its length, so that the window does not slide down
  over it; it is as long as its parts again once the window has moved up.

Under the status line are the assists, a switch each, labelled with what it
does. Each is switched on and off by itself; they only do bookkeeping on what is
on the board and never look at the solution. While an assist is on, a line of
legend under the switches says how to read what it shows.

- 「×を自動でつける」 / **Auto ×** (on): the remaining sides of a cell with two
  segments get a light ×, smaller than one the player sets (about seven tenths
  of its size), so that the two are told apart without comparing greys. These are not marks of yours: they are not stored
  and not part of undo, and a tap makes one a mark of yours. The legend says
  which marks they are: 「うすい×は自動でついたものです。線が2本入ったマスの残りの辺につきます。」 /
  "The light × marks are automatic: they go on the remaining sides of a cell
  that has two lines." Every × lies on a light casing, which keeps it clear
  of the tints and outlines under it. On a ledge an × stands on a light disc
  as well, which parts the bar under it: the bar is about as dark as an
  automatic ×, which was lost on it.
- 「数字がそろったら×」 / **× when a number is met** (off; only for puzzles with a
  number or a lake): the remaining sides of a clue that has reached its number
  get a light × as well: round a number at a grid point, on a grid line with
  its count, under a count, on the shore of a lake that is crossed twice, and
  inside a lake whose cells are all joined. A number of 0 is reached from the
  start. Crossing these out is a step of the solving, so the page leaves it to
  the player until the switch is on. In a puzzle whose only such clue is a
  lake the switch is called 「領域が決まったら×」 / **× when a region is
  settled**. Its line of legend and its title speak of sides where a number
  stands on a grid point (「数字と同じ数の線がそろうと、その数字の残りの辺に、うすい×がつきます。」 /
  "Once as many lines cross as a number says, its other sides get a light
  ×."), and of the places of a grid line where every number is a line count,
  which has no sides of its own (「数字と同じ回数だけ横切った格子線では、残りの場所に、うすい×がつきます。」 /
  "Once a grid line has been crossed as often as its number says, its other
  places get a light ×."). The automatic marks of both switches count as closed sides for
  the clues, so with this one on a clue can turn red because a full neighbour
  left it too few sides; a hint never offers an × that stands there as an
  automatic one. Whatever the two switches say, a clue that has reached its
  number fades and one that is over it turns red.
- 「向きを表示」 / **Show direction** (on; only for puzzles with a one-way side or
  an arrow): a chevron on every line whose direction is read off the board
  without deducing. A line along the frame runs clockwise, an arrow runs as it
  points, a line over a one-way side runs down its ledge, and a chain of lines
  runs one way from end to end, so every line that is joined to one of those
  through lines shows its direction too (the direction does not pass through
  a cell where three lines meet). A piece of line that touches none of them
  shows nothing: working out its direction is the player's part. What is
  wrong by this reading is red: a line that crosses a one-way side against
  the direction that the frame or an arrow gives its chain; and, from end to
  end and with its arrows, a chain whose lines at the frame and arrows do not
  agree, or, where it has neither, whose one-way sides do not. Such a chain
  has no direction, and only its lines that say something show a chevron,
  each its own. So the warning rests on marks that are on the screen. The
  legend says which lines get a mark, for a puzzle with ledges
  「向き（矢羽）がつくのは、外枠に沿った線、段差を越えた線と、それらにつながっている線です。向きが合わないところは赤になります。「内側・外側を表示」もオンにすると、さらに多くの食い違いが赤になります。」 /
  "Direction marks go on lines along the frame, on lines across a ledge and
  on every line joined to one of them. Where directions clash, the lines turn
  red; with Show inside/outside on as well, more clashes turn red."; it names
  the arrows where the puzzle has some. The last words are there because the
  same line that is blue with 「内側・外側を表示」 off can be red with it on: no
  red does not mean that nothing clashes.
  With 「内側・外側を表示」 switched on as well, the chevrons and the red show
  all that the labels of the grid points tell, and the legend says so. Grid
  points are labelled inside or outside, starting from the frame, which is
  outside: the two ends of a side have the same label across a wall, an ×, the
  side of a blocked cell and along the frame, and different labels across a
  segment. A segment on a one-way side or on an arrow's side fixes both of its
  ends, because the inside is on the right-hand side of travel. A segment that
  crosses a one-way side against its direction, or leaves an arrow cell by
  another side, is then drawn in red. What an arrow says is taken as certain,
  so a line that disagrees with an arrow is the one in red; an arrow turns red
  itself where the lines on the board would have it travelled backwards, or
  set it against another arrow.
- 「内側・外側を表示」 / **Show inside/outside** (off): shows those labels, a filled
  dot for inside and a white dot with a dark ring for outside, and round a
  number a ring in the same colours. The marks lie above the walls, the ledges
  and the frame, each on a light halo, so that a dot stays a dot on the dark
  end of a wall; where a finger is the pointer they are larger. Points on the
  frame are always outside and stay unmarked. The legend says where the marks
  sit and how to read them: 「交点：● 輪の内側　○ 輪の外側　となり合う交点で印が違えば、そのあいだに線が通ります。」 /
  "Grid points: ● inside the loop  ○ outside the loop  A line passes between
  two neighbouring grid points of different kinds."
- 「線を色分け」 / **Colour chains** (off): every chain of joined lines is drawn in
  a colour of its own, and an arrow in the colour of the chain it is a piece
  of, so that the two ends of one chain are easy to tell from the ends of
  another. The legend says 「つながっている線は同じ色です。同じ色の端どうしをつなぐと輪が閉じます。」 /
  "Lines that are joined have one colour. Joining two ends of the same colour
  closes a loop." No two chains on the board ever have one colour, so the
  legend holds however many chains there are. A chain keeps its colour while
  it grows. When two chains are joined, the smaller takes the colour of the
  bigger; when a chain is cut, the bigger part keeps the colour. A new chain
  takes the first colour that no chain has. Undo and Redo bring the colours
  back with the lines. The first twelve colours are picked by hand, the first
  of them the usual colour of a line: blues, a pink, a dark green, a wine
  red, a grey, violets and a brown. Beyond twelve chains the colours are
  generated: each is, of all the colours a chain may have, the one farthest
  from every colour before it, and there are several hundred of them, more
  than the largest board has chains. All of them keep clear of the red of a
  warning, the orange of a hint, the green of the solved loop and the dark
  blue of an arrow, and are dark enough to be read on white and on the tint
  of a lake. A red line stays red: the warning colour goes before the colour
  of the chain. The finished loop looks as it does without the assist: green
  when solved, the plain colour of a line after the solution was shown, with
  dark arrows.
- 「市松模様」 / **Checkerboard** (on; only for puzzles with a line count):
  every open cell is tinted in one of two faint greys, far enough apart to
  be told at a glance on a phone, the darker where its
  row and its column, counted from 0, add up to an even number. These are
  the dark and light cells of the tips and of the hint of a count of
  colours. Black cells keep their own look. The tints lie under everything
  else on the board, right above its white (and the tint of a lake), and
  they are greys, so that the shades of a hint, in its own colour, stay the
  stronger ones. The cells that a hint tints give their grey up while it is
  on show: they have the hint's colour over white, as without the
  checkerboard, and a count of colours there shows the same dark and light
  cells in its own two shades. The figures of the rules and the swatches
  under a hint keep their own shades. The legend says 「市松模様：輪は濃いマスと薄いマスを交互に通ります。」 /
  "Checkerboard: the loop alternates between dark and light cells." With
  the switch off the board is drawn as without the assist. A visitor whose
  stored choices are older than the switch finds it on.

The id of the sample and its `meta` are lab data, in the words of the lab and
not of the page. They show only where the address asks for them with `?dev`
before the fragment, as in `demo.html?dev#demo-posts-6`: then they sit at the
bottom of the page in a folded block, 「この問題のデータ（開発用）」 or "About this
puzzle (lab data)". Without `?dev` the page has no such block.

A language chosen with the switch, the assists and the variants whose rules are
folded away are remembered in `localStorage` (key `loop-player:prefs`) where the
browser allows it. So is what the rules panel has shown (key `loop-player:seen`):
a short fingerprint of every sentence, tip and caption of a figure, not the
texts. Without storage the page remembers it for the visit; where the entry is
missing or damaged, a panel that was folded away shows once more.

A board is never lost. While the page is open, every puzzle keeps its marks,
its undo history, its clock and its count of hints; choosing another puzzle and
coming back finds them as they were. The clock of a puzzle stands while another
puzzle is on screen and goes on with the next move. Where `localStorage` is
usable, the marks, the time, the hints and what became of the run (solved, or
the solution shown) are also written there, one entry per puzzle
(`loop-player:board:<sample id>`), with every move and when the page is hidden
or goes, and they come back after a reload; the undo history does not. All that
the page works out from the marks comes back with them: the automatic ×, the
red of a broken rule or of a clue, the chains in colours (worked out anew, so
a chain may have another of the colours than before). What was only said or
shown does not come back: a message, the marks that Check found, a hint on
show. An entry
carries a fingerprint of its puzzle (size, blocked cells and clues), and marks
only come back to the puzzle they were made on: a rebuilt page that has another
puzzle under an old id starts that puzzle empty, and leaves the old entry alone
until a mark is set. A damaged entry counts for nothing, and whatever an entry
says, no mark lands on a wall and no arrow loses its segment. **Reset** clears
the entry along with the board, and Undo brings both back; of a puzzle that
has earned its mark the entry stays, with an empty board and that mark.

Storage counts as soon as it can be read. One that takes nothing more, because
it has filled up, still gives back the boards and the choices it holds. A write
that fails is passed over without a word: what was done after the last write
that worked holds for the visit and is gone with the page, so a board can come
back as it was when it was last written.

A puzzle that the player has solved has a mark behind its name in the puzzle
selector, on this visit and on later ones: ★ for a solve without a hint, ✓ for
one with hints. Once a puzzle of the page has a mark, a small line under
the two selectors says what they mean, on every screen: 「★ ヒントなしでクリア　✓ ヒントを使ってクリア」 /
"★ solved without hints  ✓ solved with hints". The list itself holds
puzzles only, and the selector has no title. The room of that line is kept
from the start, so the board does not move when the line first shows with
a solve. The line that says that a puzzle is solved shows the mark of the run
beside it, 「クリア！ ★ ヒントなし」 or 「クリア！ ✓ ヒント 3 回」, and under it a
line says what the marks of the list mean: 「問題一覧の ★ はヒントなしで、✓ はヒントを使ってクリアした問題です。よいほうの印が残ります。」 /
"In the list of puzzles, ★ marks a puzzle solved without hints and ✓ one
solved with hints. The better mark stays." Showing the solution earns no mark. A mark belongs to the puzzle and not to a run: Reset, which starts a new
run, leaves it, and of several runs the better result stays, so a star is not
lost to a later solve with hints and a tick becomes a star. An entry in
storage holds it as `best` beside the run; an entry of an earlier page, which
has no `best`, has earned what its run says.

## Checks

```sh
node lab/player/tests/run.mjs
```

builds the demo page (a samples file of version 1) and a page of small test
boards (version 2) into a scratch directory, opens them from `file://` in
headless Chromium, on a desktop viewport and on an emulated phone, and exits
non-zero if a check fails. It needs Node 22 and a Playwright installation that
`require("playwright")` can find; nothing is downloaded or installed.

| Option | Effect |
|---|---|
| `--out <dir>` | Scratch directory for the built pages. Default: a fresh directory under the system's temporary directory (or `$LOOP_PLAYER_SCRATCH`), removed again when everything passes. |
| `--shots <dir>` | Also save screenshots of what the checks look at. A check sees the same page with and without them. |
| `--only <text>` | Run only the checks whose name contains the text. |
| `--list` | Print the names of the checks. |

`tests/model.mjs` is a second, independent implementation of the conventions of
`lab/README.md` (ids, loops, inside points, clue semantics). The checks use it to
verify the demo samples and to compare what the page shows with what should be
there. `tests/fixtures.mjs` holds the small boards for targeted checks.
`tests/counting-page.mjs` builds a page of its own with one board whose trace
has long notes that count, for the checks of the status under a hint.

The page exposes a read-only `window.loopPlayer` for the checks. Nothing in it
changes the page, and what it returns are copies; only `grid(n)` hands out the
grid the page itself works with, which is not to be written to.

| Member | Returns |
|---|---|
| `grid(n)` | The grid of an `n`×`n` board as the page numbers it: the ids of cells, sides and points and how they touch. |
| `sample()` | The id of the puzzle on screen. |
| `samples()` | The ids of all usable samples, in the order of the file. |
| `variants()` | The variants as `{ id, samples }`, with the ids of their samples. |
| `marks()` | Per side `0` (nothing), `1` (segment) or `2` (×). The side of an arrow holds `1` from the start. Automatic × marks are not in here. |
| `given()` | Per side `1` where an arrow gives the segment, else `0`. |
| `view()` | Where the board is on the screen, in viewport coordinates (CSS pixels from the top-left corner of the window, as `getBoundingClientRect` and the `clientX`/`clientY` of a pointer event give them, not page coordinates): `left` and `top` of the top-left corner of the grid (the corner of cell (0, 0)), `cell` the width of a cell, `n` the size of the board, `loop` the width of a line, `post` the radius of a post. The centre of cell (r, c) is at `left + (c + 0.5) * cell`, `top + (r + 0.5) * cell`. The values hold until the page scrolls or is laid out anew, so read them again after either. |
| `derived()` | The bookkeeping on the marks. Per side: `auto` (`1` for an automatic ×), `flow` (`0` unknown, `1` travelled from the first cell of the side to the second, `2` the other way) and `wrong` (`1` for a line against a one-way side or an arrow) as the labels of the points tell them, `read` and `clash` for the same two as they are read off the board without the labels, `broken` (`1` for a line that breaks the base rule as it stands). Per point: `label` (`-1` unknown, `0` outside, `1` inside). Per clue: `state` (`""`, `"ok"` or `"bad"`) and `tally` (the drawn lines it counts). `loop` says whether the lines are the one loop through every open cell; every side without a line then counts as closed, so each clue is `"ok"` or `"bad"` and every point has its label. |
| `chains()` | The chains of the lines, whether or not their colours are on show. Per side: `of` (the number of its chain, `-1` without a line) and `colour` (the place of the chain's colour in `colours`, `-1` without a line). `colours` are the colours for chains, as `#rrggbb`: the twelve picked by hand, and further ones as far as the chains on the board use them. |
| `chainColour(k)` | The colour of place `k` among the colours for chains, as `#rrggbb`: one of the twelve picked by hand for `k` below twelve, a generated one beyond. |
| `run()` | The run of the puzzle on screen: `running`, `finished` (`""`, `"solved"` or `"revealed"`), `hints`, `elapsed` (milliseconds on the clock), `complete` (`""`, `"solution"`, or `"other"` for another loop that satisfies every clue), and the two numbers the clock is kept in (`since`, `banked`). With it `best`, which belongs to the puzzle and not to the run: what the player has earned on it so far (`0` nothing, `1` a solve with hints, `2` a solve without). |

## Sample file

A samples file is one JSON document; `lab samples` (from `lab-cli`) writes one.
The page reads version 2, shown here, and version 1 (below). Ids follow
`lab/README.md`: cells `r * n + c`, vertical sides first, points
`pr * (n + 1) + pc`.

```jsonc
{
  "version": 2,
  "variants": [
    {
      "id": "posts",                       // referenced by samples[].variant
      "name": { "en": "...", "ja": "..." },
      "rules": [                           // shown above the board, in this order
        { "en": "...", "ja": "..." },
        { "en": "...", "ja": "...", "when": "walls" }   // only for a puzzle that meets the condition
      ],
      "tips": [                            // optional; shown under the rules
        { "en": "...", "ja": "..." },
        { "en": "...", "ja": "...", "when": "walls" }   // a tip takes a condition as a rule does
      ]
    }
  ],
  "samples": [
    {
      "id": "posts-8-medium",
      "variant": "posts",
      "label": { "en": "8×8 Medium", "ja": "8×8 ふつう" },   // shown in the puzzle selector
      "puzzle": {                          // serde form of lab_core::Puzzle
        "n": 8,
        "blocked": [false, true, "..."],   // per cell
        "clues": [
          { "kind": "wall", "side": 12 },
          { "kind": "post", "point": 20, "n": 3 },
          { "kind": "one-way", "side": 7, "forward": true },
          { "kind": "arrow", "cell": 3, "dir": "E" },
          { "kind": "line-count", "vertical": true, "index": 3, "n": 4 },
          { "kind": "count", "sides": [1, 2, 3], "n": 2 },
          { "kind": "lake", "cells": [9, 10, 17] }
        ]
      },
      "solution": [true, false, "..."],    // per side: the loop crosses it
      "steps": [                           // optional solver trace, in order
        {
          "id": "count",                     // optional, not shown: the technique
          "kind": "post",                    // optional, not read: the case of the technique
          "technique": "Exact count",        // text, or { "en": "...", "ja": "..." }
          "marks": [[12, "line"], [13, "cross"]],
          "note": "optional explanation",    // text, or { "en": "...", "ja": "..." }
          "focus": {                         // optional: what the step looks at
            "cells": [], "points": [20], "sides": [],
            "clues": [1]                     // the clues it rests on, as places in puzzle.clues
          }
        }
      ],
      "meta": { "tier": "local", "board": 1 }   // free-form, shown with the lab data
    }
  ]
}
```

The example shows what the page reads, with every kind of clue in one puzzle.
`lab samples` writes a narrower file, and `lab verify` holds a file to it: the id
of a sample is its variant, a hyphen and a tag, as in `posts-8-medium`; a puzzle
has walls and the clues of its variant (`post` for `posts`, `one-way` and `arrow`
for `oneway`, `line-count` for `fords`, `lake` for `lakes`) and never a `count`
clue; a sample always has its steps, and a step its `id` and its `focus`, and its
`technique` and `note` in both languages; `meta` has the four entries `tier`,
`clues`, `techniques` and `board` and no other.

Of a step the page shows `technique` and `note` and puts `marks` on the board.
Its `id` decides how the focus is drawn in three cases: `colour-count` (the
cells as a checkerboard with an outline), `two-ways-in` (the cells with an
outline) and `count` (in a file that names no clues, the number at its one grid
point is the clue). Every part of `focus` may be missing, and an id in it that
the board does not have is left out. In a file of `lab samples` the cells of a
region step are the whole region and its sides the boundary sides that carry no
×; an older file gave only the shorter of the two lists, and the page then
draws what it has.

The conditions of a rule or a tip (`when`), which the page works out from the
puzzle:

| `when` | The puzzle has |
|---|---|
| `open` | no blocked cell |
| `blocked` | a blocked cell |
| `walls` | a `wall` clue |
| `arrows` | an `arrow` clue |

Version 1 is the older shape, without conditions and tips: the rules of a variant
are one list of sentences per language, `"rules": { "en": ["..."], "ja": ["..."] }`,
and a label is plain text, `"label": "8×8 Medium"`, shown in both languages.
The page tells the two shapes apart field by field, whatever `version` says; a
file without `version` is read as well, any other version is refused.

Clue semantics (all on top of the base rule: one closed loop through every open
cell, never into a blocked cell):

- `wall`: the loop never crosses this side.
- `post`: exactly `n` of the sides meeting at this grid point are crossed.
- `one-way`: the loop may cross this side only in one direction, or not at all;
  `forward` is from the side's first cell (west or north) to its second.
- `arrow`: the loop leaves this cell through its side in direction `dir`.
- `line-count`: exactly `n` sides of one full grid line are crossed; vertical line
  `index` separates columns `index - 1` and `index`, horizontal line `index`
  separates rows `index - 1` and `index`.
- `count`: exactly `n` of the listed sides are crossed.
- `lake`: the loop enters this group of cells once, passes through all of its
  cells and leaves once.

Whenever a puzzle has a `one-way` or `arrow` clue, the loop is read clockwise: the
inside of the loop is on the right-hand side of the direction of travel.
