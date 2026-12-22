# Rule lab

Which rules should the puzzle have? This document records how the question was
approached, what was measured, and what was left out and why. The code it refers
to lives in `lab/`.

**Status:** the desk study (sections 2 to 4), the measurements (section 5), the
search for existing puzzles (section 6) and the play-tests (section 7) are
complete. The rule is chosen: Line counts, under the name Zebra Loop
(section 9).

## 1. The question

The starting point is a known genre, usually called Simple Loop (Barred Simple
Loop when sides carry walls): on a square grid, draw one closed loop that passes
through every open cell exactly once, moving orthogonally; some cells are
blocked and some sides carry a wall the loop cannot cross. Walls and blocked
cells are the only clues.

A desk estimate before any code suggested that this rule set is shallow. Its
usual techniques are few (a cell with two exits uses both, a cell with two
segments is full, no early small loop, junctions, a region needs two entrances,
a boundary is crossed an even number of times, checkerboard counting), and a
wall set thinned down to bare uniqueness is mostly solved by the first three
plus a handful of harder spots. Difficulty then comes from the size of the board
and the number of blocked cells rather than from the reasoning.

The lab therefore looks for an addition to the base rule that

- is clear at first sight,
- supports a variety of techniques, also at one board size,
- lets a generator aim at a difficulty, and
- can be generated quickly and verified exactly.

Boards are square. The working titles below are placeholders: the name and the
theme of the puzzle are decided after the rules, and they will stay clear of the
names of existing products.

## 2. Candidates

All candidates share the base rule. As the sample page states it for a board
with black cells and walls:

> Draw one closed loop that passes through every cell except the black ones
> exactly once. The line runs from the centre of a cell to the centre of a
> neighbouring cell (up, down, left or right) and never enters a black cell.
> The loop cannot cross a wall (thick line).

| Id | Working title | Added rule | Clues on the board |
|---|---|---|---|
| `walls` | Walls only (control) | none | walls |
| `posts` | Corner numbers | A number on a grid point tells how many of the four sides meeting there the loop crosses. Points without a number can be anything. | numbers on grid points, a few walls |
| `oneway` | One-way | The loop is one-way and runs clockwise. A ledge may be crossed only towards its teeth, or not at all. For first puzzles: an arrow is a piece of the loop that is already drawn; the loop runs along it in the direction of the arrow. | ledges on sides, a few walls, in first puzzles sometimes arrows |
| `fords` | Line counts | A number outside the grid tells how many times the loop crosses that grid line. Lines without a number can be anything. | numbers in the margin, a few walls |
| `lakes` | Lakes | A tinted region is passed in one go: the loop enters it once, visits all of its cells and leaves it once. | tinted regions, a few walls |

The exact sentences shown to a player, in English and Japanese, are in
`lab/variants/src/text.rs`.

Two candidates changed after the desk review:

- **One-way.** A one-way side drawn as an arrow reads as "the loop goes here",
  which is false wherever the loop does not cross the side. In the measured
  puzzles the loop leaves nine in ten one-way sides uncrossed at the first tier,
  and about half above it. The side is drawn as a ledge instead: a bar with
  teeth on the downstream face, a barrier that can be passed one way. Arrows in
  a margin round the frame show the clockwise direction.
- **Lakes.** Regions that partition the board make a different, known puzzle,
  and regions whose shape allows a single path give their inside away. Lakes are
  therefore disjoint stretches of the solved loop that cover only part of the
  board, and a stretch is used only if its cells can be walked in at least two
  ways.

## 3. Desk study

