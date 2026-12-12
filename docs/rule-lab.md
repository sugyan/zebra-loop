# Rule lab

Which rules should the puzzle have? This document records how the question was
approached, what was measured, and what was left out and why. The code it refers
to lives in `lab/`.

**Status:** the desk study (sections 2 to 4) and the measurements (section 5) are
complete. The rules have not been chosen yet; the choice will be recorded in
section 7.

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
control is an estimate without a review:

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
  across a number; inside/outside labels. Related to Slitherlink, most closely
  to its variant with numbers on the points, seen from the dual grid: the loop
  runs through the cells and a number is never under the line. Risks: reads as
  a known genre in disguise; numbers are small on a phone.
- **One-way.** Techniques: the border flows clockwise; one way in and one way out
  of a cell; segments that run side by side flow in opposite directions; a
  crossed side has the inside on its right; corner audits of a cell. Loops with a
  direction exist (Nagareru-Loop, Icebarn), a fixed sense of rotation with
  optional one-way sides was not found. Risks: direction is hidden state, so
  clarity depends on the drawing and on showing the flow; a puzzle whose one-way
  sides could all be walls adds nothing.
- **Line counts.** Techniques: tallying a line; pairing crossings next to the
  border; segments along a row from the counts of the two lines beside it;
  checkerboard arithmetic across a line; the counts add up to the number of
  cells. Counts in the margin are familiar from other genres, counting crossings
  of a grid line was not found. Risks: 2(n − 1) clues for n² cells do not fix the
  loop on larger boards, so walls stay; the hard end is one family of arithmetic.
- **Lakes.** Techniques: an outline is crossed exactly twice; a lake of *k* cells
  holds *k* − 1 segments; dead ends are ends of the stroke; checkerboard colours
  of the two ends; narrow necks. Close to Entry Exit, which uses a full
  partition. Risks: the techniques are the base techniques made local; medium
  depth.

Of these the ladder of section 5 names tallying (*count reached*), the direction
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
the unedited output of `lab report` (see section 6). Candidates appear there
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
  candidates that have them.
- **What the ladder still lacks.** *Block patterns* and *cell patterns* are
  exhaustive checks of a window, not techniques a person would name; a product
  splits them into the handful of patterns that actually occur. *Colour count* is
  one rung for efforts that differ a lot. The corner check can go, and *two ways
  in* is easier than its place on the ladder says.

### 5.8 Limits of these numbers

- Four attempts per puzzle, and the first puzzle of the wanted tier is taken. A
  generator that tries longer gets higher shares; one that picks among several
  gets better puzzles.
- 12×12 stands on 10 boards.
- The ladder was fixed before the measurement and has not been calibrated on
  people. Steps and techniques stand in for difficulty; they are not difficulty.
- Whether a rule is clear at first sight is not in these tables at all. That is
  judged on the sample page.

## 6. Reproducing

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

# The sample page: eight puzzles per candidate, checked from scratch
lab samples --out samples.json
lab verify samples.json
node lab/player/build.mjs samples.json samples.html
```

Everything is seeded (the default seed is 1): the same commands give the same
puzzles and the same tables, except for the columns of times.

## 7. Decision

*To be recorded.*