Twenty candidate rule sets, three each from five angles (an existing genre moved
onto this board, casual players, a generator's needs, technique variety, theme)
and five brought in at the start, were reduced to nine families of mechanics.
Each family was checked against the 1072 loops of the open 6×6 board by
exhaustive enumeration: worked examples, claimed techniques, and how often a
clue set determines the loop. No unsound technique turned up; candidates fell on
depth, clarity or generation.

Findings that shaped the lab:

1. **One engine, two layers.** Every candidate is expressed by (a) counters,
   "exactly *k* of these sides are crossed" (a wall, a corner number, a line
   count, the outline of a lake), and (b) a label per grid point, inside or
   outside the loop, where a side is crossed exactly when the labels of its two
   end points differ (one-way sides and arrows; also a solving technique for the
   counting clues). The variants are plug-ins on one engine.
2. **Weak clues are deep.** Share of the sides settled by the first mechanical
   propagation on small samples of 8×8 puzzles: arrows 91%, walls 66%, lakes
   56%, one-way sides 27%, corner numbers 23%. The less a single clue says, the
   more reasoning a puzzle asks for.
3. **The number of clues is not a difficulty lever.** Clue sets thinned under a
   cap and clue sets thinned to bare uniqueness differ by nought to two clues.
   Difficulty has to come from the reasoning a puzzle is allowed to demand
   during thinning, and from the mix of clue kinds. Puzzles that are merely
   unique are not worth publishing.
4. **Solved boards can be sampled uniformly, and solutions counted exactly.** A
   row-by-row count over frontier states handles all loops of a 12×12 board
   (about 1.08 × 10^18): in 1.5 s of Python at the desk, in about 30 ms in
   `lab/frontier`.

Desk scores (1 to 5; 5 is best, for cost 5 is cheapest). Three independent
reviewers each scored their own field: one clarity, one depth, one generation,
originality and cost. Clarity, depth and generation are rounded means of that
reviewer's marks, originality and cost are single marks, and the row of the
control is an estimate without a review. Originality was marked from memory;
what a search found afterwards is in section 6:

| Candidate | Clarity | Depth | Generation | Originality | Cost |
|---|---:|---:|---:|---:|---:|
| Corner numbers | 4 | 5 | 4 | 2 | 4 |
| One-way | 3 | 4 | 4 | 4 | 2 |
| Line counts | 4 | 3 | 4 | 4 | 4 |
| Lakes | 5 | 3 | 3 | 2 | 3 |
| Walls only | 5 | 2 | 5 | 1 | 5 |

The clarity of one-way and the generation score of lakes already assume the two
changes of section 2; before them the marks were 2 and 2.7, and both would have
failed. For line counts, generation and cost are the marks of a variant with
counts on stretches of a line; numbers in the margin for whole lines, the
variant of section 2, got 3 and 5.

What the desk study expected of each candidate, and what could sink it:

- **Corner numbers.** Techniques: tallying a number; a 1 next to the border and a
  2 next to a corner; pairs of neighbouring numbers; the two cells diagonally
  across a number; inside/outside labels. Related to Slitherlink: seen from the
  dual grid, where cells become dots, it is Slitherlink with a loop that uses
  every dot (6.2). Here the loop runs through the cells and a number is never
  under the line. Risks: reads as a known genre in disguise; numbers are small
  on a phone.
- **One-way.** Techniques: the border flows clockwise; one way in and one way out
  of a cell; segments that run side by side flow in opposite directions; a
  crossed side has the inside on its right; corner audits of a cell. Lines with a
  direction exist (Nagareru-Loop; Icebarn, a line from IN to OUT); the desk
  study knew of no fixed direction of travel and of no one-way sides that may
  stay unused, and 6.3 has what a search found. Risks: direction is hidden
  state, so clarity depends on the drawing and on showing the flow; a puzzle
  whose one-way sides could all be walls adds nothing.
- **Line counts.** Techniques: tallying a line; pairing crossings next to the
  border; segments along a row from the counts of the two lines beside it;
  checkerboard arithmetic across a line; the counts add up to the number of
  cells. Counts in the margin are familiar from other genres; the desk study
  knew of none that counts the crossings of a grid line (6.4). Risks: 2(n − 1)
  clues for n² cells do not fix the loop on larger boards, so walls stay; the
  hard end is one family of arithmetic.
- **Lakes.** Techniques: an outline is crossed exactly twice; a lake of *k* cells
  holds *k* − 1 segments; dead ends are ends of the stroke; checkerboard colours
  of the two ends; narrow necks. Close to Entry Exit, which uses a full
  partition; closer than the desk study took it to be (6.5). Risks: the
  techniques are the base techniques made local; medium depth.

Of these the ladder of section 5 names tallying (*exact count*), the direction
of travel, inside and outside, the corner check and colour counting; neighbouring
numbers fall under *wide patterns*, the other patterns round a number under
*block patterns*, and the rest has no technique of its own.

## 4. Rejected and parked ideas

- **Marks for corners of land** (a cell symbol counts how many of its corners are
  inside the loop): a deep idea and the fairest on paper (every sampled puzzle
  fell to assumptions of at most four rounds), rejected for clarity.
  Telling the kinds of symbol apart rests on an inside and an outside that the
  player cannot see without extra marking from the first puzzle on. Parked as a
  possible later mode.
- **Straight and turn marks in cells:** rules about single cells, with no
  technique between them and look-ahead: 16 of 36 sampled 8×8 puzzles thinned to
  bare uniqueness needed unbounded or nested look-ahead.
- **Regions as a full partition of the board:** an existing genre; merging
  regions is not a monotone way to weaken a clue set; shallow.
- **Hidden blocked cells with counts per row and column:** the counts say nothing
  local, solving leans on look-ahead, a third kind of input is needed, and random
  layouts of blocked cells rarely admit a loop at all.
- **Lengths of straight runs, as numbers in cells or as lists in the margin:**
  placement logic only. The numbers cannot do without walls as a second kind of
  clue (with every number shown, 80 of the 1072 loops of 6×6 stay ambiguous);
  the lists fixed the loop without walls on every board tried, but are coarse
  (2n lists per board, each a large block of information). Parked as a possible
  separate mode.
- **Inside/outside dots:** a dot is a stronger clue than a wall, so puzzles get
  shallower, not deeper.
- **Numbered waypoints:** too close to an existing product.
- **One blocked cell per row and column:** impossible for half of the board
  sizes by parity.
- **A limit on the length of straight runs:** hardly any loop complies.
- **Rectangular boards:** not examined; square boards were a premise set before
  the desk study (section 1).

## 5. Measurements

The tables behind this section are in [`rule-lab-tables.md`](rule-lab-tables.md),
the unedited output of `lab report` (see section 8). Candidates appear there
under their ids.

### 5.1 Method

**Boards.** All candidates are measured on the same solved boards: loops drawn
uniformly at random from all loops of a board. There are 200 boards each of 6×6
and 8×8 and 100 of 10×10, both without blocked cells and with two of them, and 10
open boards of 12×12, mainly for the times. With blocked cells the draw has two
stages: first the two cells, every pair that leaves a board with a loop being
equally likely, then a loop of that board.

**Puzzles.** For a board, a candidate and a tier, the generator reads every clue
the candidate allows off the solution and then removes or weakens clues one at a
time for as long as the puzzle stays solvable within the tier: first the walls,
then the candidate's own clues, in random order within each group. One-way has
two groups of its own instead: first the sides the loop does not cross, where a
wall is weakened to a ledge or removed in one visit, then the crossed ledges.
The generator keeps the result if no lower tier solves it; otherwise it starts
again from a fresh full set and another order, four attempts in all. "A board
gives a tier" means that one of these attempts ended in a puzzle that needs
exactly that tier. If none did, the puzzle of the highest tier reached stays in
the rows (17,756 of the 52,520: none at the first tier, 57% to 77% of the
puzzles at the two top tiers of each scale). One-way gets one more first-tier
puzzle per board, made with the *tutorial* profile of 5.4 (`oneway-tutorial` in
the tables), which makes 26 puzzles per board and scale. All 52,520 puzzles of
the two runs have exactly one solution, checked by search one by one.

**Two scales.** "Solvable within a tier" is defined twice.

- The *agnostic* scale knows no techniques. A puzzle is *easy* if the plain rules
  settle it without any assumption (a cell has two lines, no early loop, a clue
  has its count, and for one-way puzzles the direction of travel). *medium*,
  *hard* and *expert* add the bookkeeping of inside and outside and single
  assumptions that are refuted within one, two and four rounds of forced moves;
  *minimal* is thinned to bare uniqueness. The scale treats all candidates alike
  and was fixed before any technique was written.
- The *named* scale is built on the ladder of `lab/rate`, whose first 15
  techniques (of 17) are taken in five rungs. *basic*: a cell with two lines is
  full, a cell with two exits uses both, no early loop, a clue that has reached
  its count, and for one-way puzzles the direction of travel. *local*: the ways
  through one cell, inside and outside, and whatever follows from the corners of
  one cell or of a 2×2 block. *regions*: a part of the board needs two ways in,
  colour counting, 2×3 blocks. *what-if-1* and *what-if-2*: everything below
  plus assumptions refuted within one and two rounds. Assumptions that take
  three rounds or more lie above the top rung and appear only in the full trace
  described next. This is the kind of scale a product rates, generates and
  explains with.

Every puzzle of both runs is also run once through the full ladder, cheapest
technique first, which gives the steps and techniques quoted below. The ladder
solves all but 379 puzzles, all of the tier *minimal*: no single assumption
solves them. The four basic techniques and the direction of travel are not
counted as steps.

### 5.2 Range of difficulty from one board

Share of the boards that give a puzzle of exactly each of the first three tiers.
"+2" stands for two blocked cells. Shares are rounded as `lab report` prints
them: an exact half goes to the even number (0.5% reads 0%, 88.5% reads 88%).

Agnostic scale (easy, medium and hard):

| Candidate | 6×6 | 6×6 +2 | 8×8 | 8×8 +2 | 10×10 | 10×10 +2 | 12×12 |
|---|---:|---:|---:|---:|---:|---:|---:|
| Walls only | 0% | 0% | 4% | 2% | 18% | 12% | 40% |
| Corner numbers | 84% | 42% | 99% | 91% | 100% | 98% | 100% |
| One-way | 48% | 4% | 88% | 46% | 99% | 92% | 100% |
| Line counts | 57% | 24% | 95% | 85% | 100% | 100% | 100% |
| Lakes | 28% | 10% | 48% | 25% | 63% | 58% | 80% |

Named scale (basic, local and regions):

| Candidate | 6×6 | 6×6 +2 | 8×8 | 8×8 +2 | 10×10 | 10×10 +2 | 12×12 |
|---|---:|---:|---:|---:|---:|---:|---:|
| Walls only | 34% | 4% | 76% | 57% | 91% | 85% | 100% |
| Corner numbers | 62% | 39% | 96% | 94% | 100% | 100% | 100% |
| One-way | 28% | 6% | 79% | 52% | 93% | 96% | 100% |
| Line counts | 32% | 24% | 84% | 82% | 100% | 99% | 100% |
| Lakes | 94% | 77% | 100% | 100% | 100% | 100% | 100% |

Each rung of the named scale on the open 8×8 boards, and the two what-if rungs
on the open 10×10 boards:

| Candidate | basic | local | regions | what-if-1 | what-if-2 | what-if-1, 10×10 | what-if-2, 10×10 |
|---|---:|---:|---:|---:|---:|---:|---:|
| Walls only | 100% | 100% | 76% | 6% | 0% | 16% | 5% |
| Corner numbers | 100% | 100% | 96% | 76% | 94% | 92% | 100% |
| One-way | 100% | 100% | 79% | 32% | 32% | 52% | 52% |
| Line counts | 100% | 84% | 100% | 76% | 91% | 96% | 100% |
| Lakes | 100% | 100% | 100% | 86% | 34% | 95% | 46% |

- The first tier never fails, for any candidate or board.
- Larger boards give more. At 6×6 only corner numbers on boards without blocked
  cells (agnostic scale) and lakes (named scale) pass 70%; from 8×8 on most
  candidates do, except on the agnostic scale at 8×8 with blocked cells, where
  only corner numbers and line counts pass.
- Blocked cells make puzzles easier: two of them take one-way at 8×8 from 88% to
  46% on the agnostic scale and from 79% to 52% on the named one. Only one share
  in the two tables rises with them: one-way at 10×10 on the named scale, 93% to
  96%.
- The control is shallow on the agnostic scale and looks better on the named one.
  The reason is in 5.3: its *regions* puzzles need the techniques of that rung,
  but only a handful of steps.
- Among the candidates the scales disagree most about lakes (the control differs
  as much: 4% against 76% at 8×8). Lake puzzles are solved by colour counting,
  which the agnostic scale can only see as assumptions.
- Above the *regions* rung, corner numbers and line counts keep giving puzzles on
  most boards, lakes mostly at *what-if-1* only, one-way on a third to a half of
  the boards, and the control hardly at all.

### 5.3 What solving takes

Puzzles of the named scale on boards without blocked cells: steps after the
basic techniques and different techniques among them (medians).

| Candidate | 8×8 local | 8×8 regions | 8×8 what-if-1 | 10×10 local | 10×10 regions | 10×10 what-if-1 |
|---|---:|---:|---:|---:|---:|---:|
| Walls only | 3 / 2 | 6 / 3 | 8 / 4 | 6 / 2 | 9 / 3 | 8 / 3 |
| Corner numbers | 7 / 2 | 10 / 4 | 12 / 5 | 14 / 3 | 17 / 4 | 19 / 5.5 |
| One-way | 13 / 3 | 14 / 4 | 15 / 5 | 22 / 4 | 24 / 5 | 26 / 6 |
| Line counts | 1 / 1 | 6 / 2 | 10 / 4 | 3 / 2 | 12 / 3 | 16 / 4 |
| Lakes | 3 / 2 | 9 / 3 | 13 / 4 | 4 / 2 | 16 / 4 | 21 / 5 |

Which techniques those steps are: mean steps per puzzle of the *regions* rung at
8×8 without blocked cells (a dot: none at all; one-way also has 5.0 steps of
direction of travel, which belong to the basic rung; the two 0.1 of lakes are
30 steps in 200 puzzles, 0.15, which `lab report` prints as 0.1 because the
quotient it stores lies just below 0.15).

| Candidate | Ways through a cell | Inside and outside | Cell patterns | Block patterns | Two ways in | Colour count | Wide patterns |
|---|---:|---:|---:|---:|---:|---:|---:|
| Walls only | 3.4 | 0.2 | · | 0.4 | 0.7 | 1.1 | · |
| Corner numbers | 1.5 | 0.4 | · | 6.3 | 0.6 | 0.9 | 1.0 |
| One-way | 3.9 | 0.3 | 4.8 | 3.3 | 0.2 | 0.7 | 1.1 |
| Line counts | 1.3 | 0.2 | · | 0.7 | 0.2 | 4.3 | 0.0 |
| Lakes | 2.9 | 0.1 | · | 1.1 | 0.1 | 4.7 | 0.2 |

- **Corner numbers** are solved around the numbers: more than half of the steps
  are patterns of a 2×2 block with its number in the middle. The ladder files all
  of them under one technique, so the count of different techniques understates
  the variety a player meets (a 3 in the open, a 1 at the border, and so on). Two
  numbers side by side are a different technique, *wide patterns* (2×3 blocks;
  1.0 step per puzzle, six in ten of them with a number on both inner points of
  the block).
- **One-way** has the most even profile: direction of travel, the corners of a
  cell, the ways through a cell and 2×2 blocks each give three to five steps.
  Already its *local* puzzles take 13 steps.
- **Line counts** and **lakes** are one family of arithmetic. Their *local* rung
  is nearly empty (one and three steps at 8×8), so a second tier has little to
  set it apart from the first, and what the *regions* rung adds is colour
  counting (4.3 and 4.7 steps per puzzle).
- **Walls only** needs few steps where it gives puzzles: on the boards of the
  table 3 to 9 up to the *what-if-1* rung, and at *regions* and *what-if-1* no
  more than any candidate (over all boards 2 to 14.5; at 6×6 with two blocked
  cells lakes need fewer at *regions*, 2 against 3). Its rare *what-if-2*
  puzzles, one at 8×8 and five at 10×10, take 17 steps and a median of 16.
- The corner check produced one step in all 52,520 puzzles.

The agnostic tiers seen through the ladder (8×8, open boards): share of the
puzzles that the named techniques solve without any what-if, and the lowest rung
that solves them.

| Candidate | medium | hard | lowest rung of the hard puzzles |
|---|---:|---:|---|
| Walls only | 98% | 75% (of 8) | regions 6, what-if-1 2 |
| Corner numbers | 91% | 15% | local 3, regions 26, what-if-1 26, what-if-2 143 |
| One-way | 96% | 75% | local 62, regions 70, what-if-1 20, what-if-2 25 |
| Line counts | 80% | 17% | regions 32, what-if-1 33, what-if-2 125 |
| Lakes | 52% | 20% | regions 19, what-if-1 21, what-if-2 55 |

So most of what the agnostic scale calls medium is plain technique work (for
lakes, half of it), while most of the hard puzzles of corner numbers, line
counts and lakes are trial and error in the terms of the ladder. The reverse
also happens: the named techniques solve, without any assumption, puzzles for
which the agnostic scale needs deep assumptions (of the 191 *regions* puzzles of
corner numbers at 8×8, 89 need two or more rounds) or finds no single assumption
at all (54 of the 14,369 puzzles that were made for one of the first three
rungs and need exactly it, 33 of them line counts and 20 one-way). The two
scales measure different things; a product should be built on the named one,
where a tier is a promise about the techniques a player needs.

### 5.4 Clues

Median clues of a puzzle of the *regions* rung, on boards without blocked cells:

| Candidate | 8×8 | 10×10 |
|---|---|---|
| Walls only | 15 walls | 26 walls |
| Corner numbers | 12 numbers | 21 numbers |
| One-way | 2 walls, 9 crossed and 7 uncrossed ledges | 4 walls, 14 crossed and 14 uncrossed ledges |
| Line counts | 3 walls, 9 counts | 8 walls, 13 counts |
| Lakes | 2 walls, 5 lakes of 36 cells together | 3 walls, 9 lakes of 60 cells together |

- **The number of clues is hardly a lever**, as the desk study said. At 8×8
  without blocked cells corner numbers have 16 numbers at the first tier and 12
  to 13 at every other one, on both scales; line counts stay at 12 to 13 clues
  and the control at 14 to 16 walls; one-way has 17 clues at the first tier and
  19 to 21 above it, where ledges stand in for walls (7 walls, then 2 to 3). The
  exception is lakes: 11 clues at the first tier and 5 to 6 above it on the
  agnostic scale, and 11, 10, 7, 6, 6 up the rungs of the named one. The walls
  go (6 at the first tier, 1 to 2 from the third on); the lakes stay.
- Corner numbers hardly need walls: 97% of their puzzles have none, the others
  one to three. The thinning tries the walls first, while every number is still
  on the board.
- Line counts need more walls as the board grows, because the 2(n − 1) lines of a
  board cannot hold the loop on their own: at the third tier 3 walls at 8×8 and
  8 to 9 at 10×10 without blocked cells (3 to 4 and 7 to 11 over all tiers), 1
  to 2 and 6 with two blocked cells (1 to 3 and 4 to 9).
- Clues that settle a side all by themselves are rare: the median is one or none
  per puzzle in most groups and never more than two.
- **One-way puzzles of the first tier are often not one-way puzzles.** In about
  a quarter of them at 8×8 without blocked cells (seven in ten at 6×6, one in
  ten at 10×10; with two blocked cells more at 6×6 and 8×8, 171 of 200 and 40%
  to 52%, but not at 10×10, 6% to 8%) the loop crosses no ledge, so every ledge
  could as well be a wall. From the second tier on this is rare: 6 of the 3,965
  puzzles that need exactly the tier they were made for, all of them on 6×6
  boards with two blocked cells. Above the first tier about half of the ledges
  of a puzzle are crossed. A first puzzle therefore needs the
  *tutorial* profile, which shows two crossed ledges and keeps the arrows the
  thinning cannot remove (none on half of the 6×6 boards without blocked cells
  and on three quarters of those with two; a median of two at 8×8 and four at
  10×10, one fewer with blocked cells): with it the loop always crosses a ledge.

### 5.5 Time

Milliseconds to make one puzzle on a board without blocked cells, all attempts
together, on one core of a four-core machine whose other cores are busy with the
same study: median / slowest.

| Candidate | 8×8 regions | 10×10 regions | 12×12 regions | 10×10 what-if-2 |
|---|---:|---:|---:|---:|
| Walls only | 5 / 11 | 12 / 27 | 19 / 55 | 42 / 73 |
| Corner numbers | 8 / 23 | 23 / 61 | 66 / 100 | 64 / 230 |
| One-way | 22 / 50 | 45 / 148 | 116 / 219 | 151 / 271 |
| Line counts | 5 / 10 | 16 / 31 | 54 / 63 | 52 / 124 |
| Lakes | 4 / 7 | 15 / 22 | 36 / 49 | 85 / 162 |

A solved board comes on top: about 4 ms at 10×10, 55 ms at 12×12, 0.7 s at 14×14
(and 240 MB), which suggests 12×12 as the practical limit in a browser; nothing
was measured in one. The whole study, 52,520 puzzles, ran in under three minutes
on four otherwise idle cores. The slowest puzzle of the named scale took 0.27 s
at 10×10 and 0.62 s at 12×12, both in making a one-way puzzle for the
*what-if-2* rung. The exact search took minutes on one 12×12 one-way puzzle
until it learned to probe; that is fixed.

### 5.6 The criteria set before measuring

| Criterion | Result |
|---|---|
| Three tiers from one board on at least 70% of the boards | Agnostic scale: corner numbers from 8×8, also at 6×6 without blocked cells; line counts from 8×8; one-way at 8×8 without blocked cells and from 10×10; lakes only at 12×12 (8 of 10 boards); the control never. Named scale: lakes always; corner numbers and line counts from 8×8; one-way and the control at 8×8 without blocked cells and from 10×10. |
| Medium tier: a median of 8 steps after the basic ones, of 4 techniques | Agnostic medium at 8×8 without blocked cells: lakes 11 / 4 pass; corner numbers 8.5 / 3 and one-way 13 / 3 have the steps but one technique too few; line counts 7 / 3 and the control 4 / 2 fail. With two blocked cells no candidate passes at 8×8 (corner numbers 8 / 3, one-way 10 / 3, line counts 6 / 2, lakes 8 / 3). At 10×10 all four candidates pass, with and without blocked cells (15 / 4, 23 / 4, 12 / 4, 20 / 5 without); the control has 8 / 3. On the named scale the second rung, *local*, fails for every candidate at 8×8 (7 / 2, 13 / 3, 1 / 1, 3 / 2) and passes only for one-way at 10×10 (22 / 4); one rung higher, at *regions*, corner numbers and one-way pass at 8×8 without blocked cells (10 / 4, 14 / 4); with two, one-way passes (12 / 4) and corner numbers do not (9 / 3). |
| At least 80% of the hard puzzles are solved by named techniques and assumptions of at most two rounds | 100%, by construction: the *what-if-2* rung contains the agnostic hard tier (checked in the tests of `lab/rate`). The share solved without any assumption is in 5.3. |
| One-way: puzzles whose ledges could all be walls are rare beyond the first tier | 6 of the 3,965 puzzles of exactly the wanted tier from the second tier on (0.15%), all at 6×6 with two blocked cells. |
| Line counts: at most 5 walls at 8×8 | A median of 3 to 4 at every tier without blocked cells, of 1 to 3 with two. |
| A puzzle takes much less than a second | Yes on the named scale and for every capped tier of the agnostic one. One-way is the slowest there in nearly every group of board and tier (59 of 63 by the median): at the *regions* rung a median of 45 ms at 10×10 and 116 ms at 12×12, and 0.27 s and 0.62 s in the worst case of the what-if rungs. No for thinning to bare uniqueness at 12×12: up to 6.9 s for line counts (median 0.27 s, two of ten boards above 6 s) and 1.6 s for one-way. |

### 5.7 Other findings

- **Thinning one clue set down the tiers does not work.** A puzzle that is minimal
  for one tier is usually minimal for the next. On 40 boards of 8×8, going on
  from the puzzle of the tier below gave a hard puzzle of its own (agnostic
  scale) on 14 boards for corner numbers, 9 for line counts, 5 for lakes and
  none for one-way (one at most with other removal orders) and the control.
  Starting the tier from all clues gave one at the first attempt on 38, 25, 8,
  13 and 0 of the same boards (example `direct`). The study, which makes up to
  four attempts, gets one on 198, 190, 95, 177 and 8 of its 200 open 8×8 boards
  (145, 117, 46, 102 and 3 at the first attempt). A generator makes each
  difficulty from scratch.
- **The natural tiers of a product are the rungs:** easy = *basic*, medium =
  *local*, hard = *regions*, and one or two tiers of what-ifs above for the
  candidates that have them. (For Line counts a tier between *local* and
  *regions* was found later: 5.8.)
- **What the ladder still lacks.** *Block patterns* and *cell patterns* are
  exhaustive checks of a window, not techniques a person would name; a product
  splits them into the handful of patterns that actually occur. *Colour count* is
  one rung for efforts that differ a lot. The corner check can go, and *two ways
  in* is easier than its place on the ladder says.
- **Cell patterns are one idea.** For the hints of the sample page every step
  of *cell patterns* was sorted by what decides it. They all occur in One-way,
  and of 2,588 such steps in 3,744 generated puzzles 2,579 are "one way in, one
  way out": the marked side is the only one the loop can still come in by
  (1,169) or leave by (1,102), or the one use it could have is taken by the
  line that is drawn (308). The other 9 keep the sentence of an exhaustive
  check. A product gives this rule its own rung.
- **One identity of Line counts adds little.** In a band of rows between two
  numbered grid lines, the lines inside are the open cells less half the sum
  of the two numbers; the frame counts as a line with 0. Added to a puzzle as
  a plain count, this moved 21, 12 and 11 of 300 puzzles to an easier rung
  (open 8×8 boards, 8×8 with two black cells, open 10×10), and thinning with
  it from the start changed neither the walls nor the numbers a puzzle needs
  (example `band_identity`). The hard end of this candidate does rest on
  colour counting, patterns and what-ifs.

### 5.8 A tier of one grid line for Line counts

The play-tests found the hard tier of Line counts to be a cliff (7.4, 7.5):
its puzzles turn on a count of colours on an area that the solver has to
pick, in the sample puzzle a block of three by three cells. A second study,
made after those rounds, asked whether there is a tier whose puzzles need
the count only where the area picks itself.

*Colour count* got three narrower forms (the type `Areas` of `lab-rate`): on
*bands* only, a band being full rows or full columns; on bands whose
bounding grid lines carry a number (the frame needs none), so that the
number of lines that leave the band is known; and on *one side of a
numbered grid line*, all the cells between that line and the frame. Each
form makes a tier: the local techniques, *two ways in*, and the count in
that form. The boards are those of the study, 200 of each kind at 8×8 and
100 at 10×10, each thinned for the tier with four attempts; a puzzle counts
if it needs the tier, that is if the local techniques do not solve it.

The tier of one side of a line (medians over its puzzles; colour counts
over the 592 that have one, as 3 of the 595 need only *two ways in*):

| Boards | Give a puzzle of the tier | Walls | Numbers | Steps after basic | Colour counts |
|---|---:|---:|---:|---:|---:|
| 8×8 | 199 of 200 | 3 | 9 | 5 | 3 |
| 8×8, 2 black cells | 196 of 200 | 1 | 8 | 5 | 3 |
| 10×10 | 100 of 100 | 8 | 13 | 10 | 7 |
| 10×10, 2 black cells | 100 of 100 | 5 | 12 | 11 | 6 |

- **The tier is there on nearly every board**, 98% to 100% of them; the
  tiers of bands and of numbered bands give a puzzle on as many boards, to
  within two boards of a kind.
- **One side of one line is enough.** All 595 puzzles thinned for numbered
  bands are solved with counts on one side of a line alone, and all 595
  thinned for one side of a line with numbered bands; on 336 other puzzles
  of 6×6 and 8×8 a test finds the same marks in both forms
  (`lab/rate/tests/areas.rs`). The reason is that a band between two
  numbered lines is the side above (or left of) the one less the side above
  (or left of) the other, and that each side settles how the crossings of
  its own line divide between the colours. So the rule of the tier is about
  one grid line. On a board without black cells the cells on one side of
  any grid line are as many dark as light, and **the loop crosses the grid
  line as often from the dark cells of one side as from its light ones**: a
  line with the number 4 twice from each. With black cells, a side that has
  k more cells of one colour sends 2k more crossings from its cells of that
  colour.
- **It is a tier, not one step.** A puzzle of the tier has 3 colour counts
  at 8×8 and 6 or 7 at 10×10 (medians); a single one is all it takes in 16%
  and 15% of the 8×8 puzzles and in none of the 10×10 ones. Of the 2,610
  colour counts all but 9 rest on the number of their line.
- **It is much of what the rating calls hard.** Of the puzzles that need the
  *regions* rung (5.2), the tier of one line solves 70% and 80% at 8×8
  (without and with black cells) and 38% and 53% at 10×10. A puzzle of the
  *regions* rung that it does not solve can still be made on 70%, 54%, 94%
  and 85% of the boards.
- **Four tiers from one board.** *Basic*, *local* and one line each give a
  puzzle of their own on 83%, 82%, 100% and 99% of the boards (8×8, 8×8
  with black cells, 10×10, 10×10 with black cells); with *regions* above as
  a fourth, on 58%, 46%, 94% and 84%.
- **Counting along a row does not replace it.** Players count the lines
  along a row from the number beside it, the frame standing for the other
  side (7.5), and from the crossings above and below it (7.6), which is the
  identity of 5.7 for a band of one row. Handed to
  the rater as plain counts, it solves 13 of the 595 puzzles of the tier
  with the basic techniques and 20 with the local ones. With it in every
  tier, a puzzle that needs one line still comes from 99% to 100% of the
  boards, with a median of 3, 3, 6 and 5 colour counts, and *local* stays a
  tier of its own on 86%, 80%, 100% and 99%.
- Thinning a board for the tier takes 4 to 9 ms at 8×8 and 12 to 24 ms at
  10×10 (medians, all attempts, three threads, over four runs; the slowest
  stayed under a tenth of a second).

For Line counts the ladder therefore gives four tiers up to *regions*, not
three: *basic*, *local*, one line, *regions*, with the what-ifs above. The
sample page has four puzzles of the new one, under the level name "Fairly
hard" between Medium and Hard (example `band_tier`; `lab samples` writes
the four). Six players took its three 8×8 puzzles in round five (7.7).

### 5.9 Limits of these numbers

- Four attempts per puzzle, and the first puzzle of the wanted tier is taken. A
  generator that tries longer gets higher shares; one that picks among several
  gets better puzzles.
- 12×12 stands on 10 boards.
- The ladder was fixed before the measurement and has not been calibrated on
  people. Steps and techniques stand in for difficulty; they are not difficulty.
- Whether a rule is clear at first sight is not in these tables at all. That is
  judged on the sample page (section 7).

## 6. Prior art

Is any of this new? The desk study named neighbours from memory (section 3).
After the measurements the question was searched in two rounds, and readers
whose task was to refute went over the claims: two over the first round, a
third over both, a fourth over this section and its evidence, and at the end a
fifth and a sixth, who shared the section between them line by line, and a
seventh over what they had changed. The third and the fourth each found a
puzzle that the searches had downloaded and not recognised
(Convey and White Hole, 6.3), because it words its rule in other terms than the
ones searched for. After that the rule texts at hand were read once more in
full, for rules that say the same in other words: those of Puzzle Square JP and
of puzz.link by two readers each, the booklets by one; and the pictures of the
two catch-all genres of Puzzle Square JP were looked at on contact sheets of
twelve, 506 of the 884 also at full size (6.7). Last of all, when Puzzle
Square JP could be reached from the machine of this study, the links of older
posts were read there, and one reader went through them (6.7).

The sources:

- the 348 rule texts of the puzz.link editor;
- the instruction booklets of 23 World Puzzle Championships (WPC) from 1998 to
  2024, read as text and mostly without their figures; 2000 and 2001 are
  missing, the copy of 1999 lacks parts 1 and 6, the booklet of 2008 is a
  draft, and five that are scans were read through character recognition;
- a public copy of the data of Puzzle Square JP, a site where solvers post
  their own puzzles (github.com/bay-puz/psjp, state of 11 December 2026): genre
  and date of 77,846 puzzles, a genre list of 1,092 names, and the rule texts
  that 1,107 puzzles posted since December 2025 carry in their links; from
  the site itself, in the last round, the links of 5,776 older posts, of
  which 439 carry a title or a rule text;
  pictures were fetched for about 2,700 puzzles, those of the genres and
  variations nearest to the candidates and of the two catch-all genres: about
  1,500 of them were looked at, and about 1,200 (variations of loop genres and
  plain Simple Loop boards posted since December 2024) were scanned by a
  script, the variations for small blue marks only, the plain boards for any
  mark, and looked at only where it found one;
- public repositories of puzzle games and puzzle collections;
- web searches in English, Japanese and a dozen other languages, mostly a query
  or two per language, over competition booklets, puzzle portals, app stores
  and the mathematical literature.

Most puzzle sites could not be opened from the machine the search ran on;
Puzzle Square JP could at the very end, and then only in part (6.7). Every
item below therefore says what it rests on:

- *read*: the rule text was read, in the source or in a copy of it;
- *tested*: a board, copied from its picture, was run through a solver; the
  item gives the number of solutions under each reading of its clues that was
  tried. Where no rule text was read, a reading is taken for the rule only if
  it gives exactly one solution and the other readings tried give none or
  several;
- *summary*: the summary a web search gave of a page that was not opened;
  several summaries of one page count as one, and words in quotation marks
  are the summary's, not compared with the page.

A search shows what exists. It cannot show that nothing does; 6.7 says what
was not looked at.

| Candidate | Result | Nearest published puzzle |
|---|---|---|
| Walls only | exists | Riverside Trail (WPC 2014); the genre is known as Simple Loop |
| Corner numbers | the rule exists, drawn along the grid lines | Slitherlink in which the loop uses every dot |
| One-way | the constraint exists on one board, drawn along the grid lines; not found drawn through the cells | White Hole (Puzzle Square JP, 2026): a loop through every dot that arrows cross only from the inside to the outside |
| Line counts | not found as a number for a whole grid line on a loop or path through every cell; one board has, as tested, the same count for the part of a grid line between a point and the frame (a second board of its author has it on two loops), clues that exist there contain it, it exists there for the marked sides of a line, and it exists for lines of other kinds | Count Loop (Puzzle Square JP, 2025): a loop through every dot with numbers that count the loop segments in the direction of an arrow (tested: those that a ray to the edge of the board crosses); Labyrinth (WPC 2014): numbers at the end of every grid line give the lengths of its runs of sides that a path through every cell does not cross |
| Lakes | the rule exists, also beside blocked cells and as shaded regions whose surroundings belong to no region; not found with walls beside the regions or with several regions that lie apart | Mountain Trail (WPC 2014): a trail through every cell without a tree climbs a shaded mountain and its summit once each; Entry Exit, where a region of one cell is a free cell |

### 6.1 Walls only

- *Read:* WPC 2014 (14 August 2014), round 2, "Riverside Trail": a trail that
  "starts and ends at the flag in the top left corner of the grid and visits
  every cell except for those occupied by a tree"; "The river, denoted by a
  bold line, can only be crossed at the given bridges. There is no requirement
  to cross every bridge." Trees are blocked cells and the river is a wall with
  gaps at the bridges: this is the rule set of the control, and its wall is
  already drawn as a river. The booklet names no author for a single puzzle:
  it thanks thirteen contributors and the World Puzzle Federation together
  and says that the authors "will remain individually anonymous until the
  solutions are distributed".
- *Read:* the loop through every cell is older than that. The booklets of 1998
  and 1999 have closed paths through all squares with clues of other kinds
  ("Moon, Star & Sun Loop", "Every Second Breakpoints"); with black cells as
  the only clue there are "Loopfinder" (WPC 2005: the loop "passes through all
  white squares but no black one") and "Simple loop" (WPC 2008; the name
  returns in the booklets of 2010, 2012, 2015, 2016, 2019 and 2024).
- *Summary:* the genre is credited to Naoki Inaba, with the year 2005 in one
  summary and 2010 in another. A paper of 2022 (arXiv 2202.02046) defines the
  form with walls as Barred Simple Loop and calls its origin unknown.
- *Read:* Erich Friedman's Hamiltonian Mazes: one loop through every circle of a
  square array in which circles and corridors are missing (some corridors also
  jump a gap). The page carries no date; two secondary sources give 2009.
- *Read:* Barns (Nikoli; in puzz.link) is a loop through every cell that cannot
  cross bold borders, with icy cells added.
- *Read:* in the genre Simple Loop of Puzzle Square JP walls come with
  variations: "Chinese Whispers/Telephone Lines Like Loop" (no. 123039,
  PinkHoodie, 13 April 2024): "Draw a single closed loop that visits the
  center of all cells. The loop cannot cross bold edges.", with a rule on
  the lengths of straight pieces added; and "Simple Loop (Folded)" (nos.
  176400 and 176770, the same author, August 2026): "Black walls cannot be
  crossed by the loop." A board of November 2025 (no. 166085) opens the
  Kudamono editor with a variant named "walls" (*read*; its definition was
  not).
- Published as games: Loopy River by Inkwell Games (*summary:* launched as Lazy
  River in June 2026 and renamed in September) and River Loop by TryHard
  Puzzles, which says of itself (*read*) that it "plays by the same rules as the
  puzzle Inkwell Games calls Loopy River". *Read:* the open-source game Loops
  (6.2) has Simple Loop with given walls, drawn along the grid lines.

### 6.2 Corner numbers

Seen from the dual grid, where cells become dots and a number on a grid point
becomes a number in a cell, this is Slitherlink with one more rule: the loop
uses every dot.

- *Summary:* janko.at lists a Slitherlink variant "Full", in which the loop
  passes through every grid point. Five search summaries give the rule, in two
  German wordings; three name Anuraag Sahai (also spelt Sahay) as its author,
  and two give the date 5 July 2012.
- *Summary:* "Full Slitherlink" (Jacob Cohen, Puzzles for Progress no. 81, 15
  April 2022) and "All Dots Slitherlink" (UK Puzzle League, a round of the
  2023–24 season).
- *Read:* the open-source browser game Loops (github.com/JoshMermel/loops) has
  the rule as its hybrid of Slitherlink and Simple Loop, added on 25 November
  2026. Loops is also the nearest software the search found: single-loop
  puzzles with an exact solver, a scorer built on named rules, hints and a
  generator.
- Drawn through the cells, the clue exists inside another genre: Crossroads on
  Puzzle Square JP, a loop through all cells. *Read*, in the link of its first
  post (no. 124966, titled "Cross Roads", by Rook, 26 May 2024): "Draw an
  orthogonal loop that goes through the centers of all cells" and "Number
  clues indicate the amount of times the loop crosses the attached line
  network"; a path variant of 18 January 2026 says "A number on a connected
  group of bold borders indicates how many times the loop crosses that
  group". *Tested:* boards of the genre itself have exactly one solution
  under that sentence. A plus-shaped group on a grid point is a corner number,
  and the first board of the genre has eight of them among its eleven clues.
- Different: *read* Breakpoints (WPC 2005 and 2013), where numbers on the grid
  points of a loop through all cells count turns.
- Not found: a puzzle made only of numbers on grid points and drawn through the
  cells.

What the candidate adds to the known rule is the drawing through the cells,
blocked cells and walls.

### 6.3 One-way

The candidate has three parts: (1) a closed loop through every cell, (2) sides
that may be crossed in one direction only or not at all, (3) a direction of
travel fixed by rule.

The same constraint, drawn along the grid lines:

- *Read:* "White Hole" (Puzzle Square JP no. 170431, posted by ishanpm on 17
  March 2026 in the genre "Others"): "Draw a loop along grid edges that touches
  every grid intersection. The loop may not branch or cross itself. If an arrow
  crosses the loop, it must cross from the inside to the outside. Arrows may
  touch the loop at corners." Its arrows run from square to square. Seen from
  the dual grid (6.2) the loop passes through every cell, and a step of an
  arrow from one square to the next lies along the side between two cells: the
  loop may cross that side only with the tail of the step inside and its head
  outside, or not at all. A loop that runs clockwise has its inside on its
  right, so such a step is a ledge under rule (3). White Hole says in terms of
  inside and outside what the candidate says in terms of travel.
- *Tested*, by two solvers written apart, on two copies of the board (8×8 dots,
  ten arrows): under the rule as read it has exactly one solution, and with
  every arrow reversed it has 132. Without the arrows it has the 4,638,576
  loops of an 8×8 board (the lab's count; the one solver that tried it stopped
  at 300). The solution crosses 5 of the 14 arrow steps that are ledges.
- What differs: the drawing; arrows of several steps, six of whose twenty steps
  run diagonally through a dot, which no ledge can say; no walls and no blocked
  cells. It is one board, not a genre.
- *Read:* a condition of the same kind in a shading genre, a week later: "Yin
  Yang Thermo" (Puzzle Square JP no. 170630, posted by PinkHoodie on 24 March
  2026). In Yin-Yang every cell is black or white, each colour is connected and
  no 2×2 block has one colour, so the border between the colours is one line
  along the grid lines through every inner grid point; it ends on the frame, or
  closes up if one colour stays off the frame. The thermometers of this
  variation ask that "there is no white circle closer (along the path of the
  thermometer) to the bulb than any black circle": the border may pass between
  two neighbouring cells of a thermometer only with black on the side of the
  bulb, or not at all. The post speaks of circles, not of a line; reading it as
  a line with one-way sides is this report's.

Parts of it, on other kinds of line:

- (1) with arrows that must be crossed. *Read:* "Convey" (Puzzle Square JP, four
  boards posted by PinkHoodie on 9 July and 10 December 2026): the solver shades
  cells and draws "a directed non-intersecting loop through the centers of all
  the remaining empty cells"; "If an arrow separates two unshaded cells, the
  loop must cross that arrow in the indicated direction." An arrow stays
  uncrossed there only beside a shaded cell. *Tested:* each of the four boards
  has exactly one solution under that text.
- (1) with arrows that say where the loop leaves a cell. *Read:* the link of
  Puzzle Square JP no. 16811 (a Simple Loop variation by ミレイ, 21 July
  2021):
  "【追加ルール】・ループには向きがあります。・矢印は、そのマスに進入した線が次に進む方向を表します。"
  [Added rules: the loop has a direction. An arrow shows the direction in
  which the line that has entered that cell goes next.] Its arrows stand
  inside cells, each at the side it points across. *Tested:*
  one solution if every arrow must be crossed (it runs anticlockwise) and
  eight if arrows may stay uncrossed. Three boards of November 2023 behave
  alike (nos. 114975 and 114994, Simple Loop, and no. 115108, Vertigo; all by
  PinkHoodie); their links open the Kudamono editor with the variant
  "directions" (*read*), the first two together with "crossing", and so do
  a hexagonal Simple Loop board (no. 114934, 14 November 2023) and seven other
  boards of the same author up to 2 December 2023. *Summary:* the Kudamono
  editor credits the first puzzle of "directions" to ミレイ, the author of no.
  16811.
- (1) with one arrow that must be crossed. *Read:* "Blind Slide" (Puzzle
  Square JP no. 166092, PinkHoodie, 8 November 2025): "Draw a
  non-intersecting loop through the centers of all cells and define its
  direction of travel." "The loop must travel through all of the arrows in
  the indicated direction." In its picture the one arrow lies across a side of
  a cell. The loop may turn only at a black edge or at the edge of the grid,
  and may cross black edges. Not part (1): "Draw Arrow" (no. 166466, the
  same author, 21 November 2025) asks the same of a path along the grid lines
  from S to G that need not use every dot, with some twenty arrows: "The path
  must travel across each arrow in the indicated direction."
- (1) with arrows that must be passed, on several paths. *Read:* "Arrow Ring
  アローリング (Path)" (Puzzle Square JP no. 168550, posted by PinkHoodie on 18
  January 2026): paths from S to G that together use every cell, and "Each
  path has exactly two arrows which must be oriented in the direction of the
  path's G." In its picture the arrows lie on sides of cells. It is a
  variation of Arrow Ring (アローリング), a puzzle on Naoki Inaba's site
  (*summary:* its page there is dated 5 December 2004), which could not be
  opened. The form with loops was posted by the same author two months
  earlier, with its rule in the link (no. 166469, below).
- (2) on a loop that leaves cells out. *Tested:* Puzzle Square JP no. 154939, an
  Ice Walk variation of 8 December 2024: 26 chevrons on sides, 16 of them not
  crossed by the solution, and no solution if all must be crossed. Its link
  opens the Kudamono editor with the variant "directions-optional" (*read*);
  it dates the puzzle 2 December 2024 and notes "Puzsq Advent 2024 Make a
  variant 8.1 (Directions Optional)" (underscores read as spaces).
  *Summary:* Kudamono's variant "directions-optional", with arrows "which (if
  crossed) must match the direction along the line(s)", was added on 7
  December 2024 at the suggestion of PinkHoodie, the author of this board;
  the link dates the board five days earlier, which was not explained.
- (2) inside cells, on a loop that leaves cells out. *Read:* "Fool's Spring"
  (Puzzle Square JP no. 170076, posted on 6 March 2026 by ishanpm, eleven days
  before the same author's White Hole; no. 170953, posted by 24ayn5 on 1 April
  2026, gives the rule in other words): "a directed loop through the centers
  of some cells that touches every circle", and "The loop must not leave cells
  with arrows opposite to the direction indicated", a rule that holds "until
  the loop touches another symbol". Like a ledge it forbids one direction and
  allows the others.
- (2) on an open path through every cell. *Read:* the browser game zigzag
  (github.com/ShineShuai/zipgame, 2026) has "One way arrows": "an arrow can be
  crossed only in the direction it points". Its loop type refuses them: "a loop
  puzzle cannot have holes, arrows, exact numbers or wrap-around (yet)". With
  arrows it would have parts (1) and (2), and its direction would come from
  numbered checkpoints.
- (2) on a route that need not use every street. *Read:* "One-way Traffic" (WPC
  1999; the type returns in 2004 and 2010), a route through all shops of a
  street map: "it is not allowed to go against the arrow in the one-way streets.
  Each street and crossroad could be used only once."
- Direction clues inside the cells of a loop through every cell. *Read:* Tracker
  (WPC 2003): "Find the closed path that exactly crosses all squares once.
  Always go straight ahead or follow the direction of the arrow in the square."
  *Read:* a variation in the genre Castle Walker (Puzzle Square JP no. 167687,
  21 December 2025), "a directional loop that goes through every cell" and
  crosses itself in the given cells and nowhere else, with several kinds of
  clue; one of them says what the arrow of this candidate's first puzzles
  says, drawn inside the cell: "Arrows indicate the direction in which the
  loop exits that cell."
  *Summary:* Arrow Loop (Para's Puzzle Site, 2017), whose arrows "indicate the
  direction the loop travels in from that cell"; its hint, "parallel bordering
  loop segments must always travel in opposite direction", is one of the two
  tips the sample page gives for this candidate.
- Lines whose direction follows from clues (*read*, puzz.link): Nagareru-Loop, a
  loop that need not visit every cell, and Icebarn, a line from an IN arrow to
  an OUT arrow.
- (3) in so many words: no rule that fixes the direction of travel of a whole
  loop was found (*read:* the booklets, the puzz.link rule texts and the rule
  texts of Puzzle Square JP; *summary:* the web searches). The nearest, all
  *read*: "Clockwork Loop (No Crossing)" (Puzzle Square JP no. 170254, 11 March
  2026), a directed loop through all cells in which "Black dots indicate that
  the four cells touching it must be visited consecutively, in counterclockwise
  order"; it came after "Clockwork Loop" (no. 165109, a Simple Loop variation
  by PinkHoodie, 7 October 2025; the later board is by 24ayn5), whose loop
  "may cross itself"
  and "must make a clockwise u-turn around white dots (Two consecutive turns
  around the dot) and a counterclockwise u-turn around black dots"; Vertigo
  (WPC 2024; in puzz.link, whose text says "All turns along the entire loop
  must be in the same direction"), whichever it is; and
  "Square route" (WPC 2010), a street map with a rotary that is driven
  anticlockwise.
- As mathematics (*summary* of an abstract): finding a loop through every cell
  of a full rectangle stays hard "if the edges are directed or if some edges are
  removed" (ASP-Completeness of Hamiltonicity in Grid Graphs, with Applications
  to Loop Puzzles, FUN 2024).

Two boards that look like the candidate: Puzzle Square JP no. 2026 (21 July
2019), 10×10 cells with 14 chevrons on sides and nothing else, and no. 166469
(21 November 2025), 10×10 dots with 16 chevrons along the edges between them.
*Tested:* read as one-way boards, clockwise or anticlockwise, each has at
least 2,000 solutions (the search stopped there); the same holds when the
marked sides are read as walls and when they are read as sides that must be
crossed in either direction; and neither has a solution if one loop must
cross every chevron in its direction. Under none of these readings is either
board a puzzle with one solution, so neither is a one-way board. Their links
were read later. No. 166469 (PinkHoodie) is titled "Arrow Ring (アローリング)"
and gives its rule (*read*): "Trace of the dotted lines to create some
non-intersecting directed loops. Each loop has two arrows All dots are used
by some loop. Arrows on the same loop must match direction (Clockwise or
anticlockwise)." *Tested*, by two solvers written apart: with every arrow on
a loop it has exactly one solution, of eight loops; if arrows may stay off
the loops, at least 1,000 (the search stopped there). No. 2026 is posted as
a variation of a genre named "Instructionless" and its link carries no rule;
what its rule is stays unknown. A third picture, no. 172738 (18 May 2026, by
Menderbug), is posted in that genre as well, without a rule in its link. It
comes with a solved example: a loop through every cell, drawn with two marks
of its direction, on a board of thick pieces on sides. The pieces carry no
direction and the loop crosses two of the six, so they are neither walls nor
ledges.

What this supports: the constraint is not new. White Hole has it, in another
drawing and in other words, nine months before this study. Not found published
is the candidate's form: the loop drawn through the cells, a ledge on a single
side, the direction stated as a direction of travel, and walls and blocked
cells beside them. Parts (1) and (2) are known separately. "One-way sides are
new" and "a fixed direction is new" both say more than the search can carry.

### 6.4 Line counts

- *Read:* "Count Loop" (Puzzle Square JP no. 166288, posted by PinkHoodie on
  16 November 2025 in the genre "Others"): "Connect some pairs of
  orthogonally adjacent dots to form a single non-intersecting loop that uses
  every dot. Numbers indicate how many loop segments are in the indicated
  direction." Its numbers stand in the squares between the dots, each with an
  arrow. *Tested*, by two solvers written apart: read as the number of loop
  segments that the ray from the number to the edge of the board crosses,
  the board (8×8 dots, 19 numbers) has exactly one solution; read as the segments that run beside the ray, on
  the sides of the squares it passes (with or without the square of the
  number), none.
  Seen from the dual grid (6.2) the loop passes through every cell and a
  number stands on a grid point: it counts how often the loop crosses the
  grid line between that point and the frame. This candidate's number is the
  same count for the whole line, the sum of the two opposite rays from any
  point on it. What differs: a part of a line instead of the whole, numbers
  inside the board with arrows instead of numbers outside it, the drawing
  along the grid lines, no walls and no blocked cells. It is one board, not a
  genre; the next day the same author used its numbers once more, on two
  loops that together use every dot (no. 166348, "Count Loop + Ben's Loop
  (Venn)", *read*: "Numbers indicate how many loop segments of either color
  are in the indicated direction.").
- *Read:* "Labyrinth" (WPC 2014, round 12) and "Missing Labyrinth" (WPC 2014,
  round 10): "Create a labyrinth in the grid. The clues outside the grid
  identify how many consecutive segments of grid lines are to be marked as
  borders in that row or column. Multiple clues represent multiple borders,
  given in the order encountered. There is a gap of at least one segment
  between adjacent borders on a line. When the labyrinth is complete there
  should be a route from start (S) to finish (F) which passes through each
  cell exactly once. The route is one-cell wide at all points". In the missing
  form of 2014 some clues are question marks. "Missing Labyrinth" of WPC 2015
  has the same text with "a route between the shaded cells" and without
  question marks. The clues stand at the ends of the grid lines, nine a side
  in the 10×10 example, and there they add up to 81, which is the 180 inner
  sides less the 99 steps of the route: every side the route does not cross
  is a border. The clue of a grid line therefore
  contains this candidate's number (the length of the line less the sum of its
  clue) and says more: how the uncrossed sides fall into runs, and in which
  order. What differs besides: an open path, no given walls and no blocked
  cells, and a solver who may draw the walls instead of the route. A board of
  this kind was posted on Puzzle Square JP on 2 July 2026 (no. 174605, titled
  "Labyrinth"; a picture without a rule text).
- *Read:* another "Labyrinth", with "Labyrinth with obstacles" (WPC 2018, round
  12): a Latin square and "a closed loop that travels horizontally and
  vertically between the centers of adjacent cells and visits every cell
  exactly once"; "The numbers on the left show the sums of the numbers on the
  loop segments in the given row (in the correct order)." In the example a cell
  that the loop passes from above to below has a sum of its own, so a row has
  one sum for each piece of the loop that lies in it. On a loop through every
  cell each such piece leaves its row at both of its ends: the two grid lines
  beside a row are crossed, together, twice as often as the row has sums. From
  the top row down, the lengths of the lists therefore give this candidate's
  number for every horizontal grid line. They give it as lists of sums of
  digits that the solver has yet to find, and for rows only.
- *Read:* "False Walls Path" (the left grid of Puzzle Square JP no. 179342,
  posted by PinkHoodie on 23 October 2026), a path from S to G through all
  cells. Its numbers stand at the ends of grid lines and "indicate how many
  thick edges in the same column as the clue are crossed by the path". That is
  this candidate's count for the marked sides of a line; five of the six
  vertical grid lines of the board are thick on six of their seven sides, the
  sixth on five. Two loop boards of the same author from 2024 with digits at
  the ends of grid lines say the same in their links (*read*): "False Walls"
  (no. 127301, 21 July 2024): "Draw a single closed loop through the center
  of all cells. Numbers outside count how many bold edges in the
  corresponding row or column are crossed."; and "FalseRoads (Crossroads +
  False Walls)" (no. 150793, 14 August 2024): "Classic Crossroads,
  additionally Numbers outside the grid indicate how many bolded edges are
  used by the loop." *Tested*, before the links were read: both boards read
  that way, the second together with the three circled Crossroads numbers it
  also carries; counting the whole line gives them no solution.
- *Read:* Crossroads (6.2) counts the crossings of a drawn group of sides. A
  group that covers one whole grid line, with its number in the margin, would
  be this candidate's clue. None of the 23 boards of the genre has one; the
  nearest (no. 158907, 30 March 2025) has straight pieces on five of the six
  sides of a grid line, each with its number at one end.
- *Read:* the same count for lines of other kinds, seen from the dual grid
  (6.2), where a line that crosses a row of squares is a step across a grid
  line. In "Dig It?" (WPC 2012) the solver draws nine digits from dot to dot
  and "Numbers next to the grid indicate how many lines cross the
  corresponding row/column"; "Barriers" (WPC 2012) counts in the same way the
  walls of a division of a hexagonal grid, and "Laser" (WPC 2013) the squares
  of a row or column that a diagonal beam visits. In "Particle Zoo" (WPC 2019)
  a beam runs from grid point to grid point, also diagonally, and "The numbers
  above and to the left of the grid indicate the number of beam segments
  crossing the respective row or column." None of these lines is a loop or a
  path through every dot.
- Other numbers in the margin of a loop or path count something else (all
  *read*): the cells used in a row or column ("Loops by Numbers", WPC 1999 and
  2004; "Welcome Loop", WPC 2006); the length of the one piece of
  a path that runs along a grid line ("Streets", WPC 2005); the unit segments
  of a loop that lie along a grid line ("Fences Outside", WPC 2007: "Each
  number shows how many segments of the path there are in the given direction";
  "In the Loop", WPC 2014). The loops of the last two run along the grid lines
  and may leave dots out.
- How near the last kind is: on a loop that uses every dot, twice the dots of a
  line less twice the segments that lie along it is the number of times the
  loop leaves the line. Numbers for the segments along every line would
  therefore say the same as this candidate's numbers. No loop through every dot
  with such numbers was found.

What this supports: a number for a whole grid line was not found as a clue of
a loop or path through every cell. It is not far from what exists. The count
itself is, as tested, the clue of Count Loop (2025) and of a second board of
its author, for the part of a grid line between a point and the frame, so
that this candidate's number is the sum of two such numbers with opposite
arrows on one point; it is what the Labyrinth clue of 2014 leaves of
its line (the length of the line less the total of the clue), on a loop
instead of a path; the lists of the Labyrinth of 2018 hold it for horizontal
lines, in their lengths; it is the whole-line case of counts that exist for
marked sides; and for lines of other kinds the same number has stood beside
the grid since 2012 (Dig It?). "Counting how often the loop crosses a grid
line is new" says more than the search can carry; a number outside the
board for the whole line was not found.

### 6.5 Lakes

- *Read:* "Night Watch" (WPC 2007), a round trip through every square of a
  grid that bold lines divide into rooms: "There are only two doors in each of
  the rooms. So, when you enter a room you must travel all squares in that
  room and exit through the second door." The doors are not drawn. This is the
  rule of the candidate, with rooms that cover the whole grid.
- *Read:* Entry Exit as in the WPC 2017 booklet: "Draw a closed loop passing
  through centres of all cells horizontally or vertically. It can enter and exit
  any region only once." In the booklet's example and in a public copy of 170
  Entry Exit puzzles from janko.at (github.com/SmilingWayne/puzzlekit-dataset)
  the regions partition the board. A region of one cell asks for nothing, so a
  board of lakes without walls and blocked cells is an Entry Exit board in
  which every cell outside the lakes is a region of its own; 162 of the 170
  puzzles contain such regions (2.4% of the cells).
- *Read:* WPC 2014 has the region rule twice: in "Farm Trail" ("it enters the
  remaining fields exactly once each") and in "Mountain Trail", where shading
  divides the grid into lowland, lower slopes and summit and the trail "makes a
  single ascent of the mountain and a single descent". The mountain and the
  summit inside it are two nested lakes; the lowland around them belongs to no
  region. Both trails visit "every cell except for those occupied by a tree"
  (Farm Trail: "by a tree or an animal"), so the rule stands beside blocked
  cells there.
- *Read:* the same kind of rule with two visits. "Double back loop" (WPC 2013):
  "Every square must be visited exactly once. Each thickly outlined region must
  be visited exactly twice." It returns as Doubleback (WPC 2016; in puzz.link).
- *Read* (puzz.link): a lake is also a special case of Maxi Loop on a loop
  through every cell, as a region whose number equals its size. Under the
  Crossroads rule (6.2) it is a closed outline numbered 2; board no. 125767 of
  that genre has one, round two cells.
- *Read:* "Walk Pool" (Puzzle Square JP nos. 170502, 173859 and 173860, posted
  by PinkHoodie in March and June 2026), a loop that visits every cell: "When
  the loop visits a region with one or more numbers it must visit a number of
  cells equal to one of the region's numbers." A region whose one number
  equals its size is a lake.
- Not found: a puzzle of its own with several regions that lie apart and all
  other cells in no region. Mountain Trail has two, one inside the other.

What the candidate adds to the known rule is walls beside the regions, and
regions that lie apart, each with at least two ways through. Blocked cells
beside the regions, and shaded regions with the other cells in no region, are
in Mountain Trail.

### 6.6 Names

The working titles of section 2 are labels for this report. Some of them are
names in use: a shading puzzle "Lakes" is in the WPC 2013 booklet, a puzzle
titled "Lakes" was posted on Puzzle Square JP in March 2026, and "Walls" is a
registered genre there (all *read*).

Names that belong to these rules or to their neighbours, and that a name for
this puzzle has to stay clear of: River Loop, Loopy River, Lazy River, Riverside
Trail; Simple Loop, Barred Simple Loop, Loopfinder; Full Slitherlink, All Dots
Slitherlink; Crossroads; White Hole, Convey, Clockwork Loop, Arrow Loop, Arrow
Ring, Blind Slide, Traffic Loop, One-way Traffic, Tracker; Labyrinth, Count
Loop, False Walls, Tally Loop; Entry
Exit, Night Watch, Doubleback, Walk Pool; and the genres Nagareru-Loop,
Icebarn, Round Trip, Detour, Water Walk, Canal View, Creek and Castle Wall.
Two of these are on the list for their names only: Traffic Loop, a genre of
Puzzle Square JP with one post (May 2026) whose link carries no rule and
whose genre text was not read, and Tally Loop, a genre there with twelve
posts from June 2024 to September 2025, all of them links to the Kudamono
editor's "tally-loop"; the two of its pictures that were looked at show
signed numbers in cells and none outside the grid. The river as a theme goes
with the walls-only rule set already (Riverside Trail, River Loop, Loopy
River).

Candidate names were collected in two rounds and checked against the package
registries (crates.io, npm, PyPI, RubyGems, Hex, NuGet, pub.dev, Homebrew), the
names of repositories and accounts on GitHub and the genre lists of puzz.link
and Puzzle Square JP (all *read*), and by web searches over app stores, game
sites and puzzle sites (*summary*). Twelve of the names that came through:
the first six were put in order, those with the least against them first,
before the GitHub accounts of sotobori, takinowa and kumanaku were found; the
five from kaiyuu to ikemeguri were added later, and the last row is a
description rather than a coinage:

| Name | Meaning | Fits | Found |
|---|---|---|---|
| sotobori | 外堀, the outer moat of a castle | any rule set | a newsletter of that name (*summary*); a GitHub account of that name (*read*) |
| takimeguri | 滝めぐり, a round of the waterfalls | one-way | no title; a skill name inside a video game (*summary*); five loop genres on Puzzle Square JP end in -meguri |
| takimawari | 滝まわり, coined after 時計まわり (clockwise) | one-way | nothing |
| takinowa | 滝の輪, a ring of waterfalls | one-way | a local event たきのわ (*summary*); a GitHub account of that name (*read*) |
| ichijun | 一巡, one full round | any rule set | an everyday word of game rules |
| kumanaku | くまなく, leaving no corner out | any rule set | one small repository and a GitHub account of that name (*read*) |
| kaiyuu | 回遊, going round to see everything, as in a stroll garden | any rule set | no package and no repository; 回遊迷路 (Excursion Maze) is a genre of word puzzles on Puzzle Square JP, with 18 posts since 2021, and a GitHub account has the name (*read*); no game in one search (*summary*) |
| senmatagi | 線またぎ, stepping over lines; coined | line counts | nothing (*read*; one search, *summary*) |
| ikutabi | 幾度, how many times | line counts | nothing (*read*); an ordinary word, somewhat literary |
| fumikiri | 踏切, a level crossing | line counts | no package; a GitHub account and an unrelated library that carry the name (*read*) |
| ikemeguri | 池めぐり, a round of the ponds | lakes | nothing of that name (*read*; one search, *summary*); it ends in -meguri like the five loop genres |
| oneway-loop, one-way-loop | a description, not a coinage | one-way | free on crates.io and npm; no puzzle among the repositories GitHub finds for it (*read*); no web search |

The five names from kaiyuu to ikemeguri were added after the play-tests, when
line counts and lakes had come to the front. They were checked against
crates.io, npm, PyPI, RubyGems, Hex, NuGet and pub.dev, the names of
repositories and accounts on GitHub and the two genre lists, in Latin letters
and in Japanese spelling (the one hit is 回遊迷路), and three of them by one
web search each; not against Homebrew. The table is a choice: the second
round also took takiochi, migimawari, tokeimawari, kawameguri, nagaremawari
and gururiver through its checks, each with something against it (a weak
word; plain dictionary words; a small web app of the name; a name close to
the genre Nagareru-Loop; the river). Seen and left out for a clash:
hitofude (一筆, the name of one-stroke games and of some thirty repositories),
tobiishi (a peg solitaire), yokogiri (a library), kaiyu (an npm package).

A third round, after line counts had been chosen, looked for names that are
not Japanese: zebra-loop, loop-crossings, loopcross, crosswalk-loop,
gridline-loop, meridian-loop and crossloop. Zebra Loop takes the crossing of
lines (a zebra crossing) and the two colours of the checkerboard that the
harder levels count on. Of zebra-loop, loop-crossings and loopcross there is
no package on crates.io, npm or PyPI, and GitHub finds no repository of
these names, nor of crosswalk-loop or gridline-loop (*read*; for zebra-loop
it finds two with near names, zebra_looper and zebra-finch-loop); it finds
one repository named meridian-loop and eight with crossloop in their names.
Web searches found no puzzle or game called Zebra Loop, ゼブラループ, Loop
Crossings or Crosswalk Loop (*summary*). Two neighbours of the name are
known: "Zebra Puzzle" is a name of a logic riddle of another kind, and
"zebra crossing" is spelled out in the name of a barcode library. The name
chosen is Zebra Loop, `zebra-loop` in the repository (section 9).

Dropped because the name, or one a letter away from it, is in use (store facts
are *summary*): sumizumi (the puzzle game すみすみ), levada, hitomawari and
hitomeguri (apps), seseragi (a programming language with its own tools, *read*),
zenmasu (a Masyu app, *read*), mizumichi, riverbend and sasabune (water puzzle
games), takinobori, ochimizu, kudari and donburako (names from well-known
games), kawakudari, takikudari and yarimizu (games), gururi, tanada, rakusa,
meander, oxbow, dandan, suisha and mizuguruma (packages, apps or accounts), and
the English water words in general (weir, tailrace, spillway and so on: their
crate names are taken).

Not checked for any name: trademark registers, internet domains and social-media
handles. App stores and game stores were never opened, so every store fact is a
search summary. Nobody who speaks Japanese natively judged the coinages.

### 6.7 What was not looked at

The full reading first, because the rest of this section leans on it. It
covered the 1,107 rule texts of Puzzle Square JP and the 348 of puzz.link, each
read by two readers who were told to work apart; the 23 booklets, read by one
reader each; and the 884 pictures of the two catch-all genres, each looked at
by one viewer, on contact sheets of twelve and 506 of them at full size.
Thirteen of the posted texts were already known to be near a candidate, White
Hole and the four Convey boards among them, and lay unmarked in the batches:
both readers reported every one, twelve of them with the same verdict. That
shows less than it seems to, because the readers' instructions gave the
wordings of several of the thirteen as examples of what to look for (an arrow
that may cross the loop only from the inside to the outside, conveyors, pools,
numbers on groups of borders). Between them the two lists name 347 of the
1,455 texts; they differ on 78 of these, in 85 single verdicts (a text that
one reader did not list counts as none from that reader), nearly all of them
on distant relatives (the border between the colours of a Yin-Yang solution
read as a line; Vertigo; regions entered once on loops that leave cells out).
Four of the differences concern a verdict of the same clue: on three
Slitherlink variations one reader took the number for the corner number
itself and the other for a near relative, and one reader alone took the walls
of Galaxy Loop (no. 180540, a loop through all circles, not through all
cells) for the wall clue. The readers of the booklets reported all of the
known puzzles there as well. What the reading added is in 6.3 to 6.5: the two
Labyrinths, Night Watch, Yin Yang Thermo, the picture no. 172738 and the board
no. 174605. It also brought back items that the earlier rounds had seen and
this section had left out: Double back loop, Arrow Ring (Path) and the
pictures nos. 2026 and 166469. The two readers who then checked the section
against the files added, from the readers' own lists, Dig It?, Barriers,
Laser, Walk Pool, Fool's Spring, the Castle Walker variation, Simple Loop
(Folded) and the trees of Mountain Trail and Farm Trail.
The reading added no second puzzle with the constraint of One-way, and none
with the clue of Line counts on a loop or path through every cell. The links
that were read after it (the first item below) added Count Loop (6.4), the
rules of Arrow Ring, of no. 16811 and of the two False Walls boards, the
text of the first Crossroads post, Blind Slide, Draw Arrow, the first
Clockwork Loop and the earlier variation with walls (6.1 to 6.4). One reader
went through them, searching by keyword; a second checked what this section
quotes from them against the links, and found the second Count Loop board
among the texts.

- Pages of Puzzle Square JP open from this machine since the last round, but
  show only the genre, the difficulty and the author of a post; the rule text
  of a genre, the comments and the rest of a post come from another host,
  which the network settings of this machine did not allow, so none of them
  was read. The site's own list of the posts of a day carries the link of
  nearly every post, old ones too: the links of the 5,776 posts on 167 days
  that the public copy has without a link were decoded (34 of them have none
  there either). Among them are 746 links to the Penpa editor, 439 of which
  carry a title or a rule text, and 562 links to Kudamono; these were
  searched by keyword, not read one by one. The days were chosen for the
  genres nearest to the candidates and for the posts this section names (for
  Crosswall, 47 of its 339 posts, from 34 of its 215 days); posts of other
  days were not fetched. For everything else
  there are the 1,107 rule texts of posts since December 2025, pictures, and
  for posts with a puzz.link address the rule of their genre. A rule inferred
  from a picture by a solver stays an inference, and the boards were copied
  by eye; that holds for the tests of Count Loop and Arrow Ring too.
- The site of the Kudamono editor asks robots to stay away (its robots.txt
  says "Disallow: /"); beyond that file and a bot check on its front page it
  was not opened, and a copy in the web archive could not be looked up. Its
  variants are known only by the names that links carry ("directions",
  "directions-optional", "crossing", "walls", "tally-loop"; a link opens its
  player with them) and by search summaries.
- Pictures were at hand for about 2,700 of the 77,846 puzzles: those of the
  genres and variations nearest to the candidates and of the two catch-all
  genres. About 1,500 of them were looked at, the 884 of the catch-all genres
  twice. The other 1,200, loop variations and plain Simple Loop boards posted
  since December 2024, were only scanned by a script, and the boards it
  flagged were looked at. On the 779 variations it looked only for small blue
  marks like the chevrons of the known boards of 2024 and 2025, so an arrow in
  another colour, a number in the margin or a tinted region was not looked
  for; on the 522 plain boards it looked for any mark besides grid lines and
  filled cells. A board in any other genre that carries one of these clues as
  a variation was not seen.
- The booklets of 1992 to 1997, 2000, 2001 and 2025 were not at hand (no
  championship was held in 2020 and 2021); print magazines and books were not
  searched at all.
- Rounds of the booklets that print no rules could not be judged: WPC 2011
  "Screentest", WPC 2012 part 13, "Messed up Link" (21 puzzles; "all the
  instructions for this part were lost"), WPC 2014 round 5 and WPC 2015 round
  8 (six puzzle types each), WPC 2023 round 8, and WPC 2017 round 15, "Loop
  Pool", whose four puzzle types all "Draw a loop that passes through all
  cells" and whose examples are not in the booklet.
- Where Entry Exit comes from was not established, and the rule of Deiri Loop,
  a genre of Puzzle Square JP with rooms and a loop through every cell, is
  known from a search summary only.
- Naoki Inaba's site, which is said to hold some four hundred puzzle types of
  his own, could not be opened (its server answers with a certificate made out
  to another name), and no archived copy could be reached from this machine.
  Only names from its index were seen, in search summaries; Arrow Ring (6.3)
  is one of them, known here through two posts of another author.
- Web searches gave summaries; the pages behind them were not opened (janko.at,
  Para's Puzzle Site, Puzzles for Progress, the UK Puzzle League, Kudamono).
  Leads that were named and not followed include two daily puzzles of Thinky
  Games ("Ice Walk Path (Arrows)" among them), an arrow loop on Marek Penszko's
  blog (2009), a Czech classification of logic tasks, and a rules dictionary by
  Eric Fox that is said to cover more than a thousand genres and variants.
- Most languages other than English and Japanese got one query or two.

## 7. Play-testing

Whether a rule is clear at first sight, and whether its puzzles are a pleasure
to solve, is not in the tables of section 5. No person has played the
candidates yet. What stands in for that here is weaker: language-model agents
that were told to act as first-time players. Each got the built sample page in
a browser and nothing else (no source, no data, no solver, no notes of the
others), wrote down what it understood of the rules before the first move,
solved by reasoning on screenshots with a log of every deduction, and pressed
Hint only when stuck; after a puzzle was solved it reset it and walked through
the page's hints to judge them. Each played two candidates: the 6×6 first
puzzle and the 8×8 puzzles of the first tiers. It gave each candidate a mark
from 1 to 5 for clarity (can the rules be learned from the page alone) and one
for depth (is there something to find), and said which of its two it would
play again. Round five is different: one candidate, from its first puzzle
up to the hard one (7.7).

### 7.1 Round one

The first version of the page, two players, both in Japanese, one on an
emulated phone (390×664) and one in a desktop window (1280×900).

| Player | Candidate | Clarity | Depth | Solved without a hint |
|---|---|---:|---:|---|
| phone | One-way | 3 | 4 | the first puzzle; easy and medium with one hint each |
| phone | Walls only | 5 | 3 | first, easy, medium |
| desktop | Corner numbers | 4 | 4 | first, easy, medium |
| desktop | Lakes | 5 | 4 | first, easy, medium |

- One-way left three things for the player to find out: what "clockwise" means
  away from the frame, which way a ledge may be crossed (the sentence had two
  readings), and that the page, not the stroke, decides the direction marks.
  With them understood it was the richer of the player's two candidates.
- Walls only was learned at once; the first two puzzles ran like dominoes, and
  only the medium one asked for two real thoughts.
- Corner numbers had a vocabulary of local patterns from the first puzzle on.
- Lakes ran on rails until the medium puzzle, whose seven small regions made
  the player think about whole regions; it was the puzzle that player liked
  best.
- About the page, both said the same: a hint shows where, not why, and a board
  is lost when another puzzle is opened.

The page was changed in three steps after that: rule sentences and tips that
only speak of what is on the board, and example figures (the direction of a
ledge, the clockwise frame, what a corner number counts); arrows drawn as
lines that are already there; boards that are kept, lines that turn red the
moment they break a rule, a Hint button that first points at wrong marks, and
an aid that colours each chain of lines.

### 7.2 Round two

The page after those changes, four players: Japanese and English, each on the
phone and in the desktop window.

| Player | Candidate | Clarity | Depth | Solved without a hint |
|---|---|---:|---:|---|
| Japanese, phone | Line counts | 4 | 5 | first, easy, medium; hard by cases, with two hints looked at |
| Japanese, phone | One-way | 3 | 3 | first, easy, medium |
| Japanese, desktop | Corner numbers | 4 | 5 | first, easy, medium, hard |
| Japanese, desktop | Line counts | 5 | 4 | first, easy, medium, hard |
| English, phone | Lakes | 4 | 4 | first, easy, medium, hard |
| English, phone | Corner numbers | 3 | 3 | first, easy, medium |
| English, desktop | One-way | 3 | 4 | first, easy, medium, hard |
| English, desktop | Lakes | 5 | 4 | first, easy, medium |

Asked which of its two candidates it would open again, each Japanese player
named Line counts (over One-way, and over Corner numbers) and each English
player named Lakes (over Corner numbers, and over One-way). No player had both
Line counts and Lakes, so this round does not compare the two.

**Line counts.** Both players described deductions that act on a whole line
and keep changing in kind: a 2 on the line next to the frame makes the outer
row one straight run; a count as large as the board is wide means every column
crosses; a wall on the line takes a place away; a line whose count is used up
cuts the board into rooms with known doors; counting what a row or column
still needs tells which of its links is missing. One called the reasoning "new
to me" and not "a relative of slitherlink". The numbers beside the board,
which the page shows as `2/4` while solving, made the counting easy to follow
once the notation was understood; it was explained only under the board. The
weak point is the hard puzzle. One player finished it by cases and looked at
two hints; the other finished it without hints but called the middle "a
three-way case split with bookkeeping". The page's own route uses checkerboard
counting there, an idea the rules panel did not mention and the hint did not
show (no region, no colours, no numbers).

**Lakes.** The one extra rule unfolded into several ways of looking at a
region: a region of k cells needs k − 1 of the sides between its cells, so
walls inside it can force a whole path; its outline is crossed exactly twice;
a cell with a single neighbour in its region is an end of the visit, and an
end needs a way out; a visit may not stop early. These chain from region to
region through the white cells between them. The phone player never guessed;
the desktop player's case splits each died "within a sentence or two". The
phone player found the hard puzzle no harder than the medium one: one idea a
person finds (the end of a visit needs a door) solves it, while the rating and
the hints go through checkerboard counting and a search over a block of cells.
The rules never say "lake", nor that white cells are free.

**Corner numbers.** One player called it the deeper of its two (pairs of
numbers, the pinwheel round a 0, and on the hard puzzle colouring the grid
points inside and outside, "the single most satisfying stretch of the
session"), but said the hard puzzle is a wall for anyone who does not invent
that colouring. The other found the first two puzzles to be two thoughts
repeated, one of which the page's default aid performed for it, on a board
that fills with grey crosses; only the medium puzzle, which has few numbers,
asked for more.

**One-way.** Clarity was 3 in each of its three plays over both rounds. The
sentence about ledges was understood with the help of the figures. What the
page did not state is the idea both players then solved with: every cell is
entered once and left once, so a ledge is a one-way door. The easy puzzle was
one deduction repeated. The hard one gave the desktop player the best single
step of its session (a wall that has to lie outside the loop) and then ended
in two look-aheads of four and eight moves. The default display of direction
made the most characteristic deduction for the phone player, and, as the
desktop player noted, turned a wrong-way crossing red before Check was
pressed.

**The page.** Two complaints were shared by all four players and count
against the page, not against a rule.

- Aids that think. With its default setting the automatic × completed numbers
  and line counts that were satisfied and closed the outline of a lake that
  had its two crossings: in each case the candidate's own first deduction.
- Hints that say where, not why. The sentence of a technique never changed
  with the position; the steps found by trying every case said so and gave no
  reason; grid points inside and outside were ringed alike; the clue a step
  rested on was not marked.

Both Japanese players added a third: a hard tier that rests on an idea the
page does not teach (checkerboard counting for Line counts, inside and outside
for Corner numbers). Also reported: two chains of lines drawn in one colour
although the aid says a colour is one chain, captions of the figures only as
tooltips, figures too small to read, one red for both rule breaks and the
marks Check finds.

### 7.3 After round two

The page and its texts were reworked for what the players of round two
reported. A reader whose task was to refute went over the new sentences with a
checker of its own, written from the sample file alone.

- *Aids.* The automatic × is two switches. The one that completes a number, a
  line count or a tinted region is off at first; what stays on crosses the
  other sides of a cell that has its two lines. In One-way the direction marks
  show what can be read off the board (a line along the frame, an arrow, a line
  over a ledge, and the lines joined to these), and a line turns red for a
  wrong way only when the contradiction is on the screen.
- *Hints.* Every step has the sentence of its case, written for the board it is
  taken on: which two things close the other ways out of a cell; whether a
  number is used up or needs every side it has left; how many dark and light
  cells an area has, how many lines leave it from each colour so far, and which
  colour is short; which grid point would come to lie on the wrong hand of a
  ledge; in One-way, that a side is the only way into a cell or out of it. The
  page draws what the sentence rests on: the number, the grid line or the
  region a step uses is marked, grid points known to be inside or outside are
  drawn as ● and ○, and the area of a colour count is tinted in two shades.
- *How the sentences were checked.* A test finds the case of every step again
  by its own counting and checks each number on the board and on the solution:
  the 3,260 steps of the samples and the steps of 3,744 generated puzzles. The
  reviewer's checker found no false number there or in 98,334 steps of 1,200
  fresh samples. What it found was at the level of wording: the sentence of an
  inside-and-outside step gave reasons that could never put a point inside (in
  all 287 such steps it looked at; fixed), a technique was named "count
  reached" where more than half of its steps say that the count is not reached
  yet (renamed), and three sentences of the rules and tips were not literally
  true on the frame or beside black cells, or said less in Japanese than in
  English (fixed).
- *Rules.* Tips give the idea that the harder tier of a candidate needs:
  counting on a checkerboard; inside and outside for Corner numbers; the way
  into a cell and the way out of it for One-way; the outline of a region and
  the end of a visit for Lakes. Each tip was tried on every loop of small
  boards. The figures have their captions printed under them and are larger,
  and the panel opens again when a puzzle brings a sentence or a figure that
  has not been seen.
- *Feedback.* No two chains of lines share a colour. What Check finds is drawn
  dashed and no longer in the red of a broken rule; a broken rule is also said
  in words; a loop that is closed and breaks a clue is told so.

What was left as it is: the steps found by trying every way to draw the lines
of a 2×2 or 2×3 block still say only that (92 of the 3,260 steps of the
samples), and a what-if says that a rule is broken, not which.

### 7.4 Round three

The page after those changes. Each player took two candidates from the first
puzzle to the 8×8 hard one, so that the two could be compared level by level.
Four compared Line counts and Lakes, in both orders, in both languages, on the
phone and in the desktop window. Two played One-way first, with its new texts,
and then one of the other two. When both of them put One-way ahead, two more
played Line counts and then One-way, on the screens the first two had not had.

| Player | Candidates, in the order played | Clarity | Depth | Would open again |
|---|---|---:|---:|---|
| Japanese, phone | Lakes | 5 | 3 | |
| | Line counts | 4 | 4 | yes |
| English, desktop | Line counts | 4 | 4 | yes |
| | Lakes | 5 | 3 | |
| Japanese, desktop | Line counts | 4 | 4 | |
| | Lakes | 5 | 4 | yes |
| English, phone | Lakes | 4 | 3 | |
| | Line counts | 3 | 5 | yes |
| Japanese, desktop | One-way | 4 | 5 | yes |
| | Lakes | 5 | 3 | |
| English, phone | One-way | 4 | 5 | yes |
| | Line counts | 5 | 3 | |
| Japanese, phone | Line counts | 4 | 4 | yes |
| | One-way | 3 | 3 | |
| English, desktop | Line counts | 4 | 4 | yes |
| | One-way | 3 | 4 | |

Seven of the eight players solved all eight of their puzzles without a hint,
and two of them went on to puzzles of the tier above; the eighth ran out of its
two hours in the hard puzzle of One-way and walked through its hints. Players
like these are stronger solvers than a newcomer, which has to be kept in mind
for everything they say about difficulty.

**Lakes** is the clearest candidate, and as it is rated it has no slope. All
five who played it found its hard puzzle no harder than its medium one, most of
them easier, and the two who tried the puzzle of the tier above finished it in
five and in seven minutes. They all solve it in one way: which cells can be the
two ends of the visit of a region, which of them has a way out, which sides all
the ways through a region share. The ladder has none of these steps. It reaches
the same marks by counting colours and by trying every way to draw the lines of
a block, and it rates the puzzle by that. The tiers of Lakes in section 5 are
therefore tiers of the ladder and not of a person, and whether Lakes has a hard
tier for someone who reasons with the ends of a visit is not known.

The one player who chose Lakes saw it differently: each region gave it a
different small deduction, its medium puzzle was the best of the session, and
there was no point where it had nothing to hold on to.

**Line counts** has a slope, and a cliff at its top. One player found each
level "clearly harder than the one before"; four singled out one step of the
medium puzzle as its best moment (a line with a small number that cuts the
board into two halves). The hard puzzle runs out of local steps after a third
to a half of the board. All seven who played it finished it without a hint, on
paper: six by splitting cases with a look-ahead of fifteen lines or more, one
by an argument about bands of rows; it took 25 to 40 minutes or more where they
gave a time, and five said that this is where it stopped being fun. Four used a
colour count of their own on a band or a small block inside that work, one of
them on the three left columns, a count that the page's route also takes. None
found the count over a 3×3 block with which the page's route goes on at the
point where they were stuck. The tip that describes the count is one abstract
sentence with a k and a 2k in it and no figure, as three players put it; the
hints taught the count afterwards, and two players then wanted to use it
themselves. Two smaller things came up again and again: the label `0/2` beside
the board reads as a fraction or as "0 or 2" at first sight (six of the seven),
and the first two of its three tips (numbers are even; a wall takes a place
away) are true but drove almost no deduction (five; one found the wall tip
useful in the hard puzzle). Two asked for tips for the steps its easier puzzles
run on (a line that has its number, a line that needs every place it has left,
a number as large as the board is wide, a small number that cuts the board).

**One-way**, after its new texts, was judged in two ways. The two who played it
first gave it clarity 4 (it had 3 in each of its three earlier plays) and depth
5. The tip about the way in and the way out and the tip about parallel lines
carried the first puzzle, the easy one and most of the medium one; "each level
asked for something new", and the hard one "felt like an achievement". The hard
puzzle needs grid points inside and outside the loop. One of the two knew that
from other loop puzzles; the other worked it out from the tip about parallel
lines in ten minutes; the rules panel does not teach it. Against Line counts
one of them set that "even the Hard always had a place to look next". The two
who came to it second, after Line counts, gave it clarity 3 and depth 3 and 4.
They liked its first two puzzles as much ("the best flow", "charming"); at the
medium one, one of them met "a much steeper jump" and the other a puzzle
"longer and more try-and-see": rings of ten to thirty cells to trace by eye
before a line can be drawn, and loose pieces whose direction has to be worked
out. The hard puzzle ended for both in a knot of ledges that one undid by trial
and refutation, three hypotheses of five to ten moves each, and the other did
not undo within its time. All four named the same two costs: teeth that are
hard to read where the board is small (on the phone, and on the desktop when
the rules panel with its five figures shrinks the board to cells of 41 to 51
px; one player read them through a magnified second window), and long chains of
lines to trace, which the colouring of chains takes over. All four also missed
one sentence in the rules: that a line along the frame runs the way the arrows
round the frame show, which is where every puzzle of this candidate starts.

**Which they would open again.** Of the four who compared Line counts and
Lakes, three chose Line counts and one Lakes; all four called Lakes the easier
one to learn, and three would tell a friend to start with Lakes and move on.
Two of the three who chose Line counts chose it "at Medium", and the one who
chose Lakes would also go back to Line counts once the hints had taught it the
count. Of the four who had One-way, the two who played it first chose it, one
over Lakes and one over Line counts, and the two who played it after Line
counts chose Line counts. In the three direct comparisons of One-way and Line
counts each player thus chose the candidate it had met first. A second
candidate gets what is left of two hours, and the hard puzzle of either took
half an hour or more, so these three say less than they seem to. In the four
comparisons of Line counts with Lakes, on the other hand, the candidate played
second was chosen three times. Over the whole round Line counts was chosen by
five of the seven players who had it, One-way by two of four, and Lakes by one
of five.

**The page.** The short hints were praised in every report: the sentence names
what closes the other ways or quotes the numbers of the position, and the
picture marks the cell, the grid line or the region the sentence speaks of.
Every report also named the same two faults. The steps found by trying every
way through a block still say only that, and in the hard puzzle of One-way they
stand exactly where a player is stuck. And no hint uses the words of the tips:
no hint speaks of the end of a visit in Lakes, although all five who played it
solved with it, and the hints of One-way speak of grid points where its tips
speak of doors and parallel lines. Several added that the name of a technique
does not tell which tip a hint belongs to, and on a phone a long hint pushed
the top of the board out of the window.

A reviewer whose task was to break the page went over it at the same time: all
40 samples played to the end by hints alone in five settings, and a check of
every hint of those runs (2,385 with the switches of a first visit) found no
sentence that disagrees with its picture or with the board. It fixed three
things (a ring round a number that is no clue of the step; a proposed × that
hid the teeth of the ledge it stands on; the page staying scrolled away from
the board after a long hint, which had cut the board in 181 of the 2,385 hints
on a phone and now does in 22). It left two major findings open: the notes of
colour counts on Line counts boards are too long for a phone (those 22 hints),
and a hint asked for when the player is ahead of the hint's own route quotes
numbers of that route, which can be false of the board. Ten smaller ones stay
open too, among them a rules panel that shrinks the board of One-way to cells
of 41 px on the desktop.

Two players of this round ran into each other: both had chosen the same local
port for the program that drives their browser, and the first command of one
moved the page of the other to a puzzle of One-way. Both noticed, and the one
whose page had moved went back to its puzzle; it had seen the first puzzle of a
candidate that was not one of its two. A second stray command, between two
other players, failed before it did anything.

### 7.5 Round four: the control

Is Line counts more fun than the rule set it is built on? Round three could
not say: the control had been played once, in round one. Four more players
each took Walls only and Line counts from the first puzzle to the 8×8 hard
one, two in each order, in both languages, on the phone and in the desktop
window, on the page of round three. They were instances of a second language
model, a weaker solver than the first (7.8).

| Player | Candidates, in the order played | Clarity | Depth | Hard puzzle | Would open again |
|---|---|---:|---:|---|---|
| Japanese, phone | Walls only | 5 | 3 | 6 hints | |
| | Line counts | 5 | 5 | 1 hint | yes |
| English, desktop | Walls only | 5 | 3 | no hint | |
| | Line counts | 4 | 4 | 1 hint | yes |
| Japanese, desktop | Line counts | 4 | 4 | 6 hints | yes |
| | Walls only | 5 | 2 | no hint | |
| English, phone | Line counts | 5 | 4 | no hint | yes |
| | Walls only | 5 | 3 | 9 hints | |

All four would open Line counts again, whichever of the two they had played
first. Below the hard tier all 24 puzzles were solved without a hint.

Of the control they say that it is learned at once and that it runs on two
ideas, a cell with only two open sides and a loop that must not close early.
Its easy puzzle "felt like tracing a maze" to one of them; its medium puzzle
adds one to three short what-ifs. Its hard puzzle is a cliff: after the
opening the players found nothing forced, although the hints showed each of
them a forced step it had missed, a cell with one way through left or the
end of a chain. Two players finished it by nested what-ifs, in about 25 and
35 minutes, and two took six and nine hints. The route of the page passes
through a count of colours on a block of two by three cells, which none of
them had thought of, and through steps that try every way through a block of
four cells, which all four faulted: such a hint gives a result to be taken
on trust, not a reason.

Of Line counts they say that it gives more kinds of reasoning at every level:
a number that the lines of two corners use up, so that the row along the
frame is one straight run; a number as large as the line is long, so that
every place is crossed; what the cells of a row still need, held against a
number; a 2 that cuts the board into two parts; and in the medium puzzle, for
two of them, the parity of the strip that such a 2 cuts off, found unaided.
One called its easy puzzle more interesting than the medium puzzle of the
control. In the hard puzzle one player needed no hint and no checkerboard;
two needed one hint each, the count of colours on a block of three by three
cells; the fourth was shown five hints (the page counted six, one of them
twice after a reload), of which one had told it something, a count of the
places left on a line.

So the cliff of the hard tier is not what the line counts bring: the control
has one too. In both rule sets the hard puzzle came down to case work for
most of the players, and the route of the page passes through a count of
colours on a small area that the solver has to pick. All four found the tip
on the checkerboard, which is the same in both rule sets, too abstract to
use on its own: it does not say how to pick the area, and each saw how only
in a hint. Three asked for a small worked figure in the tip.

Which of the two has the steeper cliff is not settled. Two players took six
and nine hints in the hard puzzle of the control against one and none in
that of Line counts; the other two finished the control's without a hint and
took one and six in Line counts, though one of them still called the cliff
of Line counts the smaller one. The measurements lean one way: of the open
8×8 boards, on the scale that knows no techniques, 4% give three tiers of
the control and 95% of Line counts; on the named scale, which knows the
count of colours, 76% and 84%; and one rung higher, at what-if-1, 6% and 76%
(5.2).

Asked what they would tell a friend, two said to start on the control (its
first puzzle for the controls of the page, or its first two to learn the
loop) and then to play Line counts, and two to start with Line counts. Two
of the four added that the friend should learn the checkerboard before the
hard tier; a third, to play Line counts up to the medium tier.

They found one defect of the page that the earlier rounds had not: Reset
clears the count of hints, so that a puzzle solved after a hint and a reset
is marked as solved without one. They found again what round three had
reported: the history of Undo does not survive a reload, and a hint is
counted when it is shown, applied or not (and twice when it is shown again
after a reload). Two also reported that the line of help under the buttons
changes its wording. That is not a defect of the page, as round three had
found: the page words the line for the pointer of the device, and a
full-page screenshot of the testing tool changes that pointer. One player
reported requests to outside hosts while the page was open. They were not
the page's: a browser that opened it and asked for a hint requested nothing
but the file itself, and its source names no outside host.

### 7.6 After rounds three and four

The page, its texts and the rating were reworked in three passes. The first
answers round three and was made before round four had been read; the second
answers round four and the study of 5.8, and was planned while the first
pair of round five (7.7) was still playing; the third answers round four and
that pair.

- *The counts in words.* The tips of Line counts are the counts a player
  makes, in the words of the hints: a grid line that has been crossed as
  often as its number says is crossed nowhere else; a grid line whose open
  places are as many as the crossings it still needs is crossed at every one
  of them; a place with a wall on it, or beside a black cell, is no place. A
  hint that rests on the second count quotes both numbers. "Two exits" is
  named "Two open sides", and the steps of One-way that find the only way
  into a cell or out of it have a name of their own, "One way in, one way
  out". The sentences of a colour count are shorter (the longest of the
  samples from 231 to 182 characters in Japanese and from 479 to 383 in
  English). One-way got a third tip, the inside and outside of grid points
  with what a ledge says of its two ends, and its rule the sentence that a
  line along the frame goes the way of the arrow beside it.
- *A board that stays put.* Nothing moves under the pointer: the room under
  the board is kept, a switch never refits the board, and on a phone a long
  hint scrolls in a box of its own while the board stays in view. The number
  of a line count stands alone while the loop does not cross its line, and
  with the crossings so far before it once it does ("1/4", "2/4"); a
  numbered grid line is drawn stronger and turns red along its whole length
  when its number can no longer be met. When the board is ahead of the route
  of the hints, a hint that counts still quotes the numbers of its route and
  says under them that they are those of the route, not of the board. The
  tips of the harder tiers have figures, and on a wide window the figures
  wrap before the board shrinks. Changing the candidate brings the puzzle
  last played there on this visit, else the one of the same size and level,
  else the first.
- *A level of its own.* The rating got the count of colours on one side of a
  numbered grid line as a form of its own, and the sample file four puzzles
  that need it and nothing above it: "Fairly hard", three of 8×8, one of
  them with two black cells, and one of 10×10 (5.8). The tip of that level
  is the rule of one grid line: colour the cells like a checkerboard, look
  at the cells along one side of a grid line, and the loop crosses that line
  as often from dark cells as from light ones: "A grid line with the number
  4, for example, is crossed twice from dark cells and twice from light
  cells." On boards with black cells it says what one cell more of a colour
  does. It has a figure of its own. A second tip, for the hard level,
  carries the count over to any part of the board. A hint of the new level
  has its own name and sentence, "Colours along a line": the cells on one
  side of the line with the number 4 are 8 dark and 8 light, so two of the
  four crossings come from dark cells; those two are drawn, so every other
  place where the loop could cross from a dark cell gets an ×. On a puzzle
  with line counts the page draws the cells as a faint checkerboard from
  the first visit on; a switch turns it off.
- *What players counted and the page did not say.* The players of round four
  held what the cells of a row still need against a number, and the first
  pair of round five counted the lines along a row from the crossings above
  and below it; no tip said it. That count is a tip now, with a figure: the
  lines that join the cells of a row are as many as its cells, less half the
  sum of the numbers of the two grid lines beside it, so a row along the
  frame beside a 2 is one straight run. After the third pass the tip got a
  form for boards with black cells, which counts only the cells that are not
  black. The two shades of the checkerboard that a hint, a figure of a tip
  and the legend draw are further apart (a contrast of 1.70 where it was
  1.23), and the two greys of the checkerboard on the board a little further
  apart too; the puzzles of a candidate stand in the list by size and then
  by level, and what the star and the tick of the list mean stands under the
  selectors.
- *How it was checked.* As before, every claim of a tip was tried on every
  loop of small boards, and the sentence of every step is found again by a
  test's own counting, on the 3,583 steps of the 44 samples and, in a
  larger run, on the steps of 3,888 generated puzzles. None of the three
  passes changed a puzzle, a solution or what a step puts on the board in
  the 40 samples that were there before, and the tables of section 5 come
  out byte for byte.

What was left as it is: the steps found by trying every way through a block
still say only that (94 of the 3,583 steps of the samples); a what-if says
that a rule is broken, not which; the rating has no step for the count along
a row, so no hint names it; the rules panel shows every tip of a candidate
at every level; with the rules open, no board of Line counts of 8×8 or
10×10 fits a desktop window of 1280×900; Reset still clears the count of
hints, a hint is still counted when it is shown, and the history of Undo
still ends at a reload.

### 7.7 Round five: the new level

Can a newcomer climb to the new level, and does the page carry them there?
Six players, instances of the second model as in round four, took Line
counts alone, with no second candidate: the first puzzle, the easy and the
medium one, the three 8×8 puzzles of "Fairly hard" in their order (the third
has two black cells), and then the hard puzzle as far as they got. Two
played before the second and third pass of 7.6, on a page that had the four
puzzles and, of the tips, the three counts of places and one checkerboard
tip whose example was one side of a numbered line. Four played after them,
with the row tip, the two checkerboard tips and the checkerboard on the
board.

| Player | Page | Fairly hard 1 | 2 | 3 | Hard puzzle |
|---|---|---:|---:|---:|---|
| Japanese, phone | before | 25 min | 40 min | 20 min | hints to the end (65 presses) |
| English, desktop | before | 35 min | 40 min | 25 min | stopped after 14 hints |
| Japanese, phone | after | 30 min | 60 min | 25 min | no hint, 50 min |
| English, desktop | after | 20 min | 30 min | 15 min | 1 hint, then walked the rest |
| Japanese, desktop | after | 25 min | 30 min | 25 min | finished after 2 hints |
| English, phone | after | 25 min | 30 min | 25 min | no hint, 35 min |

All six gave a clarity of 4 and a depth of 4. All 36 plays of the six
puzzles below the hard one were solved without a hint; three players also
opened the 10×10 puzzle of the level, and none went past its opening. The
minutes are the players' own estimates.

- **The level holds.** Its three puzzles needed no hint in any of the 18
  plays. Asked whether it is a good level, three say yes, one "mostly yes",
  one "partly", and one that its first and third puzzle are and its second
  is not; all six would play more of the level, the two Japanese phone
  players more like its first and third puzzle.
- **Its puzzles are uneven.** The second took every player the longest, 30
  to 60 minutes, and four of them the deepest case work: chains of 4 to 8
  steps for the two before, a chain of 12 steps and two of 8 to 10 after;
  the other two guessed there and did not refute the other branches. Four
  of the six call it the hardest of the three, one of them harder than the
  hard puzzle, and three ask for another order by difficulty (a fourth
  would move the puzzle with black cells later). The third, with its black
  cells, was the favourite: five of the six gave it the top mark for fun.
  On the route of the rating the first puzzle has one count of colours
  along a line, the third two and a step through a block, and the second
  three, a step through a block and one of *two ways in*. So a tier of the
  rating is not yet a difficulty.
- **The count along a row carries.** Before it was a tip, both players
  counted along rows unprompted and named it as what the page left out.
  After, all four call it their main tool from the first puzzle to the hard
  one ("the single most useful tip", "the workhorse"), on columns as much
  as on rows, and found it clear from its words and its figure with the sum
  ("made that tip usable immediately", said one). Two note that it does not
  say that both grid lines need a number; one of them applied it where one
  has none.
- **The rule of one grid line helps where it is found.** Before, with the
  older tip, one player never got a decisive step from the checkerboard and
  the other used it on halves of the board and on one small rectangle.
  After, all four could apply the tip from its words and figure. It decided
  something for one of them in all three puzzles and in the hard one, for
  one in the second and third, for one in the third only, through the
  sentence on black cells, and for one in the second only and together with
  other facts. So the level does not force the rule yet: what the rating
  needs there, a player can replace by the count along a row and by case
  splits of a few steps. All four say that the tip tells what the count is
  and not where to use it. The hints use it where the crossings from one
  colour are all drawn, or where a colour has as many open places as
  crossings still to come. One player first read the Japanese of the tip as
  speaking of the one row of cells next to the line, and another saw that
  it can be read so; two found that the form for boards without black cells
  leaves out the condition that the other form states.
- **The cliff stays above the new level.** In the hard puzzle the two before
  stalled, both partly over a loop that would close early and that they had
  missed. One let the hints finish the puzzle (65 presses of Hint over two
  passes; a hint takes one press to show and one to apply); the other
  stopped after 14 hints. Of the four after, two finished it without a hint,
  in 35 and 50 minutes, by listing the eight or nine shapes that the strip
  of two rows above a line with the number 2 can take (one of them did not
  refute the shapes it did not take), and two took hints: one finished
  after two, the other took one and then walked the rest. The hint that
  decided it is the step of round four, the count of colours on a block of
  three by three cells; none of the six found that block unaided. The tip
  for the hard level says the count, and its figure shows such a block, but
  all four say that it gives no advice on which part to choose. Asked where
  the cliff is, the two before and two of the four after put it between
  Fairly hard and Hard, one inside the new level, at its second puzzle, and
  one sees none: the hard puzzle is "a slope rather than a cliff for a
  patient player".
- **What the hints lack.** All six faulted the step that tries every way
  through a block of four cells, which is on the route of the second and the
  third puzzle of the level: it gives no reason, and it shows grid points
  inside and outside the loop, which no tip of Line counts teaches. All six
  name not closing a loop early as a deduction the puzzles need, most of
  them as one they used most; the hints have it as a technique, and no tip
  said it. No hint names the count along a row, the players' main tool,
  because the rating has no such step.
- **The page.** With the rules open, an 8×8 board does not fit a desktop
  window of 1280×900, and on the phone the rules panel is about two and a
  half screens tall. Three of the four after found that the rules and tips
  change without notice when a puzzle has black cells. One saw signs that a
  hint is counted again when it is shown again after a reload, as round four
  had found (7.5). The marks of every player survived a change of puzzle and
  a reload.
- **Below the new level.** Two of the four after found the easy puzzle as
  hard as the medium one or harder: they counted along rows and split
  cases where the hints of the easy puzzle need only the basic techniques,
  cell by cell.

After the round the tips were reworded for what it found, and these texts
have not been played. The base rule has a tip, in every candidate: "Never
close a loop early: when the two ends of one chain of lines are neighbours,
the side between them gets an ×, unless that line completes the whole loop."
The row tip says that both grid lines need a number. The tip of one grid
line speaks of all the cells on one side of the line, gives the condition
on boards without black cells too, and ends with where it decides
something: "Once the crossings from one colour are all drawn, every other
place where the loop could cross from a cell of that colour gets an ×." The
tip for the hard level names two kinds of parts worth trying, a row or
column between two numbered grid lines and a small block most of whose
outline is already decided. The new claims were tried on every loop of the
small boards, as those of the other tips are, and no puzzle, solution or
step of the samples changed.

### 7.8 What this is worth

- The players are language models: instances of one model in rounds one to
  three, of a second one in rounds four and five. They read a screenshot with
  unlimited patience, know the vocabulary of loop puzzles from their training
  (the players who got through the hard puzzle of One-way did it with the
  inside and outside of grid points, which the rules panel did not teach; the
  page draws them only with a switch that is off at first), do not get bored,
  and may be kinder or harsher than people. Their marks are not measurements,
  and where eight of them agree, that is less than eight people agreeing.
- The players of rounds one to three are strong solvers: in round three seven
  of eight finished every puzzle up to the hard tier without a hint. What
  they say about difficulty is about the order of the tiers, not about how
  hard a tier is for a newcomer. Those of rounds four and five are weaker:
  three of the four of round four took hints in the hard puzzle of Line
  counts, which all seven of round three had finished without one. The marks
  of the two groups are not on one scale.
- Rounds one and two had one or two plays of a candidate each, with two of the
  five candidates per player, and the three rounds used three versions of the
  page. Round three has seven plays of Line counts, five of Lakes and four of
  One-way; round four has four plays each of the control and of Line counts.
  Corner numbers was not played again. Round five has six plays of Line
  counts alone, two before and four after a change of the page: the two
  groups are different players, so what differs between them is not the
  page alone.
- In round three a player's second candidate came only after the first had
  been played through, hint walks included. In the four comparisons that
  include One-way the candidate played first was chosen every time; in the
  four of Line counts with Lakes the one played second was chosen three
  times. Order may matter, and eight comparisons cannot separate it from the
  candidates.
- Headless Chromium only, the phone emulated by window size and touch events.
  No real phone, no Safari, no Firefox.
- What the rounds are good for is narrower: misreadings of the rule sentences,
  places where the page is silent or does the thinking, whether a tier can be
  solved by reasoning at all, and whether the tiers of the rating are in the
  order in which a solver meets them. Such findings are concrete and can be
  checked on the page.

For the product they mean:

- Hints have to give the reason for the case at hand, show what it rests on,
  and use the words of the tips. A step that the rating finds by trying every
  way through a block needs a reason a person can repeat, or it must not be on
  the route of a puzzle below the top tier. A count that players make has to
  be a step that a hint can name: no hint names the count along a row, the
  main tool of the players of round five (7.7).
- Aids stay book-keeping unless switched on. The colouring of chains is
  book-keeping that players of Line counts and One-way wanted from the easy
  tier on, because the two ends of a long chain cannot be matched by eye.
- The idea a harder tier needs has to be taught before that tier, with a
  figure and with a puzzle that needs it exactly once: the count on a
  checkerboard for Line counts, grid points inside and outside for One-way.
  For Line counts the tier of one grid line is meant as that step (5.8),
  but in round five its puzzles could still be solved around the count
  (7.7); the choice of an area, which the tier above asks for, has no tier
  that teaches it before.
- The technique ladder of the chosen rule has to be built from the deductions
  people name, because a tier that the rating reaches by counting colours
  while a person reaches it by a simpler idea is mislabelled. For Lakes these
  are the sides inside a region, its two crossings and above all the ends of a
  visit, and with them the present hard tier is not hard. For Line counts: a
  loop that would close early, a line that has its number, a line that needs
  every place it has left, what a row still needs, a small number that cuts
  the board in two, the colours along one grid line, and only then the count
  on a chosen area. For One-way: the way in and the way out of a cell,
  parallel lines, the direction of a line along the frame, and grid points
  inside and outside.
- A tier is not yet a difficulty. Of the three puzzles of one tier, the
  second took each of six players the longest; one player took 25 to 60
  minutes over the three (7.7). Inside a tier the generator has to grade by
  what the route asks besides the technique of the tier: how many counts of
  colours, whether each stands where the crossings from one colour are
  complete, and no step that tries every way.
- Tips belong to levels. A tip should show from the level that needs it on
  and say where it bites; the rules panel of Line counts, with every tip and
  figure, fills about two and a half screens of a phone. The easy level
  runs on the basic techniques, cell by cell, and a player who starts by
  counting along rows makes it harder than it is (7.7).
- Black cells are terrain as well as clues. The studies have boards with
  none and with two, and the puzzle with two black cells was the favourite
  of round five. How many black cells a board should have, and in what
  shapes, was not studied; it is a question for the generator of the
  product.
- On a phone a hint may not move the board, and the marks of One-way need a
  drawing that can be read at the smallest cells the page draws (about 35 px
  on a 10×10 board on a phone; players had trouble at 41).

## 8. Reproducing

```sh
lab() { cargo run --release -p lab-cli -- "$@"; }

# The measurements and the tables of section 5 (about three minutes on four idle cores)
for scale in agnostic named; do
  lab study --scale $scale --sizes 6,8 --holes 0,2 --boards 200 --out rows-$scale-6-8.jsonl
  lab study --scale $scale --sizes 10 --holes 0,2 --boards 100 --out rows-$scale-10.jsonl
  lab study --scale $scale --sizes 12 --holes 0 --boards 10 --out rows-$scale-12.jsonl
done
lab report rows-agnostic-*.jsonl rows-named-*.jsonl --out docs/rule-lab-tables.md

# Thinning one clue set down the tiers, and each tier from all clues (5.7)
cargo run --release -p lab-variants --example measure -- 8 40
cargo run --release -p lab-variants --example direct -- 8 40

# The band identity of line counts as a count of its own (5.7)
cargo run --release -p lab-cli --example band_identity -- 60

# A tier of one grid line for line counts (5.8; under a minute)
cargo run --release -p lab-cli --example band_tier -- 200 100 3

# The sample page: eight puzzles per candidate and four fairly hard ones of line counts, checked from scratch
lab samples --out samples.json
lab verify samples.json
node lab/player/build.mjs samples.json samples.html
```

Everything is seeded (the default seed is 1): the same commands give the same
puzzles and the same tables, except for the columns of times.

## 9. Decision

**Line counts** is the rule of the product, and the product is named Zebra
Loop. What sections 5 to 7 support, in the order of the recommendation that
the choice followed:

1. **Line counts.** It is learned in a minute, and in round three it was the
   candidate most often chosen: by five of the seven players who had it, with
   a clarity of 3 to 5 and a depth of 3 to 5, both 4 in most plays (7.4).
   Against the control alone, all four players of round four chose it
   (7.5). Its tiers come in the order in which a solver meets them. A number
   for a whole grid line was not found as a clue of a loop or path through
   every cell; the count itself is known: for a part of a grid line on two
   boards of one author, for the marked sides of a line, and for lines of
   other kinds (6.4). Its hard tier was a cliff (all seven players of round
   three finished the hard puzzle only on paper, six of them by splitting
   cases), and so is that of the control (7.5). Between medium and hard the
   rating now has a tier of its own, the colours along one grid line, which
   nearly every board gives (5.8); six players solved its three puzzles
   without a hint. In the hard puzzle, two of the four who also had a tip
   for the count along a row finished without a hint, by listing the shapes
   of a strip; one finished after two hints, and one took one hint and then
   walked the rest (7.7). What it needs before it is a product: a ladder,
   tips and hints in the words of the deductions that players make, and a
   grading inside a tier, whose puzzles are uneven (7.7, 7.8); a way to
   teach the choice of an area, which the top tier asks for; and walls,
   more of them on larger boards (5.4).
2. **One-way.** It has the most in it: the most even profile of techniques
   (5.3), a depth of 5 from the two players who learned it first, and a form
   that was not found published, though its constraint was, on one board
   (6.3). It costs more to learn: clarity 3 in five of its seven plays over
   the three rounds, 4 in the two where it was played first with its new
   texts. Its marks are hard to read on a phone, and its hard tier needs the
   inside and outside of grid points: of its four players in round three one
   did not finish the hard puzzle and one finished it by trial and
   refutation (7.4).
3. **Lakes.** The clearest candidate, clarity 5 in six of its eight plays,
   and as rated it has no slope: the players of round three solved its hard
   and expert puzzles with the ideas of its easy ones (7.4). Its rule exists
   (6.5). It would be a first mode beside another rule rather than the rule.
4. **Corner numbers** measured well (5.2, 5.3) and is, seen from the other
   grid, Slitherlink through every dot (6.2). **Walls only** is the control
   and is shallow (5.3).

For Line counts the levels of a product would be four: easy (the basic
techniques), medium (the local techniques), hard (the colours along one grid
line) and expert (the count on a chosen area, and what-ifs above it), with
the count along a row as a step of its own that the rating has still to get
(7.8). On the sample page the third is "Fairly hard" and the fourth "Hard"
and "Expert".

The choice was made on this report and after playing the sample page: Line
counts, with these four levels to aim at, and what 7.8 lists as the work of
the product. The other candidates stay in `lab/` as they are. The name is
Zebra Loop (6.6).
