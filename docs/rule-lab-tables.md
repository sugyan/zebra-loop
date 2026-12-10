# Tiers of the agnostic scale

## Summary

Share of the boards that give a puzzle of exactly each of the tiers easy, medium and hard:

| variant | 6×6 | 6×6, 2 blocked cells | 8×8 | 8×8, 2 blocked cells | 10×10 | 10×10, 2 blocked cells | 12×12 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| boards | 200 | 200 | 200 | 200 | 100 | 100 | 10 |
| walls | 0% | 0% | 4% | 2% | 18% | 12% | 40% |
| posts | 84% | 42% | 99% | 91% | 100% | 98% | 100% |
| oneway | 48% | 4% | 88% | 46% | 99% | 92% | 100% |
| fords | 57% | 24% | 95% | 85% | 100% | 100% | 100% |
| lakes | 28% | 10% | 48% | 25% | 63% | 58% | 80% |

Time to make one hard puzzle in milliseconds, all attempts together: median and slowest.

| variant | 6×6 | 6×6, 2 blocked cells | 8×8 | 8×8, 2 blocked cells | 10×10 | 10×10, 2 blocked cells | 12×12 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| walls | 2.5 / 8.2 | 1.3 / 5.5 | 9.2 / 36.8 | 6.3 / 17.1 | 23.7 / 37.2 | 22.0 / 82.5 | 58.8 / 74.5 |
| posts | 3.3 / 11.4 | 2.3 / 5.4 | 9.5 / 45.7 | 8.8 / 35.0 | 26.3 / 60.8 | 26.1 / 80.5 | 107.0 / 235.5 |
| oneway | 5.2 / 9.0 | 2.8 / 6.8 | 14.4 / 158.7 | 15.6 / 53.6 | 32.2 / 133.0 | 35.3 / 197.8 | 101.6 / 191.1 |
| fords | 3.3 / 7.9 | 2.0 / 6.7 | 8.5 / 48.6 | 7.7 / 43.7 | 23.0 / 49.2 | 21.7 / 75.9 | 63.3 / 128.1 |
| lakes | 3.1 / 6.1 | 1.9 / 5.4 | 10.9 / 31.3 | 9.0 / 45.6 | 29.9 / 145.5 | 28.0 / 91.2 | 50.8 / 148.7 |

## 6×6

200 boards, 5200 puzzles; 0 of them without a unique solution.

Share of the boards that give a puzzle of exactly the wanted tier, and of the boards that give all of easy, medium and hard:

| variant | easy | medium | hard | expert | minimal | easy to hard |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| walls | 100% | 89% | 0% | 0% | 0% | 0% |
| posts | 100% | 100% | 84% | 54% | 18% | 84% |
| oneway | 100% | 100% | 48% | 9% | 8% | 48% |
| oneway-tutorial | 100% | – | – | – | – | – |
| fords | 100% | 92% | 60% | 53% | 22% | 57% |
| lakes | 100% | 100% | 28% | 4% | 0% | 28% |

The puzzles of exactly the wanted tier (medians). *giveaways*: clues other than walls and arrows that settle a side all by themselves. *first pass*: share of the undecided sides that the first propagation settles, with the rules of the easy tier and with all rules. *what-ifs*: single assumptions that have to be refuted after that, with all rules; *deep* ones need more than one round. *depth*: the puzzles by the deepest what-if they need.

| variant | tier | puzzles | clues | of which | giveaways | first pass (easy rules) | first pass (all rules) | what-ifs | deep | depth |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| walls | easy | 200 | 8 | 8 walls | 0 | 100% | 100% | 0 | 0 | P 200 |
| walls | medium | 178 | 7 | 7 walls | 0 | 51% | 52% | 1 | 0 | P 28, D1 150 |
| walls | hard | 1 | 8 | 8 walls | 0 | 40% | 40% | 6 | 1 | D2 1 |
| posts | easy | 200 | 7 | 7 numbers | 1 | 100% | 100% | 0 | 0 | P 200 |
| posts | medium | 200 | 6 | 6 numbers | 0 | 13% | 13% | 5 | 0 | P 1, D1 199 |
| posts | hard | 169 | 7 | 7 numbers | 0 | 13% | 13% | 8 | 2 | D2 169 |
| posts | expert | 107 | 7 | 7 numbers | 0 | 13% | 13% | 10 | 4 | D4 107 |
| posts | minimal | 35 | 8 | 8 numbers | 0 | 13% | 13% | 12 | 7 | DINF 32, XX 3 |
| oneway | easy | 200 | 8 | 3 walls, 5 one-way uncrossed | 1 | 100% | 100% | 0 | 0 | P 200 |
| oneway | medium | 200 | 9 | 1 walls, 4 one-way crossed, 3 one-way uncrossed | 0 | 24% | 24% | 7 | 0 | D1 200 |
| oneway | hard | 95 | 9 | 1 walls, 5 one-way crossed, 3 one-way uncrossed | 0 | 22% | 22% | 8 | 2 | D2 95 |
| oneway | expert | 18 | 11 | 5.5 one-way crossed, 3.5 one-way uncrossed | 0 | 17% | 17% | 10.5 | 2 | D4 18 |
| oneway | minimal | 15 | 10 | 1 walls, 7 one-way crossed, 2 one-way uncrossed | 0 | 22% | 22% | 10 | 3 | DINF 14, XX 1 |
| oneway-tutorial | easy | 200 | 9 | 2 walls, 2 one-way crossed, 5 one-way uncrossed | 1 | 100% | 100% | 0 | 0 | P 200 |
| fords | easy | 200 | 6 | 1 walls, 5 line counts | 2 | 100% | 100% | 0 | 0 | P 200 |
| fords | medium | 185 | 6 | 1 walls, 5 line counts | 2 | 40% | 40% | 5 | 0 | P 4, D1 181 |
| fords | hard | 119 | 7 | 1 walls, 6 line counts | 1 | 42% | 42% | 6 | 1 | D2 119 |
| fords | expert | 106 | 7 | 1 walls, 6 line counts | 1 | 34% | 34% | 8 | 3 | D4 106 |
| fords | minimal | 43 | 7 | 1 walls, 6 line counts | 1 | 27% | 27% | 8 | 3 | DINF 27, XX 16 |
| lakes | easy | 200 | 5 | 3 walls, 2 lakes, 16 lake cells | 0 | 100% | 100% | 0 | 0 | P 200 |
| lakes | medium | 200 | 3 | 1 walls, 3 lakes, 20 lake cells | 0 | 14% | 14% | 7 | 0 | D1 200 |
| lakes | hard | 55 | 3 | 3 lakes, 19 lake cells | 0 | 13% | 13% | 12 | 2 | D2 55 |
| lakes | expert | 7 | 3 | 1 walls, 2 lakes, 16 lake cells | 0 | 14% | 14% | 14 | 4 | D4 7 |
| lakes | minimal | 1 | 3 | 1 walls, 2 lakes, 16 lake cells | 0 | 14% | 14% | 4 | 3 | XX 1 |

The same puzzles in named techniques, always taking the cheapest technique that has a step. *steps* and *techniques*: the steps above the basic rung and the different techniques among them (medians). *no what-if*: the puzzles solved without one. *lowest rung*: the puzzles by the lowest rung of the ladder that solves them.

| variant | tier | puzzles | steps | techniques | no what-if | what-if steps | lowest rung |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| walls | easy | 200 | 0 | 0 | 100% | 0 | basic 200 |
| walls | medium | 178 | 2 | 2 | 100% | 0 | local 141, regions 37 |
| walls | hard | 1 | 8 | 3 | 100% | 0 | regions 1 |
| posts | easy | 200 | 0 | 0 | 100% | 0 | basic 200 |
| posts | medium | 200 | 3 | 2 | 100% | 0 | local 152, regions 47, what-if-1 1 |
| posts | hard | 169 | 7 | 4 | 17% | 2 | local 2, regions 27, what-if-1 33, what-if-2 107 |
| posts | expert | 107 | 9 | 5 | 3% | 4 | regions 3, what-if-2 21, none 83 |
| posts | minimal | 35 | 12 | 5 | 0% | 7 | none 35 |
| oneway | easy | 200 | 0 | 0 | 100% | 0 | basic 200 |
| oneway | medium | 200 | 6 | 2 | 100% | 0 | local 190, regions 10 |
| oneway | hard | 95 | 6 | 3 | 93% | 0 | local 69, regions 19, what-if-1 2, what-if-2 5 |
| oneway | expert | 18 | 8 | 4 | 33% | 1 | local 3, regions 3, what-if-2 4, none 8 |
| oneway | minimal | 15 | 8 | 4 | 0% | 2 | what-if-2 2, none 13 |
| oneway-tutorial | easy | 200 | 0 | 0 | 100% | 0 | basic 200 |
| fords | easy | 200 | 0 | 0 | 100% | 0 | basic 200 |
| fords | medium | 185 | 4 | 2 | 84% | 0 | local 20, regions 135, what-if-1 30 |
| fords | hard | 119 | 6 | 3 | 5% | 2 | regions 6, what-if-1 39, what-if-2 74 |
| fords | expert | 106 | 8 | 4 | 0% | 3 | what-if-1 3, what-if-2 56, none 47 |
| fords | minimal | 43 | 10 | 5 | 2% | 5 | regions 1, what-if-1 1, none 41 |
| lakes | easy | 200 | 0 | 0 | 100% | 0 | basic 200 |
| lakes | medium | 200 | 4 | 2 | 79% | 0 | local 5, regions 153, what-if-1 42 |
| lakes | hard | 55 | 8 | 4 | 31% | 4 | regions 17, what-if-1 8, what-if-2 30 |
| lakes | expert | 7 | 12 | 4 | 14% | 7 | regions 1, what-if-2 5, none 1 |
| lakes | minimal | 1 | 5 | 3 | 0% | 5 | none 1 |

Steps per puzzle of each technique after the four basic ones (means; a dot for none at all). *flow* belongs to the basic rung and is not among the steps of the table above.

| variant | tier | flow | junction | inside-outside | corner-audit | cell-patterns | block-patterns | two-ways-in | colour-count | wide-patterns | what-if-1 | what-if-2 | what-if-4 | what-if-deep |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| walls | easy | · | · | · | · | · | · | · | · | · | · | · | · | · |
| walls | medium | · | 1.8 | 0.1 | · | · | 0.3 | 0.2 | 0.1 | · | · | · | · | · |
| walls | hard | · | 3.0 | · | · | · | · | 1.0 | 4.0 | · | · | · | · | · |
| posts | easy | · | · | · | · | · | · | · | · | · | · | · | · | · |
| posts | medium | · | 0.5 | 0.1 | · | · | 2.7 | 0.1 | 0.1 | 0.1 | 0.0 | · | · | · |
| posts | hard | · | 0.6 | 0.3 | · | · | 2.6 | 0.1 | 0.6 | 0.7 | 0.7 | 1.5 | · | · |
| posts | expert | · | 0.5 | 0.3 | · | · | 2.5 | 0.1 | 0.7 | 0.6 | 0.6 | 1.8 | 1.7 | · |
| posts | minimal | · | 0.6 | 0.4 | · | · | 2.1 | 0.1 | 0.7 | 0.6 | 0.2 | 1.8 | 3.4 | 1.2 |
| oneway | easy | 5.4 | · | · | · | · | · | · | · | · | · | · | · | · |
| oneway | medium | 3.7 | 2.6 | 0.1 | · | 2.4 | 0.6 | 0.0 | 0.0 | 0.0 | · | · | · | · |
| oneway | hard | 2.7 | 2.5 | 0.1 | · | 2.3 | 1.0 | 0.0 | 0.1 | 0.2 | 0.0 | 0.1 | · | · |
| oneway | expert | 2.8 | 1.9 | 0.2 | · | 3.2 | 1.6 | · | 0.2 | 0.3 | 0.1 | 0.4 | 0.6 | · |
| oneway | minimal | 2.1 | 2.3 | · | · | 2.9 | 1.3 | · | 0.1 | 0.4 | 0.3 | 0.3 | 0.5 | 0.9 |
| oneway-tutorial | easy | 5.2 | · | · | · | · | · | · | · | · | · | · | · | · |
| fords | easy | · | · | · | · | · | · | · | · | · | · | · | · | · |
| fords | medium | · | 1.0 | 0.0 | · | · | 0.4 | 0.1 | 2.5 | · | 0.2 | · | · | · |
| fords | hard | · | 0.6 | 0.1 | · | · | 0.4 | 0.1 | 3.1 | 0.1 | 1.0 | 1.0 | · | · |
| fords | expert | · | 0.6 | 0.2 | · | · | 0.6 | 0.1 | 2.8 | 0.1 | 0.8 | 1.9 | 0.7 | · |
| fords | minimal | · | 0.6 | 0.3 | · | · | 0.3 | 0.0 | 2.5 | 0.0 | 0.6 | 1.7 | 2.0 | 0.6 |
| lakes | easy | · | · | · | · | · | · | · | · | · | · | · | · | · |
| lakes | medium | · | 1.1 | 0.1 | · | · | 0.5 | 0.0 | 2.2 | 0.1 | 0.6 | · | · | · |
| lakes | hard | · | 1.3 | 0.1 | · | · | 0.4 | 0.2 | 2.7 | 0.1 | 2.1 | 1.5 | · | · |
| lakes | expert | · | 1.0 | 0.4 | · | · | 1.0 | 0.3 | 2.1 | 0.1 | 2.9 | 3.0 | 0.1 | · |
| lakes | minimal | · | · | · | · | · | · | · | · | · | 2.0 | 2.0 | 1.0 | · |

One-way sides: the share of them that the loop crosses (median), and the puzzles in which it crosses none, so that every one-way side could as well be a wall:

| variant | tier | puzzles | crossed | none crossed |
| --- | ---: | ---: | ---: | ---: |
| oneway | easy | 200 | 0% | 71% |
| oneway | medium | 200 | 62% | 0% |
| oneway | hard | 95 | 62% | 0% |
| oneway | expert | 18 | 62% | 0% |
| oneway | minimal | 15 | 78% | 0% |
| oneway-tutorial | easy | 200 | 29% | 0% |

Time to make one puzzle in milliseconds, all attempts together, whether or not the tier was reached:

| variant | tier | median | 90% | slowest | attempts |
| --- | ---: | ---: | ---: | ---: | ---: |
| walls | easy | 0.1 | 0.1 | 0.3 | 1.00 |
| walls | medium | 0.9 | 2.1 | 3.5 | 1.90 |
| walls | hard | 2.5 | 3.3 | 8.2 | 3.99 |
| walls | expert | 2.5 | 3.3 | 4.3 | 4.00 |
| walls | minimal | 1.7 | 1.9 | 6.7 | 4.00 |
| posts | easy | 0.3 | 0.4 | 0.7 | 1.00 |
| posts | medium | 1.2 | 2.0 | 3.7 | 1.01 |
| posts | hard | 3.3 | 5.5 | 11.4 | 2.10 |
| posts | expert | 5.0 | 7.2 | 10.8 | 2.92 |
| posts | minimal | 5.2 | 6.4 | 12.5 | 3.70 |
| oneway | easy | 0.4 | 0.5 | 1.9 | 1.00 |
| oneway | medium | 1.7 | 2.9 | 7.8 | 1.00 |
| oneway | hard | 5.2 | 7.1 | 9.0 | 3.15 |
| oneway | expert | 6.3 | 8.0 | 10.1 | 3.88 |
| oneway | minimal | 4.5 | 5.5 | 7.4 | 3.81 |
| oneway-tutorial | easy | 0.8 | 0.8 | 2.8 | 1.00 |
| fords | easy | 0.2 | 0.2 | 0.6 | 1.00 |
| fords | medium | 1.4 | 2.7 | 4.6 | 1.72 |
| fords | hard | 3.3 | 5.0 | 7.9 | 2.88 |
| fords | expert | 3.7 | 5.6 | 9.8 | 2.93 |
| fords | minimal | 3.0 | 3.9 | 8.9 | 3.60 |
| lakes | easy | 0.3 | 0.3 | 0.6 | 1.00 |
| lakes | medium | 0.8 | 1.2 | 2.7 | 1.00 |
| lakes | hard | 3.1 | 4.3 | 6.1 | 3.48 |
| lakes | expert | 3.4 | 4.3 | 7.2 | 3.96 |
| lakes | minimal | 3.2 | 3.8 | 5.6 | 4.00 |

## 6×6, 2 blocked cells

200 boards, 5200 puzzles; 0 of them without a unique solution.

Share of the boards that give a puzzle of exactly the wanted tier, and of the boards that give all of easy, medium and hard:

| variant | easy | medium | hard | expert | minimal | easy to hard |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| walls | 100% | 56% | 0% | 0% | 0% | 0% |
| posts | 100% | 100% | 42% | 18% | 4% | 42% |
| oneway | 100% | 100% | 4% | 0% | 0% | 4% |
| oneway-tutorial | 100% | – | – | – | – | – |
| fords | 100% | 72% | 28% | 18% | 2% | 24% |
| lakes | 100% | 100% | 10% | 0% | 0% | 10% |

The puzzles of exactly the wanted tier (medians). *giveaways*: clues other than walls and arrows that settle a side all by themselves. *first pass*: share of the undecided sides that the first propagation settles, with the rules of the easy tier and with all rules. *what-ifs*: single assumptions that have to be refuted after that, with all rules; *deep* ones need more than one round. *depth*: the puzzles by the deepest what-if they need.

| variant | tier | puzzles | clues | of which | giveaways | first pass (easy rules) | first pass (all rules) | what-ifs | deep | depth |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| walls | easy | 200 | 4 | 4 walls | 0 | 100% | 100% | 0 | 0 | P 200 |
| walls | medium | 112 | 4 | 4 walls | 0 | 54% | 57% | 1 | 0 | P 32, D1 80 |
| posts | easy | 200 | 5 | 4.5 numbers | 1 | 100% | 100% | 0 | 0 | P 200 |
| posts | medium | 200 | 3 | 3 numbers | 0 | 37% | 37% | 4 | 0 | D1 200 |
| posts | hard | 84 | 4 | 4 numbers | 0 | 29% | 29% | 6 | 1 | D2 84 |
| posts | expert | 37 | 5 | 5 numbers | 0 | 29% | 29% | 7 | 3 | D4 37 |
| posts | minimal | 7 | 6 | 6 numbers | 0 | 26% | 26% | 9 | 6 | DINF 7 |
| oneway | easy | 200 | 5 | 2 walls, 3 one-way uncrossed | 1 | 100% | 100% | 0 | 0 | P 200 |
| oneway | medium | 200 | 5 | 2 one-way crossed, 2 one-way uncrossed | 0 | 39% | 40% | 4 | 0 | P 1, D1 199 |
| oneway | hard | 9 | 6 | 1 walls, 3 one-way crossed, 2 one-way uncrossed | 0 | 35% | 35% | 6 | 1 | D2 9 |
| oneway | minimal | 1 | 6 | 6 one-way crossed | 0 | 31% | 31% | 8 | 1 | DINF 1 |
| oneway-tutorial | easy | 200 | 6 | 1 walls, 2 one-way crossed, 2 one-way uncrossed | 1 | 100% | 100% | 0 | 0 | P 200 |
| fords | easy | 200 | 4 | 4 line counts | 2 | 100% | 100% | 0 | 0 | P 200 |
| fords | medium | 145 | 4 | 4 line counts | 1 | 45% | 45% | 2 | 0 | P 2, D1 143 |
| fords | hard | 57 | 5 | 5 line counts | 1 | 38% | 38% | 8 | 1 | D2 57 |
| fords | expert | 36 | 4 | 4 line counts | 1 | 40% | 40% | 7 | 3 | D4 36 |
| fords | minimal | 5 | 4 | 4 line counts | 0 | 29% | 29% | 8 | 3 | DINF 4, XX 1 |
| lakes | easy | 200 | 3 | 1 walls, 2 lakes, 14 lake cells | 1 | 100% | 100% | 0 | 0 | P 200 |
| lakes | medium | 200 | 2 | 2 lakes, 14 lake cells | 0 | 37% | 37% | 4 | 0 | P 1, D1 199 |
| lakes | hard | 19 | 2 | 2 lakes, 14 lake cells | 0 | 29% | 29% | 8 | 1 | D2 19 |
| lakes | expert | 1 | 1 | 1 lakes, 8 lake cells | 0 | 22% | 22% | 12 | 7 | D4 1 |

The same puzzles in named techniques, always taking the cheapest technique that has a step. *steps* and *techniques*: the steps above the basic rung and the different techniques among them (medians). *no what-if*: the puzzles solved without one. *lowest rung*: the puzzles by the lowest rung of the ladder that solves them.

| variant | tier | puzzles | steps | techniques | no what-if | what-if steps | lowest rung |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| walls | easy | 200 | 0 | 0 | 100% | 0 | basic 200 |
| walls | medium | 112 | 2 | 2 | 100% | 0 | local 82, regions 30 |
| posts | easy | 200 | 0 | 0 | 100% | 0 | basic 200 |
| posts | medium | 200 | 3 | 2 | 96% | 0 | local 157, regions 36, what-if-1 7 |
| posts | hard | 84 | 5 | 3 | 17% | 1 | local 4, regions 10, what-if-1 17, what-if-2 53 |
| posts | expert | 37 | 7 | 5 | 0% | 3 | what-if-2 15, none 22 |
| posts | minimal | 7 | 8 | 3 | 0% | 5 | none 7 |
| oneway | easy | 200 | 0 | 0 | 100% | 0 | basic 200 |
| oneway | medium | 200 | 3 | 2 | 100% | 0 | local 193, regions 7 |
| oneway | hard | 9 | 4 | 3 | 89% | 0 | local 8, what-if-1 1 |
| oneway | minimal | 1 | 8 | 4 | 0% | 2 | none 1 |
| oneway-tutorial | easy | 200 | 0 | 0 | 100% | 0 | basic 200 |
| fords | easy | 200 | 0 | 0 | 100% | 0 | basic 200 |
| fords | medium | 145 | 3 | 2 | 93% | 0 | local 40, regions 95, what-if-1 10 |
| fords | hard | 57 | 6 | 3 | 4% | 2 | regions 2, what-if-1 25, what-if-2 30 |
| fords | expert | 36 | 7 | 4 | 0% | 3 | what-if-2 26, none 10 |
| fords | minimal | 5 | 10 | 5 | 0% | 3 | none 5 |
| lakes | easy | 200 | 0 | 0 | 100% | 0 | basic 200 |
| lakes | medium | 200 | 2 | 2 | 88% | 0 | local 23, regions 154, what-if-1 23 |
| lakes | hard | 19 | 8 | 4 | 26% | 4 | regions 5, what-if-1 2, what-if-2 12 |
| lakes | expert | 1 | 14 | 6 | 0% | 9 | what-if-2 1 |

Steps per puzzle of each technique after the four basic ones (means; a dot for none at all). *flow* belongs to the basic rung and is not among the steps of the table above.

| variant | tier | flow | junction | inside-outside | corner-audit | cell-patterns | block-patterns | two-ways-in | colour-count | wide-patterns | what-if-1 | what-if-2 | what-if-4 | what-if-deep |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| walls | easy | · | · | · | · | · | · | · | · | · | · | · | · | · |
| walls | medium | · | 1.5 | 0.1 | · | · | 0.3 | 0.2 | 0.1 | · | · | · | · | · |
| posts | easy | · | · | · | · | · | · | · | · | · | · | · | · | · |
| posts | medium | · | 0.9 | 0.1 | · | · | 2.0 | 0.1 | 0.1 | 0.1 | 0.0 | · | · | · |
| posts | hard | · | 0.5 | 0.2 | · | · | 1.8 | 0.1 | 0.4 | 0.6 | 0.7 | 1.0 | · | · |
| posts | expert | · | 0.8 | 0.4 | · | · | 1.5 | 0.1 | 0.5 | 0.5 | 0.5 | 1.8 | 0.9 | · |
| posts | minimal | · | 0.3 | 0.3 | · | · | 1.1 | · | 0.3 | 0.4 | 0.3 | 1.4 | 3.4 | 0.6 |
| oneway | easy | 2.8 | · | · | · | · | · | · | · | · | · | · | · | · |
| oneway | medium | 2.5 | 2.0 | 0.2 | · | 1.1 | 0.2 | 0.0 | 0.0 | · | · | · | · | · |
| oneway | hard | 1.3 | 2.2 | 0.1 | · | 1.8 | 0.8 | · | 0.1 | 0.1 | 0.1 | · | · | · |
| oneway | minimal | 1.0 | 2.0 | · | · | 4.0 | · | · | · | · | 1.0 | · | · | 1.0 |
| oneway-tutorial | easy | 2.9 | · | · | · | · | · | · | · | · | · | · | · | · |
| fords | easy | · | · | · | · | · | · | · | · | · | · | · | · | · |
| fords | medium | · | 1.1 | 0.0 | · | · | 0.1 | 0.1 | 1.6 | · | 0.1 | · | · | · |
| fords | hard | · | 1.0 | 0.1 | · | · | 0.1 | 0.2 | 2.8 | 0.2 | 1.3 | 0.6 | · | · |
| fords | expert | · | 0.9 | 0.2 | · | · | 0.1 | 0.1 | 2.2 | 0.1 | 1.0 | 1.9 | 0.3 | · |
| fords | minimal | · | 2.0 | · | · | · | · | · | 3.4 | · | 0.8 | 1.0 | 1.2 | 0.6 |
| lakes | easy | · | · | · | · | · | · | · | · | · | · | · | · | · |
| lakes | medium | · | 0.8 | 0.1 | · | · | 0.3 | 0.0 | 1.1 | 0.1 | 0.3 | · | · | · |
| lakes | hard | · | 1.0 | 0.6 | · | · | 0.4 | · | 1.4 | 0.1 | 3.0 | 1.1 | · | · |
| lakes | expert | · | 2.0 | 1.0 | · | · | 1.0 | · | 1.0 | · | 3.0 | 6.0 | · | · |

One-way sides: the share of them that the loop crosses (median), and the puzzles in which it crosses none, so that every one-way side could as well be a wall:

| variant | tier | puzzles | crossed | none crossed |
| --- | ---: | ---: | ---: | ---: |
| oneway | easy | 196 | 0% | 85% |
| oneway | medium | 199 | 60% | 1% |
| oneway | hard | 9 | 60% | 0% |
| oneway | minimal | 1 | 100% | 0% |
| oneway-tutorial | easy | 200 | 50% | 0% |

Time to make one puzzle in milliseconds, all attempts together, whether or not the tier was reached:

| variant | tier | median | 90% | slowest | attempts |
| --- | ---: | ---: | ---: | ---: | ---: |
| walls | easy | 0.1 | 0.1 | 0.2 | 1.00 |
| walls | medium | 0.9 | 1.4 | 2.1 | 2.90 |
| walls | hard | 1.3 | 1.8 | 5.5 | 4.00 |
| walls | expert | 1.3 | 1.8 | 4.9 | 4.00 |
| walls | minimal | 1.2 | 1.4 | 3.4 | 4.00 |
| posts | easy | 0.2 | 0.3 | 0.5 | 1.00 |
| posts | medium | 0.7 | 1.3 | 2.3 | 1.16 |
| posts | hard | 2.3 | 3.7 | 5.4 | 3.18 |
| posts | expert | 2.8 | 4.2 | 6.2 | 3.71 |
| posts | minimal | 3.2 | 3.9 | 9.6 | 3.94 |
| oneway | easy | 0.3 | 0.4 | 0.9 | 1.00 |
| oneway | medium | 0.7 | 1.2 | 3.7 | 1.06 |
| oneway | hard | 2.8 | 3.9 | 6.8 | 3.91 |
| oneway | expert | 2.9 | 4.1 | 7.5 | 4.00 |
| oneway | minimal | 2.7 | 3.4 | 11.6 | 3.98 |
| oneway-tutorial | easy | 0.6 | 0.7 | 3.2 | 1.00 |
| fords | easy | 0.2 | 0.2 | 0.3 | 1.00 |
| fords | medium | 1.0 | 1.9 | 2.5 | 2.19 |
| fords | hard | 2.0 | 3.3 | 6.7 | 3.48 |
| fords | expert | 2.2 | 3.5 | 6.5 | 3.65 |
| fords | minimal | 2.2 | 3.0 | 5.0 | 3.98 |
| lakes | easy | 0.2 | 0.2 | 2.5 | 1.00 |
| lakes | medium | 0.5 | 1.0 | 1.9 | 1.26 |
| lakes | hard | 1.9 | 2.5 | 5.4 | 3.81 |
| lakes | expert | 2.0 | 2.6 | 10.6 | 3.99 |
| lakes | minimal | 2.2 | 2.7 | 4.9 | 4.00 |

## 8×8

200 boards, 5200 puzzles; 0 of them without a unique solution.

Share of the boards that give a puzzle of exactly the wanted tier, and of the boards that give all of easy, medium and hard:

| variant | easy | medium | hard | expert | minimal | easy to hard |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| walls | 100% | 100% | 4% | 1% | 0% | 4% |
| posts | 100% | 100% | 99% | 89% | 58% | 99% |
| oneway | 100% | 100% | 88% | 40% | 30% | 88% |
| oneway-tutorial | 100% | – | – | – | – | – |
| fords | 100% | 100% | 95% | 92% | 86% | 95% |
| lakes | 100% | 100% | 48% | 11% | 3% | 48% |

The puzzles of exactly the wanted tier (medians). *giveaways*: clues other than walls and arrows that settle a side all by themselves. *first pass*: share of the undecided sides that the first propagation settles, with the rules of the easy tier and with all rules. *what-ifs*: single assumptions that have to be refuted after that, with all rules; *deep* ones need more than one round. *depth*: the puzzles by the deepest what-if they need.

| variant | tier | puzzles | clues | of which | giveaways | first pass (easy rules) | first pass (all rules) | what-ifs | deep | depth |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| walls | easy | 200 | 16 | 16 walls | 0 | 100% | 100% | 0 | 0 | P 200 |
| walls | medium | 200 | 15 | 15 walls | 0 | 50% | 52% | 2 | 0 | P 28, D1 172 |
| walls | hard | 8 | 15 | 15 walls | 0 | 44% | 44% | 7 | 1 | D2 8 |
| walls | expert | 2 | 14.5 | 14.5 walls | 0 | 41% | 41% | 11.5 | 4 | D4 2 |
| posts | easy | 200 | 16 | 16 numbers | 1 | 100% | 100% | 0 | 0 | P 200 |
| posts | medium | 200 | 12 | 12 numbers | 1 | 12% | 12% | 11 | 0 | D1 200 |
| posts | hard | 198 | 13 | 13 numbers | 0 | 7% | 7% | 16 | 4 | D2 198 |
| posts | expert | 178 | 13 | 13 numbers | 1 | 12% | 12% | 19 | 8 | D4 178 |
| posts | minimal | 117 | 13 | 13 numbers | 0 | 7% | 7% | 20 | 10 | DINF 88, XX 29 |
| oneway | easy | 200 | 17 | 7 walls, 1 one-way crossed, 9.5 one-way uncrossed | 1 | 100% | 100% | 0 | 0 | P 200 |
| oneway | medium | 200 | 20 | 3 walls, 8.5 one-way crossed, 8 one-way uncrossed | 0.5 | 17% | 17% | 16.5 | 0 | D1 200 |
| oneway | hard | 177 | 19 | 2 walls, 9 one-way crossed, 7 one-way uncrossed | 0 | 15% | 15% | 18 | 2 | D2 177 |
| oneway | expert | 79 | 21 | 2 walls, 10 one-way crossed, 8 one-way uncrossed | 0 | 16% | 16% | 20 | 4 | D4 79 |
| oneway | minimal | 59 | 20 | 2 walls, 10 one-way crossed, 7 one-way uncrossed | 0 | 16% | 16% | 18 | 4 | DINF 36, XX 23 |
| oneway-tutorial | easy | 200 | 18 | 4 walls, 2 one-way crossed, 11 one-way uncrossed, 2 arrows | 1 | 100% | 100% | 0 | 0 | P 200 |
| fords | easy | 200 | 13 | 4 walls, 9 line counts | 1 | 100% | 100% | 0 | 0 | P 200 |
| fords | medium | 200 | 12 | 3 walls, 9 line counts | 1 | 32% | 32% | 9 | 0 | P 3, D1 197 |
| fords | hard | 190 | 13 | 3 walls, 9.5 line counts | 1 | 26% | 26% | 15 | 2 | D2 190 |
| fords | expert | 183 | 12 | 3 walls, 10 line counts | 1 | 23% | 23% | 18 | 6 | D4 183 |
| fords | minimal | 173 | 12 | 3 walls, 10 line counts | 1 | 21% | 21% | 13 | 6 | DINF 76, XX 97 |
| lakes | easy | 200 | 11 | 6 walls, 5 lakes, 34 lake cells | 0 | 100% | 100% | 0 | 0 | P 200 |
| lakes | medium | 200 | 6 | 1 walls, 5 lakes, 36 lake cells | 0 | 7% | 7% | 19 | 0 | D1 200 |
| lakes | hard | 95 | 6 | 1 walls, 5 lakes, 36 lake cells | 0 | 7% | 7% | 23 | 2 | D2 95 |
| lakes | expert | 22 | 6 | 1 walls, 5 lakes, 35 lake cells | 0 | 8% | 8% | 23.5 | 6 | D4 22 |
| lakes | minimal | 6 | 5 | 1 walls, 4 lakes, 32 lake cells | 0 | 9% | 9% | 16.5 | 4.5 | DINF 2, XX 4 |

The same puzzles in named techniques, always taking the cheapest technique that has a step. *steps* and *techniques*: the steps above the basic rung and the different techniques among them (medians). *no what-if*: the puzzles solved without one. *lowest rung*: the puzzles by the lowest rung of the ladder that solves them.

| variant | tier | puzzles | steps | techniques | no what-if | what-if steps | lowest rung |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| walls | easy | 200 | 0 | 0 | 100% | 0 | basic 200 |
| walls | medium | 200 | 4 | 2 | 98% | 0 | local 126, regions 71, what-if-1 3 |
| walls | hard | 8 | 6.5 | 3 | 75% | 0 | regions 6, what-if-1 2 |
| walls | expert | 2 | 6 | 3 | 100% | 0 | regions 2 |
| posts | easy | 200 | 0 | 0 | 100% | 0 | basic 200 |
| posts | medium | 200 | 8.5 | 3 | 91% | 0 | local 93, regions 89, what-if-1 18 |
| posts | hard | 198 | 13 | 5 | 15% | 3 | local 3, regions 26, what-if-1 26, what-if-2 143 |
| posts | expert | 178 | 16 | 6 | 3% | 6 | regions 5, what-if-2 35, none 138 |
| posts | minimal | 117 | 19 | 7 | 0% | 9 | what-if-2 1, none 116 |
| oneway | easy | 200 | 0 | 0 | 100% | 0 | basic 200 |
| oneway | medium | 200 | 13 | 3 | 96% | 0 | local 139, regions 53, what-if-1 8 |
| oneway | hard | 177 | 14 | 4 | 75% | 0 | local 62, regions 70, what-if-1 20, what-if-2 25 |
| oneway | expert | 79 | 16 | 5 | 38% | 1 | local 2, regions 28, what-if-1 8, what-if-2 10, none 31 |
| oneway | minimal | 59 | 16 | 6 | 24% | 3 | local 1, regions 13, what-if-2 3, none 42 |
| oneway-tutorial | easy | 200 | 0 | 0 | 100% | 0 | basic 200 |
| fords | easy | 200 | 0 | 0 | 100% | 0 | basic 200 |
| fords | medium | 200 | 7 | 3 | 80% | 0 | local 10, regions 151, what-if-1 39 |
| fords | hard | 190 | 10 | 4 | 17% | 2 | regions 32, what-if-1 33, what-if-2 125 |
| fords | expert | 183 | 14 | 5 | 5% | 6 | regions 10, what-if-1 3, what-if-2 43, none 127 |
| fords | minimal | 173 | 13 | 5 | 2% | 6 | regions 3, what-if-2 2, none 168 |
| lakes | easy | 200 | 0 | 0 | 100% | 0 | basic 200 |
| lakes | medium | 200 | 11 | 4 | 52% | 0 | regions 105, what-if-1 95 |
| lakes | hard | 95 | 15 | 5 | 20% | 5 | regions 19, what-if-1 21, what-if-2 55 |
| lakes | expert | 22 | 15.5 | 5 | 23% | 5.5 | regions 5, what-if-2 11, none 6 |
| lakes | minimal | 6 | 15.5 | 5.5 | 17% | 9 | regions 1, what-if-2 1, none 4 |

Steps per puzzle of each technique after the four basic ones (means; a dot for none at all). *flow* belongs to the basic rung and is not among the steps of the table above.

| variant | tier | flow | junction | inside-outside | corner-audit | cell-patterns | block-patterns | two-ways-in | colour-count | wide-patterns | what-if-1 | what-if-2 | what-if-4 | what-if-deep |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| walls | easy | · | · | · | · | · | · | · | · | · | · | · | · | · |
| walls | medium | · | 2.9 | 0.2 | · | · | 0.6 | 0.2 | 0.5 | · | 0.0 | · | · | · |
| walls | hard | · | 3.1 | 0.1 | · | · | 0.9 | 0.8 | 1.0 | · | 0.4 | · | · | · |
| walls | expert | · | 3.0 | · | · | · | · | 1.0 | 2.0 | · | · | · | · | · |
| posts | easy | · | · | · | · | · | · | · | · | · | · | · | · | · |
| posts | medium | · | 1.4 | 0.3 | · | · | 5.8 | 0.3 | 0.5 | 0.3 | 0.1 | · | · | · |
| posts | hard | · | 1.4 | 0.6 | · | · | 5.4 | 0.3 | 1.0 | 1.3 | 0.9 | 2.3 | · | · |
| posts | expert | · | 1.4 | 0.6 | · | · | 5.1 | 0.3 | 1.3 | 1.3 | 1.1 | 2.8 | 2.3 | · |
| posts | minimal | · | 0.8 | 0.5 | · | · | 4.6 | 0.3 | 1.3 | 1.0 | 1.0 | 2.7 | 4.1 | 2.0 |
| oneway | easy | 11.0 | · | · | · | · | · | · | · | · | · | · | · | · |
| oneway | medium | 6.3 | 4.0 | 0.3 | · | 5.6 | 2.4 | 0.0 | 0.2 | 0.2 | 0.1 | · | · | · |
| oneway | hard | 5.4 | 4.1 | 0.3 | · | 5.4 | 2.9 | 0.1 | 0.4 | 0.6 | 0.2 | 0.2 | · | · |
| oneway | expert | 4.9 | 3.4 | 0.3 | · | 5.5 | 3.1 | 0.1 | 0.4 | 1.3 | 0.5 | 0.5 | 0.7 | · |
| oneway | minimal | 4.2 | 3.2 | 0.3 | · | 4.9 | 2.7 | 0.1 | 0.6 | 1.4 | 0.7 | 0.5 | 0.9 | 0.7 |
| oneway-tutorial | easy | 12.7 | · | · | · | · | · | · | · | · | · | · | · | · |
| fords | easy | · | · | · | · | · | · | · | · | · | · | · | · | · |
| fords | medium | · | 1.4 | 0.1 | · | · | 0.7 | 0.2 | 4.4 | 0.0 | 0.3 | · | · | · |
| fords | hard | · | 1.4 | 0.2 | · | · | 0.8 | 0.2 | 5.2 | 0.2 | 1.3 | 1.5 | · | · |
| fords | expert | · | 1.2 | 0.5 | · | · | 0.8 | 0.2 | 5.3 | 0.2 | 1.5 | 2.8 | 2.0 | · |
| fords | minimal | · | 0.8 | 0.4 | · | · | 0.5 | 0.1 | 3.5 | 0.1 | 0.7 | 1.5 | 2.7 | 1.9 |
| lakes | easy | · | · | · | · | · | · | · | · | · | · | · | · | · |
| lakes | medium | · | 2.7 | 0.3 | · | · | 1.1 | 0.2 | 4.3 | 0.3 | 2.2 | · | · | · |
| lakes | hard | · | 2.8 | 0.5 | · | · | 1.0 | 0.2 | 4.5 | 0.4 | 4.4 | 1.3 | · | · |
| lakes | expert | · | 2.3 | 0.4 | · | · | 1.3 | 0.2 | 4.9 | 0.4 | 3.4 | 2.4 | 0.5 | · |
| lakes | minimal | · | 3.3 | 0.5 | · | · | 0.8 | 0.2 | 3.5 | · | 4.3 | 3.2 | 0.3 | 0.2 |

One-way sides: the share of them that the loop crosses (median), and the puzzles in which it crosses none, so that every one-way side could as well be a wall:

| variant | tier | puzzles | crossed | none crossed |
| --- | ---: | ---: | ---: | ---: |
| oneway | easy | 200 | 9% | 28% |
| oneway | medium | 200 | 53% | 0% |
| oneway | hard | 177 | 56% | 0% |
| oneway | expert | 79 | 58% | 0% |
| oneway | minimal | 59 | 60% | 0% |
| oneway-tutorial | easy | 200 | 15% | 0% |

Time to make one puzzle in milliseconds, all attempts together, whether or not the tier was reached:

| variant | tier | median | 90% | slowest | attempts |
| --- | ---: | ---: | ---: | ---: | ---: |
| walls | easy | 0.3 | 0.4 | 8.7 | 1.00 |
| walls | medium | 2.3 | 4.5 | 12.0 | 1.18 |
| walls | hard | 9.2 | 13.4 | 36.8 | 3.94 |
| walls | expert | 9.3 | 13.3 | 35.0 | 3.99 |
| walls | minimal | 5.7 | 7.3 | 14.6 | 4.00 |
| posts | easy | 1.1 | 1.2 | 5.2 | 1.00 |
| posts | medium | 5.8 | 11.0 | 25.0 | 1.00 |
| posts | hard | 9.5 | 20.9 | 45.7 | 1.40 |
| posts | expert | 15.2 | 27.5 | 81.2 | 2.08 |
| posts | minimal | 20.2 | 34.7 | 93.3 | 2.92 |
| oneway | easy | 1.5 | 1.7 | 5.8 | 1.00 |
| oneway | medium | 10.0 | 17.4 | 60.8 | 1.00 |
| oneway | hard | 14.4 | 33.5 | 158.7 | 1.96 |
| oneway | expert | 27.7 | 43.4 | 119.6 | 3.25 |
| oneway | minimal | 19.9 | 36.5 | 125.8 | 3.35 |
| oneway-tutorial | easy | 2.5 | 2.9 | 11.3 | 1.00 |
| fords | easy | 0.6 | 0.7 | 8.8 | 1.00 |
| fords | medium | 3.8 | 7.8 | 16.5 | 1.08 |
| fords | hard | 8.5 | 17.7 | 48.6 | 1.71 |
| fords | expert | 10.1 | 19.3 | 44.1 | 1.72 |
| fords | minimal | 6.8 | 13.4 | 32.2 | 2.03 |
| lakes | easy | 0.9 | 1.1 | 10.0 | 1.00 |
| lakes | medium | 3.2 | 5.2 | 14.6 | 1.00 |
| lakes | hard | 10.9 | 16.5 | 31.3 | 3.04 |
| lakes | expert | 12.2 | 17.0 | 41.8 | 3.81 |
| lakes | minimal | 11.7 | 16.9 | 29.5 | 3.95 |

## 8×8, 2 blocked cells

200 boards, 5200 puzzles; 0 of them without a unique solution.

Share of the boards that give a puzzle of exactly the wanted tier, and of the boards that give all of easy, medium and hard:

| variant | easy | medium | hard | expert | minimal | easy to hard |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| walls | 100% | 98% | 2% | 0% | 0% | 2% |
| posts | 100% | 100% | 91% | 66% | 27% | 91% |
| oneway | 100% | 100% | 46% | 10% | 7% | 46% |
| oneway-tutorial | 100% | – | – | – | – | – |
| fords | 100% | 100% | 85% | 82% | 56% | 85% |
| lakes | 100% | 100% | 25% | 2% | 0% | 25% |

The puzzles of exactly the wanted tier (medians). *giveaways*: clues other than walls and arrows that settle a side all by themselves. *first pass*: share of the undecided sides that the first propagation settles, with the rules of the easy tier and with all rules. *what-ifs*: single assumptions that have to be refuted after that, with all rules; *deep* ones need more than one round. *depth*: the puzzles by the deepest what-if they need.

| variant | tier | puzzles | clues | of which | giveaways | first pass (easy rules) | first pass (all rules) | what-ifs | deep | depth |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| walls | easy | 200 | 12 | 12 walls | 0 | 100% | 100% | 0 | 0 | P 200 |
| walls | medium | 195 | 11 | 11 walls | 0 | 57% | 60% | 1 | 0 | P 33, D1 162 |
| walls | hard | 5 | 13 | 13 walls | 0 | 46% | 46% | 5 | 2 | D2 5 |
| posts | easy | 200 | 13 | 13 numbers | 1.5 | 100% | 100% | 0 | 0 | P 200 |
| posts | medium | 200 | 10 | 10 numbers | 1 | 19% | 19% | 9 | 0 | P 1, D1 199 |
| posts | hard | 182 | 10 | 10 numbers | 1 | 18% | 18% | 14 | 2.5 | D2 182 |
| posts | expert | 132 | 11 | 11 numbers | 0 | 16% | 16% | 17.5 | 7 | D4 132 |
| posts | minimal | 54 | 11 | 11 numbers | 0 | 14% | 14% | 17 | 9 | DINF 47, XX 7 |
| oneway | easy | 200 | 13 | 5 walls, 1 one-way crossed, 7 one-way uncrossed | 1 | 100% | 100% | 0 | 0 | P 200 |
| oneway | medium | 200 | 13 | 2 walls, 6 one-way crossed, 5 one-way uncrossed | 0 | 23% | 23% | 13 | 0 | D1 200 |
| oneway | hard | 92 | 14 | 1 walls, 7 one-way crossed, 5 one-way uncrossed | 0 | 19% | 19% | 17 | 2 | D2 92 |
| oneway | expert | 21 | 14 | 2 walls, 7 one-way crossed, 5 one-way uncrossed | 0 | 17% | 17% | 17 | 2 | D4 21 |
| oneway | minimal | 14 | 14.5 | 1 walls, 7.5 one-way crossed, 4.5 one-way uncrossed | 0.5 | 19% | 20% | 14.5 | 3 | DINF 9, XX 5 |
| oneway-tutorial | easy | 200 | 14 | 3 walls, 2 one-way crossed, 8 one-way uncrossed, 1 arrows | 1 | 100% | 100% | 0 | 0 | P 200 |
| fords | easy | 200 | 10 | 2 walls, 8 line counts | 1 | 100% | 100% | 0 | 0 | P 200 |
| fords | medium | 200 | 10 | 1 walls, 8 line counts | 1 | 38% | 38% | 8 | 0 | D1 200 |
| fords | hard | 170 | 10 | 1 walls, 8.5 line counts | 1 | 31% | 31% | 15 | 2 | D2 170 |
| fords | expert | 163 | 10 | 1 walls, 9 line counts | 1 | 31% | 31% | 17 | 6 | D4 163 |
| fords | minimal | 113 | 10 | 1 walls, 9 line counts | 1 | 23% | 23% | 17 | 7 | DINF 76, XX 37 |
| lakes | easy | 200 | 9 | 4 walls, 4 lakes, 30 lake cells | 0 | 100% | 100% | 0 | 0 | P 200 |
| lakes | medium | 200 | 5 | 1 walls, 4 lakes, 30 lake cells | 0 | 18% | 18% | 13 | 0 | D1 200 |
| lakes | hard | 50 | 5 | 1 walls, 4 lakes, 30 lake cells | 0 | 15% | 15% | 18 | 2 | D2 50 |
| lakes | expert | 5 | 5 | 1 walls, 4 lakes, 29 lake cells | 0 | 12% | 12% | 23 | 7 | D4 5 |

The same puzzles in named techniques, always taking the cheapest technique that has a step. *steps* and *techniques*: the steps above the basic rung and the different techniques among them (medians). *no what-if*: the puzzles solved without one. *lowest rung*: the puzzles by the lowest rung of the ladder that solves them.

| variant | tier | puzzles | steps | techniques | no what-if | what-if steps | lowest rung |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| walls | easy | 200 | 0 | 0 | 100% | 0 | basic 200 |
| walls | medium | 195 | 3 | 2 | 99% | 0 | local 141, regions 53, what-if-1 1 |
| walls | hard | 5 | 7 | 3 | 100% | 0 | regions 5 |
| posts | easy | 200 | 0 | 0 | 100% | 0 | basic 200 |
| posts | medium | 200 | 8 | 3 | 94% | 0 | local 105, regions 82, what-if-1 13 |
| posts | hard | 182 | 11 | 5 | 14% | 2 | local 1, regions 25, what-if-1 35, what-if-2 121 |
| posts | expert | 132 | 15 | 6 | 1% | 6 | regions 1, what-if-1 1, what-if-2 27, none 103 |
| posts | minimal | 54 | 16.5 | 6 | 0% | 9 | none 54 |
| oneway | easy | 200 | 0 | 0 | 100% | 0 | basic 200 |
| oneway | medium | 200 | 10 | 3 | 96% | 0 | local 159, regions 32, what-if-1 9 |
| oneway | hard | 92 | 12 | 4 | 86% | 0 | local 42, regions 37, what-if-1 6, what-if-2 7 |
| oneway | expert | 21 | 14 | 5 | 48% | 1 | local 3, regions 7, what-if-1 1, what-if-2 1, none 9 |
| oneway | minimal | 14 | 13.5 | 5 | 21% | 3 | regions 3, what-if-1 1, what-if-2 1, none 9 |
| oneway-tutorial | easy | 200 | 0 | 0 | 100% | 0 | basic 200 |
| fords | easy | 200 | 0 | 0 | 100% | 0 | basic 200 |
| fords | medium | 200 | 6 | 2 | 82% | 0 | local 16, regions 148, what-if-1 36 |
| fords | hard | 170 | 10 | 4 | 13% | 2 | regions 22, what-if-1 50, what-if-2 98 |
| fords | expert | 163 | 13 | 5 | 1% | 5 | regions 1, what-if-1 7, what-if-2 55, none 100 |
| fords | minimal | 113 | 16 | 6 | 0% | 7 | what-if-2 4, none 109 |
| lakes | easy | 200 | 0 | 0 | 100% | 0 | basic 200 |
| lakes | medium | 200 | 8 | 3 | 62% | 0 | local 5, regions 120, what-if-1 75 |
| lakes | hard | 50 | 14 | 5 | 16% | 5.5 | regions 8, what-if-1 10, what-if-2 32 |
| lakes | expert | 5 | 13 | 6 | 20% | 6 | regions 1, what-if-2 4 |

Steps per puzzle of each technique after the four basic ones (means; a dot for none at all). *flow* belongs to the basic rung and is not among the steps of the table above.

| variant | tier | flow | junction | inside-outside | corner-audit | cell-patterns | block-patterns | two-ways-in | colour-count | wide-patterns | what-if-1 | what-if-2 | what-if-4 | what-if-deep |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| walls | easy | · | · | · | · | · | · | · | · | · | · | · | · | · |
| walls | medium | · | 2.4 | 0.2 | · | · | 0.5 | 0.2 | 0.3 | · | 0.0 | · | · | · |
| walls | hard | · | 2.4 | 0.2 | · | · | · | 1.0 | 1.8 | · | · | · | · | · |
| posts | easy | · | · | · | · | · | · | · | · | · | · | · | · | · |
| posts | medium | · | 1.5 | 0.4 | · | · | 4.9 | 0.2 | 0.2 | 0.2 | 0.1 | · | · | · |
| posts | hard | · | 1.4 | 0.6 | · | · | 4.5 | 0.3 | 0.9 | 1.4 | 1.1 | 1.6 | · | · |
| posts | expert | · | 1.3 | 0.5 | · | · | 4.2 | 0.2 | 1.0 | 1.3 | 1.4 | 2.9 | 2.3 | · |
| posts | minimal | · | 1.1 | 0.7 | · | · | 3.7 | 0.2 | 0.9 | 1.0 | 1.1 | 2.2 | 4.0 | 1.2 |
| oneway | easy | 8.5 | · | · | · | · | · | · | · | · | · | · | · | · |
| oneway | medium | 5.2 | 3.7 | 0.4 | · | 3.9 | 1.5 | 0.1 | 0.1 | 0.1 | 0.1 | · | · | · |
| oneway | hard | 3.8 | 3.8 | 0.3 | · | 4.1 | 2.5 | 0.1 | 0.5 | 0.5 | 0.1 | 0.1 | · | · |
| oneway | expert | 3.6 | 3.1 | 0.5 | · | 3.9 | 2.7 | 0.1 | 0.3 | 1.3 | 0.4 | 0.8 | 0.5 | · |
| oneway | minimal | 3.4 | 2.9 | 0.4 | · | 4.1 | 1.6 | 0.1 | 0.1 | 1.2 | 0.7 | 0.1 | 1.4 | 0.4 |
| oneway-tutorial | easy | 9.5 | · | · | · | · | · | · | · | · | · | · | · | · |
| fords | easy | · | · | · | · | · | · | · | · | · | · | · | · | · |
| fords | medium | · | 1.2 | 0.1 | · | · | 0.6 | 0.1 | 3.7 | 0.0 | 0.2 | · | · | · |
| fords | hard | · | 1.3 | 0.3 | · | · | 0.7 | 0.2 | 5.1 | 0.1 | 1.5 | 1.2 | · | · |
| fords | expert | · | 1.2 | 0.6 | · | · | 0.6 | 0.2 | 4.8 | 0.1 | 1.5 | 2.3 | 1.7 | · |
| fords | minimal | · | 1.1 | 0.6 | · | · | 0.5 | 0.1 | 4.7 | 0.1 | 1.0 | 2.1 | 3.2 | 1.4 |
| lakes | easy | · | · | · | · | · | · | · | · | · | · | · | · | · |
| lakes | medium | · | 2.2 | 0.3 | · | · | 0.9 | 0.1 | 3.1 | 0.2 | 1.6 | · | · | · |
| lakes | hard | · | 2.2 | 0.6 | · | · | 0.9 | 0.1 | 3.6 | 0.3 | 4.4 | 1.4 | · | · |
| lakes | expert | · | 2.0 | 0.4 | · | · | 1.2 | 0.2 | 2.6 | 0.4 | 3.6 | 2.8 | · | · |

One-way sides: the share of them that the loop crosses (median), and the puzzles in which it crosses none, so that every one-way side could as well be a wall:

| variant | tier | puzzles | crossed | none crossed |
| --- | ---: | ---: | ---: | ---: |
| oneway | easy | 200 | 10% | 40% |
| oneway | medium | 200 | 54% | 0% |
| oneway | hard | 92 | 58% | 0% |
| oneway | expert | 21 | 60% | 0% |
| oneway | minimal | 14 | 62% | 0% |
| oneway-tutorial | easy | 200 | 20% | 0% |

Time to make one puzzle in milliseconds, all attempts together, whether or not the tier was reached:

| variant | tier | median | 90% | slowest | attempts |
| --- | ---: | ---: | ---: | ---: | ---: |
| walls | easy | 0.3 | 0.4 | 4.3 | 1.00 |
| walls | medium | 1.6 | 4.5 | 9.8 | 1.42 |
| walls | hard | 6.3 | 8.4 | 17.1 | 3.98 |
| walls | expert | 6.4 | 9.1 | 19.4 | 4.00 |
| walls | minimal | 4.8 | 6.8 | 13.0 | 4.00 |
| posts | easy | 0.9 | 1.1 | 4.9 | 1.00 |
| posts | medium | 4.1 | 7.3 | 15.4 | 1.00 |
| posts | hard | 8.8 | 15.5 | 35.0 | 1.87 |
| posts | expert | 13.7 | 23.1 | 46.3 | 2.70 |
| posts | minimal | 15.4 | 24.7 | 54.7 | 3.55 |
| oneway | easy | 1.3 | 1.5 | 6.7 | 1.00 |
| oneway | medium | 5.4 | 9.9 | 21.4 | 1.00 |
| oneway | hard | 15.6 | 24.7 | 53.6 | 3.02 |
| oneway | expert | 18.8 | 31.9 | 72.3 | 3.87 |
| oneway | minimal | 15.5 | 26.7 | 68.0 | 3.88 |
| oneway-tutorial | easy | 2.3 | 2.6 | 14.3 | 1.00 |
| fords | easy | 0.5 | 0.6 | 4.6 | 1.00 |
| fords | medium | 3.3 | 6.8 | 16.2 | 1.11 |
| fords | hard | 7.7 | 15.1 | 43.7 | 1.97 |
| fords | expert | 8.8 | 17.1 | 47.5 | 2.14 |
| fords | minimal | 8.0 | 12.0 | 37.9 | 2.78 |
| lakes | easy | 0.8 | 0.9 | 4.9 | 1.00 |
| lakes | medium | 2.3 | 3.4 | 11.5 | 1.00 |
| lakes | hard | 9.0 | 13.8 | 45.6 | 3.56 |
| lakes | expert | 9.3 | 13.8 | 24.9 | 3.98 |
| lakes | minimal | 9.4 | 11.8 | 24.0 | 4.00 |

## 10×10

100 boards, 2600 puzzles; 0 of them without a unique solution.

Share of the boards that give a puzzle of exactly the wanted tier, and of the boards that give all of easy, medium and hard:

| variant | easy | medium | hard | expert | minimal | easy to hard |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| walls | 100% | 100% | 18% | 12% | 3% | 18% |
| posts | 100% | 100% | 100% | 96% | 80% | 100% |
| oneway | 100% | 100% | 99% | 67% | 66% | 99% |
| oneway-tutorial | 100% | – | – | – | – | – |
| fords | 100% | 100% | 100% | 100% | 100% | 100% |
| lakes | 100% | 100% | 63% | 12% | 7% | 63% |

The puzzles of exactly the wanted tier (medians). *giveaways*: clues other than walls and arrows that settle a side all by themselves. *first pass*: share of the undecided sides that the first propagation settles, with the rules of the easy tier and with all rules. *what-ifs*: single assumptions that have to be refuted after that, with all rules; *deep* ones need more than one round. *depth*: the puzzles by the deepest what-if they need.

| variant | tier | puzzles | clues | of which | giveaways | first pass (easy rules) | first pass (all rules) | what-ifs | deep | depth |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| walls | easy | 100 | 28 | 28 walls | 0 | 100% | 100% | 0 | 0 | P 100 |
| walls | medium | 100 | 26 | 26 walls | 0 | 44% | 44% | 5 | 0 | P 5, D1 95 |
| walls | hard | 18 | 27 | 27 walls | 0 | 41% | 42% | 12 | 2 | D2 18 |
| walls | expert | 12 | 26 | 26 walls | 0 | 38% | 38% | 15 | 5 | D4 12 |
| walls | minimal | 3 | 26 | 26 walls | 0 | 44% | 44% | 8 | 3 | XX 3 |
| posts | easy | 100 | 28 | 28 numbers | 1 | 100% | 100% | 0 | 0 | P 100 |
| posts | medium | 100 | 21 | 21 numbers | 1 | 8% | 8% | 20 | 0 | D1 100 |
| posts | hard | 100 | 22 | 22 numbers | 1 | 8% | 8% | 28.5 | 7 | D2 100 |
| posts | expert | 96 | 22 | 22 numbers | 0 | 4% | 4% | 32 | 13 | D4 96 |
| posts | minimal | 80 | 21 | 21 numbers | 0.5 | 6% | 6% | 31 | 14 | DINF 59, XX 21 |
| oneway | easy | 100 | 30 | 12 walls, 2 one-way crossed, 16 one-way uncrossed | 1 | 100% | 100% | 0 | 0 | P 100 |
| oneway | medium | 100 | 35 | 4 walls, 15 one-way crossed, 15 one-way uncrossed | 0 | 12% | 12% | 31 | 0 | D1 100 |
| oneway | hard | 99 | 34 | 4 walls, 15 one-way crossed, 15 one-way uncrossed | 0 | 13% | 13% | 31 | 3 | D2 99 |
| oneway | expert | 67 | 34 | 4 walls, 15 one-way crossed, 14 one-way uncrossed | 0 | 12% | 12% | 33 | 6 | D4 67 |
| oneway | minimal | 66 | 34.5 | 4 walls, 16 one-way crossed, 14 one-way uncrossed | 0 | 10% | 10% | 21 | 5 | DINF 16, XX 50 |
| oneway-tutorial | easy | 100 | 31 | 4 walls, 2 one-way crossed, 20 one-way uncrossed, 4 arrows | 0 | 100% | 100% | 0 | 0 | P 100 |
| fords | easy | 100 | 23 | 11 walls, 12 line counts | 1 | 100% | 100% | 0 | 0 | P 100 |
| fords | medium | 100 | 21 | 9 walls, 13 line counts | 0.5 | 24% | 24% | 20 | 0 | D1 100 |
| fords | hard | 100 | 22 | 9 walls, 13 line counts | 0 | 21% | 21% | 28.5 | 4.5 | D2 100 |
| fords | expert | 100 | 22 | 8 walls, 14 line counts | 0 | 17% | 17% | 34 | 13 | D4 100 |
| fords | minimal | 100 | 20 | 7 walls, 14 line counts | 0 | 16% | 16% | 10 | 4 | DINF 19, XX 81 |
| lakes | easy | 100 | 19 | 10 walls, 8 lakes, 57.5 lake cells | 0 | 100% | 100% | 0 | 0 | P 100 |
| lakes | medium | 100 | 10 | 2 walls, 8 lakes, 58.5 lake cells | 0 | 5% | 5% | 34 | 0 | D1 100 |
| lakes | hard | 63 | 10 | 2 walls, 8 lakes, 58 lake cells | 0 | 5% | 5% | 40 | 3 | D2 63 |
| lakes | expert | 12 | 11 | 2.5 walls, 8.5 lakes, 59.5 lake cells | 0 | 5% | 5% | 43 | 8.5 | D4 12 |
| lakes | minimal | 7 | 10 | 2 walls, 8 lakes, 55 lake cells | 0 | 4% | 4% | 29 | 4 | XX 7 |

The same puzzles in named techniques, always taking the cheapest technique that has a step. *steps* and *techniques*: the steps above the basic rung and the different techniques among them (medians). *no what-if*: the puzzles solved without one. *lowest rung*: the puzzles by the lowest rung of the ladder that solves them.

| variant | tier | puzzles | steps | techniques | no what-if | what-if steps | lowest rung |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| walls | easy | 100 | 0 | 0 | 100% | 0 | basic 100 |
| walls | medium | 100 | 8 | 3 | 92% | 0 | local 45, regions 47, what-if-1 8 |
| walls | hard | 18 | 10 | 4 | 61% | 0 | regions 11, what-if-1 7 |
| walls | expert | 12 | 13 | 4 | 58% | 0 | regions 7, what-if-1 2, what-if-2 3 |
| walls | minimal | 3 | 8 | 3 | 67% | 0 | regions 2, none 1 |
| posts | easy | 100 | 0 | 0 | 100% | 0 | basic 100 |
| posts | medium | 100 | 15 | 4 | 91% | 0 | local 29, regions 62, what-if-1 9 |
| posts | hard | 100 | 22 | 6 | 4% | 5 | regions 4, what-if-1 5, what-if-2 91 |
| posts | expert | 96 | 26 | 7 | 0% | 11 | what-if-2 17, none 79 |
| posts | minimal | 80 | 25 | 8 | 0% | 11 | what-if-2 1, none 79 |
| oneway | easy | 100 | 0 | 0 | 100% | 0 | basic 100 |
| oneway | medium | 100 | 23 | 4 | 89% | 0 | local 53, regions 36, what-if-1 11 |
| oneway | hard | 99 | 24 | 5 | 75% | 0 | local 26, regions 48, what-if-1 10, what-if-2 15 |
| oneway | expert | 67 | 26 | 6 | 30% | 2 | local 1, regions 19, what-if-1 8, what-if-2 12, none 27 |
| oneway | minimal | 66 | 26 | 6 | 11% | 3 | regions 7, what-if-1 4, what-if-2 6, none 49 |
| oneway-tutorial | easy | 100 | 0 | 0 | 100% | 0 | basic 100 |
| fords | easy | 100 | 0 | 0 | 100% | 0 | basic 100 |
| fords | medium | 100 | 12 | 4 | 61% | 0 | regions 61, what-if-1 39 |
| fords | hard | 100 | 17.5 | 5 | 15% | 4 | regions 15, what-if-1 12, what-if-2 73 |
| fords | expert | 100 | 23 | 6 | 2% | 10 | regions 2, what-if-1 3, what-if-2 15, none 80 |
| fords | minimal | 100 | 9 | 4 | 2% | 4 | regions 2, none 98 |
| lakes | easy | 100 | 0 | 0 | 100% | 0 | basic 100 |
| lakes | medium | 100 | 20 | 5 | 29% | 4 | regions 29, what-if-1 71 |
| lakes | hard | 63 | 26 | 6 | 11% | 9 | regions 7, what-if-1 11, what-if-2 45 |
| lakes | expert | 12 | 26.5 | 6 | 17% | 8.5 | regions 2, what-if-1 2, what-if-2 3, none 5 |
| lakes | minimal | 7 | 25 | 7 | 0% | 14 | what-if-1 1, what-if-2 1, none 5 |

Steps per puzzle of each technique after the four basic ones (means; a dot for none at all). *flow* belongs to the basic rung and is not among the steps of the table above.

| variant | tier | flow | junction | inside-outside | corner-audit | cell-patterns | block-patterns | two-ways-in | colour-count | wide-patterns | what-if-1 | what-if-2 | what-if-4 | what-if-deep |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| walls | easy | · | · | · | · | · | · | · | · | · | · | · | · | · |
| walls | medium | · | 4.8 | 0.5 | · | · | 1.1 | 0.3 | 1.0 | · | 0.1 | · | · | · |
| walls | hard | · | 5.4 | 0.4 | · | · | 1.0 | 0.7 | 3.0 | 0.1 | 1.1 | · | · | · |
| walls | expert | · | 5.0 | 0.5 | · | · | 0.6 | 0.7 | 4.3 | 0.1 | 1.1 | 0.6 | · | · |
| walls | minimal | · | 3.3 | · | · | · | · | 0.7 | 1.0 | · | 0.7 | · | 1.0 | 0.3 |
| posts | easy | · | · | · | · | · | · | · | · | · | · | · | · | · |
| posts | medium | · | 2.3 | 0.8 | · | · | 10.2 | 0.4 | 0.7 | 0.6 | 0.1 | · | · | · |
| posts | hard | · | 2.2 | 1.0 | · | · | 9.9 | 0.5 | 1.5 | 2.1 | 1.5 | 4.2 | · | · |
| posts | expert | · | 2.1 | 1.1 | · | · | 8.9 | 0.5 | 1.8 | 2.2 | 1.7 | 4.9 | 4.1 | · |
| posts | minimal | · | 1.6 | 0.8 | · | · | 7.4 | 0.3 | 1.3 | 1.8 | 1.4 | 3.4 | 4.9 | 2.5 |
| oneway | easy | 19.6 | · | · | · | · | · | · | · | · | · | · | · | · |
| oneway | medium | 9.8 | 5.7 | 0.9 | · | 10.4 | 5.2 | 0.0 | 0.4 | 0.6 | 0.2 | · | · | · |
| oneway | hard | 9.1 | 5.6 | 0.7 | · | 9.9 | 5.6 | 0.1 | 0.4 | 1.1 | 0.3 | 0.2 | · | · |
| oneway | expert | 7.9 | 5.4 | 0.5 | · | 8.9 | 5.7 | 0.2 | 0.8 | 2.3 | 0.8 | 0.8 | 0.8 | · |
| oneway | minimal | 6.5 | 4.8 | 0.6 | · | 7.6 | 4.9 | 0.2 | 0.6 | 1.9 | 0.8 | 0.8 | 1.0 | 0.7 |
| oneway-tutorial | easy | 24.3 | · | · | · | · | · | · | · | · | · | · | · | · |
| fords | easy | · | · | · | · | · | · | · | · | · | · | · | · | · |
| fords | medium | · | 2.1 | 0.4 | · | · | 1.3 | 0.3 | 7.6 | 0.1 | 0.6 | · | · | · |
| fords | hard | · | 2.3 | 0.8 | · | · | 1.1 | 0.3 | 8.5 | 0.2 | 2.0 | 2.4 | · | · |
| fords | expert | · | 1.9 | 0.9 | · | · | 1.3 | 0.2 | 8.2 | 0.4 | 1.9 | 4.9 | 3.4 | · |
| fords | minimal | · | 0.9 | 0.5 | · | · | 0.8 | 0.1 | 3.5 | 0.1 | 0.9 | 1.6 | 2.3 | 1.9 |
| lakes | easy | · | · | · | · | · | · | · | · | · | · | · | · | · |
| lakes | medium | · | 4.3 | 0.7 | · | · | 1.9 | 0.2 | 7.2 | 0.7 | 4.9 | · | · | · |
| lakes | hard | · | 4.7 | 0.9 | · | · | 1.6 | 0.3 | 8.0 | 0.3 | 8.2 | 1.8 | · | · |
| lakes | expert | · | 4.8 | 0.8 | · | · | 1.4 | 0.2 | 8.9 | 0.6 | 5.3 | 3.0 | 1.1 | · |
| lakes | minimal | · | 3.7 | 0.7 | · | · | 1.4 | 0.4 | 6.3 | 0.3 | 6.6 | 4.9 | 1.7 | 0.1 |

One-way sides: the share of them that the loop crosses (median), and the puzzles in which it crosses none, so that every one-way side could as well be a wall:

| variant | tier | puzzles | crossed | none crossed |
| --- | ---: | ---: | ---: | ---: |
| oneway | easy | 100 | 11% | 9% |
| oneway | medium | 100 | 50% | 0% |
| oneway | hard | 99 | 51% | 0% |
| oneway | expert | 67 | 52% | 0% |
| oneway | minimal | 66 | 52% | 0% |
| oneway-tutorial | easy | 100 | 9% | 0% |

Time to make one puzzle in milliseconds, all attempts together, whether or not the tier was reached:

| variant | tier | median | 90% | slowest | attempts |
| --- | ---: | ---: | ---: | ---: | ---: |
| walls | easy | 0.8 | 1.0 | 1.7 | 1.00 |
| walls | medium | 5.6 | 8.2 | 20.3 | 1.01 |
| walls | hard | 23.7 | 30.7 | 37.2 | 3.73 |
| walls | expert | 25.7 | 31.5 | 35.0 | 3.87 |
| walls | minimal | 16.0 | 19.3 | 33.4 | 3.96 |
| posts | easy | 2.8 | 3.2 | 11.5 | 1.00 |
| posts | medium | 17.9 | 27.4 | 48.9 | 1.00 |
| posts | hard | 26.3 | 41.6 | 60.8 | 1.09 |
| posts | expert | 32.3 | 69.6 | 101.5 | 1.49 |
| posts | minimal | 68.8 | 135.9 | 180.6 | 2.46 |
| oneway | easy | 4.2 | 4.8 | 7.0 | 1.00 |
| oneway | medium | 36.3 | 51.9 | 71.1 | 1.00 |
| oneway | hard | 32.2 | 63.4 | 133.0 | 1.36 |
| oneway | expert | 77.5 | 108.5 | 154.9 | 2.65 |
| oneway | minimal | 76.5 | 171.5 | 228.8 | 2.60 |
| oneway-tutorial | easy | 6.3 | 7.0 | 14.4 | 1.00 |
| fords | easy | 1.3 | 1.5 | 4.7 | 1.00 |
| fords | medium | 15.5 | 25.2 | 37.3 | 1.00 |
| fords | hard | 23.0 | 38.2 | 49.2 | 1.14 |
| fords | expert | 28.6 | 47.4 | 65.1 | 1.11 |
| fords | minimal | 21.5 | 81.6 | 552.8 | 1.13 |
| lakes | easy | 2.5 | 2.9 | 5.7 | 1.00 |
| lakes | medium | 9.9 | 12.5 | 18.5 | 1.00 |
| lakes | hard | 29.9 | 43.8 | 145.5 | 2.85 |
| lakes | expert | 35.0 | 44.4 | 67.8 | 3.78 |
| lakes | minimal | 34.4 | 42.3 | 64.6 | 3.93 |

## 10×10, 2 blocked cells

100 boards, 2600 puzzles; 0 of them without a unique solution.

Share of the boards that give a puzzle of exactly the wanted tier, and of the boards that give all of easy, medium and hard:

| variant | easy | medium | hard | expert | minimal | easy to hard |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| walls | 100% | 100% | 12% | 5% | 1% | 12% |
| posts | 100% | 100% | 98% | 93% | 64% | 98% |
| oneway | 100% | 100% | 92% | 48% | 43% | 92% |
| oneway-tutorial | 100% | – | – | – | – | – |
| fords | 100% | 100% | 100% | 100% | 100% | 100% |
| lakes | 100% | 100% | 58% | 14% | 2% | 58% |

The puzzles of exactly the wanted tier (medians). *giveaways*: clues other than walls and arrows that settle a side all by themselves. *first pass*: share of the undecided sides that the first propagation settles, with the rules of the easy tier and with all rules. *what-ifs*: single assumptions that have to be refuted after that, with all rules; *deep* ones need more than one round. *depth*: the puzzles by the deepest what-if they need.

| variant | tier | puzzles | clues | of which | giveaways | first pass (easy rules) | first pass (all rules) | what-ifs | deep | depth |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| walls | easy | 100 | 23 | 23 walls | 0 | 100% | 100% | 0 | 0 | P 100 |
| walls | medium | 100 | 21 | 21 walls | 0 | 47% | 50% | 3 | 0 | P 9, D1 91 |
| walls | hard | 12 | 21 | 21 walls | 0 | 39% | 41% | 12 | 1 | D2 12 |
| walls | expert | 5 | 21 | 21 walls | 0 | 44% | 44% | 13 | 6 | D4 5 |
| walls | minimal | 1 | 21 | 21 walls | 0 | 44% | 57% | 9 | 2 | XX 1 |
| posts | easy | 100 | 24.5 | 24 numbers | 1 | 100% | 100% | 0 | 0 | P 100 |
| posts | medium | 100 | 18 | 18 numbers | 1 | 10% | 10% | 20 | 0 | D1 100 |
| posts | hard | 98 | 18 | 18 numbers | 1 | 10% | 10% | 26 | 5 | D2 98 |
| posts | expert | 93 | 19 | 19 numbers | 0 | 8% | 8% | 30 | 10 | D4 93 |
| posts | minimal | 64 | 19 | 19 numbers | 0 | 9% | 9% | 29 | 13 | DINF 45, XX 19 |
| oneway | easy | 100 | 26 | 10 walls, 2 one-way crossed, 14 one-way uncrossed | 1 | 100% | 100% | 0 | 0 | P 100 |
| oneway | medium | 100 | 27 | 3 walls, 12 one-way crossed, 11.5 one-way uncrossed | 0 | 15% | 15% | 25 | 0 | D1 100 |
| oneway | hard | 92 | 27 | 3 walls, 12 one-way crossed, 11.5 one-way uncrossed | 0 | 15% | 15% | 29 | 2 | D2 92 |
| oneway | expert | 48 | 27.5 | 3 walls, 12 one-way crossed, 12.5 one-way uncrossed | 0 | 14% | 14% | 29 | 6 | D4 48 |
| oneway | minimal | 43 | 26 | 3 walls, 12 one-way crossed, 10 one-way uncrossed | 0 | 13% | 13% | 21 | 4 | DINF 15, XX 28 |
| oneway-tutorial | easy | 100 | 27.5 | 4 walls, 2 one-way crossed, 17 one-way uncrossed, 3 arrows | 1 | 100% | 100% | 0 | 0 | P 100 |
| fords | easy | 100 | 20 | 8 walls, 12 line counts | 0.5 | 100% | 100% | 0 | 0 | P 100 |
| fords | medium | 100 | 18 | 6 walls, 12 line counts | 0 | 24% | 24% | 18 | 0 | D1 100 |
| fords | hard | 100 | 18 | 6 walls, 13 line counts | 0 | 21% | 21% | 25 | 3 | D2 100 |
| fords | expert | 100 | 19 | 5 walls, 13 line counts | 0 | 19% | 19% | 32 | 11 | D4 100 |
| fords | minimal | 100 | 17 | 4 walls, 13 line counts | 0 | 17% | 17% | 12 | 5 | DINF 24, XX 76 |
| lakes | easy | 100 | 16 | 8 walls, 8 lakes, 53.5 lake cells | 0 | 100% | 100% | 0 | 0 | P 100 |
| lakes | medium | 100 | 10 | 2 walls, 7 lakes, 52 lake cells | 0 | 8% | 8% | 27.5 | 0 | D1 100 |
| lakes | hard | 58 | 9 | 1 walls, 8 lakes, 53 lake cells | 0 | 9% | 9% | 36 | 2.5 | D2 58 |
| lakes | expert | 14 | 9 | 1.5 walls, 8 lakes, 54 lake cells | 0 | 9% | 9% | 38 | 6 | D4 14 |
| lakes | minimal | 2 | 9 | 2 walls, 7 lakes, 49.5 lake cells | 0.5 | 11% | 11% | 33.5 | 5.5 | DINF 1, XX 1 |

The same puzzles in named techniques, always taking the cheapest technique that has a step. *steps* and *techniques*: the steps above the basic rung and the different techniques among them (medians). *no what-if*: the puzzles solved without one. *lowest rung*: the puzzles by the lowest rung of the ladder that solves them.

| variant | tier | puzzles | steps | techniques | no what-if | what-if steps | lowest rung |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| walls | easy | 100 | 0 | 0 | 100% | 0 | basic 100 |
| walls | medium | 100 | 6 | 2 | 100% | 0 | local 60, regions 40 |
| walls | hard | 12 | 9 | 3 | 83% | 0 | local 1, regions 9, what-if-1 2 |
| walls | expert | 5 | 14 | 5 | 20% | 2 | regions 1, what-if-1 1, what-if-2 1, none 2 |
| walls | minimal | 1 | 8 | 3 | 100% | 0 | regions 1 |
| posts | easy | 100 | 0 | 0 | 100% | 0 | basic 100 |
| posts | medium | 100 | 15 | 4 | 78% | 0 | local 28, regions 50, what-if-1 22 |
| posts | hard | 98 | 21 | 6 | 9% | 4 | regions 9, what-if-1 9, what-if-2 80 |
| posts | expert | 93 | 25 | 7 | 2% | 8 | regions 2, what-if-2 9, none 82 |
| posts | minimal | 64 | 26 | 7.5 | 0% | 11 | what-if-2 1, none 63 |
| oneway | easy | 100 | 0 | 0 | 100% | 0 | basic 100 |
| oneway | medium | 100 | 20 | 4 | 88% | 0 | local 54, regions 34, what-if-1 12 |
| oneway | hard | 92 | 22 | 5 | 72% | 0 | local 19, regions 47, what-if-1 15, what-if-2 11 |
| oneway | expert | 48 | 23 | 6 | 42% | 1 | local 4, regions 16, what-if-1 4, what-if-2 9, none 15 |
| oneway | minimal | 43 | 22 | 7 | 19% | 3 | regions 8, what-if-1 2, what-if-2 5, none 28 |
| oneway-tutorial | easy | 100 | 0 | 0 | 100% | 0 | basic 100 |
| fords | easy | 100 | 0 | 0 | 100% | 0 | basic 100 |
| fords | medium | 100 | 11 | 4 | 70% | 0 | regions 70, what-if-1 30 |
| fords | hard | 100 | 15 | 5 | 17% | 2 | regions 17, what-if-1 29, what-if-2 54 |
| fords | expert | 100 | 20 | 6 | 3% | 8 | regions 3, what-if-1 1, what-if-2 23, none 73 |
| fords | minimal | 100 | 12 | 5.5 | 1% | 6 | regions 1, what-if-1 1, what-if-2 2, none 96 |
| lakes | easy | 100 | 0 | 0 | 100% | 0 | basic 100 |
| lakes | medium | 100 | 16 | 4 | 43% | 2 | regions 43, what-if-1 57 |
| lakes | hard | 58 | 21 | 5 | 22% | 6 | regions 13, what-if-1 19, what-if-2 26 |
| lakes | expert | 14 | 26 | 6 | 14% | 11.5 | regions 2, what-if-1 2, what-if-2 6, none 4 |
| lakes | minimal | 2 | 19.5 | 7 | 0% | 9 | none 2 |

Steps per puzzle of each technique after the four basic ones (means; a dot for none at all). *flow* belongs to the basic rung and is not among the steps of the table above.

| variant | tier | flow | junction | inside-outside | corner-audit | cell-patterns | block-patterns | two-ways-in | colour-count | wide-patterns | what-if-1 | what-if-2 | what-if-4 | what-if-deep |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| walls | easy | · | · | · | · | · | · | · | · | · | · | · | · | · |
| walls | medium | · | 4.1 | 0.3 | · | · | 0.9 | 0.2 | 0.6 | · | · | · | · | · |
| walls | hard | · | 4.5 | 0.3 | · | · | 0.9 | 0.3 | 2.7 | 0.1 | 0.6 | · | · | · |
| walls | expert | · | 6.4 | 0.2 | · | · | 1.2 | 1.0 | 2.2 | · | 0.8 | 0.4 | 1.4 | · |
| walls | minimal | · | 6.0 | · | · | · | 1.0 | 1.0 | · | · | · | · | · | · |
| posts | easy | · | · | · | · | · | · | · | · | · | · | · | · | · |
| posts | medium | · | 2.5 | 0.7 | · | · | 9.8 | 0.3 | 0.7 | 0.6 | 0.3 | · | · | · |
| posts | hard | · | 2.3 | 0.9 | · | · | 8.6 | 0.4 | 1.6 | 2.1 | 1.7 | 2.9 | · | · |
| posts | expert | · | 2.5 | 1.3 | · | · | 8.5 | 0.4 | 1.5 | 1.9 | 1.9 | 4.5 | 3.1 | · |
| posts | minimal | · | 1.8 | 1.1 | · | · | 7.1 | 0.4 | 1.6 | 1.3 | 1.6 | 3.3 | 4.4 | 2.1 |
| oneway | easy | 16.5 | · | · | · | · | · | · | · | · | · | · | · | · |
| oneway | medium | 8.8 | 5.7 | 0.9 | · | 7.8 | 4.5 | 0.1 | 0.3 | 0.5 | 0.2 | · | · | · |
| oneway | hard | 7.4 | 5.6 | 1.0 | · | 8.1 | 4.5 | 0.2 | 0.6 | 1.3 | 0.4 | 0.2 | · | · |
| oneway | expert | 7.5 | 5.4 | 0.9 | · | 7.7 | 5.2 | 0.3 | 0.6 | 1.6 | 0.7 | 0.4 | 0.5 | · |
| oneway | minimal | 5.4 | 5.2 | 0.8 | · | 6.1 | 4.7 | 0.2 | 1.0 | 1.9 | 0.7 | 0.7 | 0.9 | 0.7 |
| oneway-tutorial | easy | 20.7 | · | · | · | · | · | · | · | · | · | · | · | · |
| fords | easy | · | · | · | · | · | · | · | · | · | · | · | · | · |
| fords | medium | · | 2.2 | 0.4 | · | · | 1.1 | 0.4 | 7.2 | 0.1 | 0.5 | · | · | · |
| fords | hard | · | 2.2 | 0.7 | · | · | 0.9 | 0.3 | 8.0 | 0.1 | 1.8 | 1.3 | · | · |
| fords | expert | · | 1.8 | 1.0 | · | · | 1.2 | 0.2 | 8.1 | 0.3 | 2.0 | 4.1 | 2.7 | · |
| fords | minimal | · | 1.3 | 0.7 | · | · | 0.7 | 0.2 | 4.8 | 0.1 | 1.0 | 1.7 | 2.6 | 1.9 |
| lakes | easy | · | · | · | · | · | · | · | · | · | · | · | · | · |
| lakes | medium | · | 4.1 | 0.6 | · | · | 1.8 | 0.1 | 6.5 | 0.4 | 2.9 | · | · | · |
| lakes | hard | · | 4.3 | 0.7 | · | · | 1.6 | 0.4 | 6.9 | 0.5 | 4.8 | 0.9 | · | · |
| lakes | expert | · | 4.1 | 0.7 | · | · | 2.0 | 0.4 | 7.6 | 0.4 | 7.0 | 3.6 | 0.4 | · |
| lakes | minimal | · | 1.5 | · | · | · | 2.0 | 0.5 | 5.5 | 1.0 | 4.0 | 2.5 | 1.0 | 1.5 |

One-way sides: the share of them that the loop crosses (median), and the puzzles in which it crosses none, so that every one-way side could as well be a wall:

| variant | tier | puzzles | crossed | none crossed |
| --- | ---: | ---: | ---: | ---: |
| oneway | easy | 100 | 11% | 6% |
| oneway | medium | 100 | 50% | 0% |
| oneway | hard | 92 | 50% | 0% |
| oneway | expert | 48 | 49% | 0% |
| oneway | minimal | 43 | 55% | 0% |
| oneway-tutorial | easy | 100 | 11% | 0% |

Time to make one puzzle in milliseconds, all attempts together, whether or not the tier was reached:

| variant | tier | median | 90% | slowest | attempts |
| --- | ---: | ---: | ---: | ---: | ---: |
| walls | easy | 0.8 | 0.8 | 6.9 | 1.00 |
| walls | medium | 4.7 | 9.0 | 23.6 | 1.00 |
| walls | hard | 22.0 | 38.9 | 82.5 | 3.85 |
| walls | expert | 20.8 | 40.7 | 82.4 | 3.91 |
| walls | minimal | 14.8 | 30.0 | 47.8 | 3.99 |
| posts | easy | 2.6 | 6.5 | 10.6 | 1.00 |
| posts | medium | 19.1 | 36.6 | 59.4 | 1.00 |
| posts | hard | 26.1 | 53.5 | 80.5 | 1.19 |
| posts | expert | 38.1 | 88.1 | 188.3 | 1.81 |
| posts | minimal | 58.7 | 141.6 | 194.6 | 2.54 |
| oneway | easy | 3.8 | 7.9 | 12.0 | 1.00 |
| oneway | medium | 28.9 | 53.0 | 87.0 | 1.00 |
| oneway | hard | 35.3 | 83.9 | 197.8 | 1.71 |
| oneway | expert | 81.6 | 143.0 | 225.7 | 3.18 |
| oneway | minimal | 75.8 | 163.3 | 324.1 | 3.20 |
| oneway-tutorial | easy | 6.1 | 16.6 | 22.8 | 1.00 |
| fords | easy | 1.3 | 2.5 | 9.4 | 1.00 |
| fords | medium | 13.8 | 30.7 | 76.5 | 1.00 |
| fords | hard | 21.7 | 50.8 | 75.9 | 1.15 |
| fords | expert | 26.4 | 56.9 | 136.9 | 1.12 |
| fords | minimal | 19.5 | 83.7 | 732.2 | 1.17 |
| lakes | easy | 2.5 | 4.1 | 12.3 | 1.00 |
| lakes | medium | 8.8 | 16.7 | 39.9 | 1.00 |
| lakes | hard | 28.0 | 46.5 | 91.2 | 2.91 |
| lakes | expert | 30.3 | 55.9 | 115.4 | 3.74 |
| lakes | minimal | 32.2 | 63.2 | 101.8 | 3.94 |

## 12×12

10 boards, 260 puzzles; 0 of them without a unique solution.

Share of the boards that give a puzzle of exactly the wanted tier, and of the boards that give all of easy, medium and hard:

| variant | easy | medium | hard | expert | minimal | easy to hard |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| walls | 100% | 100% | 40% | 10% | 10% | 40% |
| posts | 100% | 100% | 100% | 100% | 100% | 100% |
| oneway | 100% | 100% | 100% | 90% | 80% | 100% |
| oneway-tutorial | 100% | – | – | – | – | – |
| fords | 100% | 100% | 100% | 100% | 100% | 100% |
| lakes | 100% | 100% | 80% | 40% | 0% | 80% |

The puzzles of exactly the wanted tier (medians). *giveaways*: clues other than walls and arrows that settle a side all by themselves. *first pass*: share of the undecided sides that the first propagation settles, with the rules of the easy tier and with all rules. *what-ifs*: single assumptions that have to be refuted after that, with all rules; *deep* ones need more than one round. *depth*: the puzzles by the deepest what-if they need.

| variant | tier | puzzles | clues | of which | giveaways | first pass (easy rules) | first pass (all rules) | what-ifs | deep | depth |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| walls | easy | 10 | 40.5 | 40.5 walls | 0 | 100% | 100% | 0 | 0 | P 10 |
| walls | medium | 10 | 37.5 | 37.5 walls | 0 | 45% | 49% | 6 | 0 | D1 10 |
| walls | hard | 4 | 39 | 39 walls | 0 | 42% | 47% | 15.5 | 2 | D2 4 |
| walls | expert | 1 | 44 | 44 walls | 0 | 40% | 40% | 18 | 9 | D4 1 |
| walls | minimal | 1 | 39 | 39 walls | 0 | 42% | 42% | 17 | 6 | DINF 1 |
| posts | easy | 10 | 42.5 | 42.5 numbers | 1 | 100% | 100% | 0 | 0 | P 10 |
| posts | medium | 10 | 33 | 33 numbers | 1 | 5% | 5% | 31 | 0 | D1 10 |
| posts | hard | 10 | 36.5 | 36.5 numbers | 1 | 6% | 6% | 46 | 15 | D2 10 |
| posts | expert | 10 | 32.5 | 32.5 numbers | 1.5 | 7% | 7% | 51 | 22 | D4 10 |
| posts | minimal | 10 | 31.5 | 31.5 numbers | 0.5 | 4% | 4% | 35 | 16.5 | DINF 3, XX 7 |
| oneway | easy | 10 | 46 | 17.5 walls, 3 one-way crossed, 26.5 one-way uncrossed | 1 | 100% | 100% | 0 | 0 | P 10 |
| oneway | medium | 10 | 52 | 6.5 walls, 26 one-way crossed, 19.5 one-way uncrossed | 0 | 11% | 11% | 48 | 0 | D1 10 |
| oneway | hard | 10 | 53 | 5.5 walls, 27 one-way crossed, 22 one-way uncrossed | 0.5 | 9% | 9% | 51 | 6.5 | D2 10 |
| oneway | expert | 9 | 48 | 7 walls, 21 one-way crossed, 21 one-way uncrossed | 1 | 12% | 12% | 50 | 8 | D4 9 |
| oneway | minimal | 8 | 48.5 | 6 walls, 21 one-way crossed, 20.5 one-way uncrossed | 0.5 | 9% | 9% | 27.5 | 5 | DINF 2, XX 6 |
| oneway-tutorial | easy | 10 | 45 | 7.5 walls, 2 one-way crossed, 29.5 one-way uncrossed, 6 arrows | 1 | 100% | 100% | 0 | 0 | P 10 |
| fords | easy | 10 | 35.5 | 20 walls, 15.5 line counts | 0 | 100% | 100% | 0 | 0 | P 10 |
| fords | medium | 10 | 33 | 16 walls, 17 line counts | 0 | 13% | 13% | 35.5 | 0 | D1 10 |
| fords | hard | 10 | 33.5 | 16 walls, 17 line counts | 0 | 13% | 13% | 45 | 10 | D2 10 |
| fords | expert | 10 | 35.5 | 17.5 walls, 17 line counts | 0 | 17% | 17% | 55 | 24 | D4 10 |
| fords | minimal | 10 | 29.5 | 12 walls, 18 line counts | 0 | 10% | 10% | 6.5 | 2 | XX 10 |
| lakes | easy | 10 | 26 | 14 walls, 13 lakes, 89 lake cells | 0 | 100% | 100% | 0 | 0 | P 10 |
| lakes | medium | 10 | 16 | 3 walls, 13 lakes, 90.5 lake cells | 0 | 4% | 4% | 52 | 0 | D1 10 |
| lakes | hard | 8 | 16.5 | 2.5 walls, 14 lakes, 95 lake cells | 0 | 4% | 4% | 57 | 2 | D2 8 |
| lakes | expert | 4 | 16 | 2 walls, 13.5 lakes, 90.5 lake cells | 0 | 3% | 3% | 69 | 9.5 | D4 4 |

The same puzzles in named techniques, always taking the cheapest technique that has a step. *steps* and *techniques*: the steps above the basic rung and the different techniques among them (medians). *no what-if*: the puzzles solved without one. *lowest rung*: the puzzles by the lowest rung of the ladder that solves them.

| variant | tier | puzzles | steps | techniques | no what-if | what-if steps | lowest rung |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| walls | easy | 10 | 0 | 0 | 100% | 0 | basic 10 |
| walls | medium | 10 | 12 | 3.5 | 90% | 0 | local 4, regions 5, what-if-1 1 |
| walls | hard | 4 | 14 | 4 | 100% | 0 | regions 4 |
| walls | expert | 1 | 13 | 3 | 100% | 0 | regions 1 |
| walls | minimal | 1 | 12 | 4 | 100% | 0 | regions 1 |
| posts | easy | 10 | 0 | 0 | 100% | 0 | basic 10 |
| posts | medium | 10 | 22.5 | 5 | 70% | 0 | local 2, regions 5, what-if-1 3 |
| posts | hard | 10 | 36.5 | 7 | 0% | 9.5 | what-if-2 10 |
| posts | expert | 10 | 39.5 | 8 | 0% | 15 | what-if-2 1, none 9 |
| posts | minimal | 10 | 27 | 7 | 0% | 12.5 | none 10 |
| oneway | easy | 10 | 0 | 0 | 100% | 0 | basic 10 |
| oneway | medium | 10 | 36 | 4.5 | 100% | 0 | local 3, regions 7 |
| oneway | hard | 10 | 41.5 | 6 | 40% | 1.5 | regions 4, what-if-1 1, what-if-2 5 |
| oneway | expert | 9 | 34 | 7 | 11% | 2 | regions 1, what-if-1 1, what-if-2 2, none 5 |
| oneway | minimal | 8 | 27 | 6 | 0% | 2 | none 8 |
| oneway-tutorial | easy | 10 | 0 | 0 | 100% | 0 | basic 10 |
| fords | easy | 10 | 0 | 0 | 100% | 0 | basic 10 |
| fords | medium | 10 | 20.5 | 4 | 30% | 1 | regions 3, what-if-1 7 |
| fords | hard | 10 | 25.5 | 6 | 0% | 5 | what-if-1 2, what-if-2 8 |
| fords | expert | 10 | 34 | 7.5 | 10% | 14 | regions 1, none 9 |
| fords | minimal | 10 | 6 | 3.5 | 0% | 0.5 | none 10 |
| lakes | easy | 10 | 0 | 0 | 100% | 0 | basic 10 |
| lakes | medium | 10 | 28.5 | 5 | 20% | 3.5 | regions 2, what-if-1 8 |
| lakes | hard | 8 | 32.5 | 6 | 12% | 9.5 | regions 1, what-if-1 3, what-if-2 4 |
| lakes | expert | 4 | 32 | 6 | 25% | 4 | regions 1, what-if-1 1, what-if-2 2 |

Steps per puzzle of each technique after the four basic ones (means; a dot for none at all). *flow* belongs to the basic rung and is not among the steps of the table above.

| variant | tier | flow | junction | inside-outside | corner-audit | cell-patterns | block-patterns | two-ways-in | colour-count | wide-patterns | what-if-1 | what-if-2 | what-if-4 | what-if-deep |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| walls | easy | · | · | · | · | · | · | · | · | · | · | · | · | · |
| walls | medium | · | 7.9 | 0.6 | · | · | 1.5 | 0.4 | 1.4 | 0.1 | 0.3 | · | · | · |
| walls | hard | · | 8.8 | 0.2 | · | · | 1.2 | 2.2 | 2.2 | · | · | · | · | · |
| walls | expert | · | 6.0 | · | · | · | · | 1.0 | 6.0 | · | · | · | · | · |
| walls | minimal | · | 6.0 | 1.0 | · | · | 2.0 | · | 3.0 | · | · | · | · | · |
| posts | easy | · | · | · | · | · | · | · | · | · | · | · | · | · |
| posts | medium | · | 3.1 | 1.4 | · | · | 14.4 | 0.3 | 1.0 | 1.5 | 0.4 | · | · | · |
| posts | hard | · | 2.4 | 1.7 | · | · | 16.2 | 0.6 | 2.7 | 4.3 | 3.0 | 6.4 | · | · |
| posts | expert | · | 3.5 | 1.1 | · | · | 13.2 | 0.6 | 2.9 | 2.4 | 3.3 | 6.1 | 4.9 | · |
| posts | minimal | · | 2.5 | 0.3 | · | · | 9.2 | 0.6 | 1.9 | 2.7 | 1.2 | 5.7 | 3.9 | 2.7 |
| oneway | easy | 30.4 | · | · | · | · | · | · | · | · | · | · | · | · |
| oneway | medium | 12.6 | 9.9 | 1.5 | · | 14.2 | 10.4 | 0.5 | 0.2 | 0.6 | · | · | · | · |
| oneway | hard | 11.6 | 8.0 | 1.8 | · | 15.9 | 10.7 | 0.3 | 0.8 | 2.3 | 0.4 | 1.0 | · | · |
| oneway | expert | 14.2 | 8.2 | 1.1 | · | 12.4 | 7.9 | 0.1 | 1.0 | 1.8 | 1.3 | 1.1 | 0.9 | · |
| oneway | minimal | 8.8 | 5.1 | 1.2 | · | 10.0 | 6.6 | 0.1 | 1.8 | 1.5 | 0.6 | 0.1 | 0.5 | 0.9 |
| oneway-tutorial | easy | 36.1 | · | · | · | · | · | · | · | · | · | · | · | · |
| fords | easy | · | · | · | · | · | · | · | · | · | · | · | · | · |
| fords | medium | · | 4.5 | 0.7 | · | · | 1.3 | 0.3 | 11.4 | · | 1.0 | · | · | · |
| fords | hard | · | 4.0 | 0.9 | · | · | 1.6 | 0.6 | 14.0 | 0.3 | 1.9 | 2.7 | · | · |
| fords | expert | · | 4.4 | 1.9 | · | · | 1.5 | 0.7 | 13.4 | 0.9 | 3.3 | 5.5 | 4.0 | · |
| fords | minimal | · | 1.1 | 0.1 | · | · | 0.2 | · | 3.5 | · | 0.6 | 0.4 | 0.5 | 0.4 |
| lakes | easy | · | · | · | · | · | · | · | · | · | · | · | · | · |
| lakes | medium | · | 7.5 | 1.1 | · | · | 2.5 | 0.3 | 11.0 | 0.9 | 6.3 | · | · | · |
| lakes | hard | · | 7.6 | 0.9 | · | · | 3.2 | 0.8 | 12.2 | 0.8 | 7.5 | 1.0 | · | · |
| lakes | expert | · | 8.0 | 0.2 | · | · | 2.2 | 0.2 | 13.2 | 1.5 | 3.2 | 2.2 | · | · |

One-way sides: the share of them that the loop crosses (median), and the puzzles in which it crosses none, so that every one-way side could as well be a wall:

| variant | tier | puzzles | crossed | none crossed |
| --- | ---: | ---: | ---: | ---: |
| oneway | easy | 10 | 9% | 0% |
| oneway | medium | 10 | 55% | 0% |
| oneway | hard | 10 | 54% | 0% |
| oneway | expert | 9 | 53% | 0% |
| oneway | minimal | 8 | 49% | 0% |
| oneway-tutorial | easy | 10 | 6% | 0% |

Time to make one puzzle in milliseconds, all attempts together, whether or not the tier was reached:

| variant | tier | median | 90% | slowest | attempts |
| --- | ---: | ---: | ---: | ---: | ---: |
| walls | easy | 2.0 | 2.3 | 2.8 | 1.00 |
| walls | medium | 15.8 | 21.4 | 23.7 | 1.00 |
| walls | hard | 58.8 | 72.5 | 74.5 | 3.30 |
| walls | expert | 75.6 | 80.0 | 107.9 | 3.80 |
| walls | minimal | 42.4 | 89.1 | 95.8 | 3.80 |
| posts | easy | 6.1 | 9.8 | 15.0 | 1.00 |
| posts | medium | 65.7 | 124.3 | 175.9 | 1.00 |
| posts | hard | 107.0 | 148.7 | 235.5 | 1.00 |
| posts | expert | 96.5 | 160.6 | 164.2 | 1.10 |
| posts | minimal | 142.2 | 460.7 | 769.3 | 1.30 |
| oneway | easy | 9.5 | 11.1 | 14.0 | 1.00 |
| oneway | medium | 107.6 | 133.1 | 149.1 | 1.00 |
| oneway | hard | 101.6 | 178.7 | 191.1 | 1.10 |
| oneway | expert | 132.8 | 407.5 | 488.3 | 2.20 |
| oneway | minimal | 257.7 | 836.2 | 2550.4 | 1.90 |
| oneway-tutorial | easy | 13.9 | 22.6 | 33.8 | 1.00 |
| fords | easy | 2.7 | 3.0 | 4.4 | 1.00 |
| fords | medium | 38.4 | 69.6 | 107.3 | 1.00 |
| fords | hard | 63.3 | 84.0 | 128.1 | 1.00 |
| fords | expert | 74.4 | 114.4 | 120.2 | 1.00 |
| fords | minimal | 290.0 | 7891.4 | 9042.4 | 1.00 |
| lakes | easy | 6.5 | 8.7 | 9.6 | 1.00 |
| lakes | medium | 28.1 | 49.1 | 53.0 | 1.00 |
| lakes | hard | 50.8 | 87.3 | 148.7 | 2.30 |
| lakes | expert | 75.8 | 101.0 | 137.5 | 3.10 |
| lakes | minimal | 89.7 | 111.2 | 214.2 | 4.00 |

# Tiers of the named scale

## Summary

Share of the boards that give a puzzle of exactly each of the tiers basic, local and regions:

| variant | 6×6 | 6×6, 2 blocked cells | 8×8 | 8×8, 2 blocked cells | 10×10 | 10×10, 2 blocked cells | 12×12 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| boards | 200 | 200 | 200 | 200 | 100 | 100 | 10 |
| walls | 34% | 4% | 76% | 57% | 91% | 85% | 100% |
| posts | 62% | 39% | 96% | 94% | 100% | 100% | 100% |
| oneway | 28% | 6% | 79% | 52% | 93% | 96% | 100% |
| fords | 32% | 24% | 84% | 82% | 100% | 99% | 100% |
| lakes | 94% | 77% | 100% | 100% | 100% | 100% | 100% |

Time to make one regions puzzle in milliseconds, all attempts together: median and slowest.

| variant | 6×6 | 6×6, 2 blocked cells | 8×8 | 8×8, 2 blocked cells | 10×10 | 10×10, 2 blocked cells | 12×12 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| walls | 2.4 / 14.1 | 1.5 / 9.6 | 6.4 / 24.7 | 6.6 / 26.4 | 29.3 / 134.2 | 47.5 / 128.1 | 89.3 / 250.7 |
| posts | 4.6 / 18.3 | 3.1 / 15.7 | 10.2 / 37.9 | 10.0 / 42.3 | 74.2 / 215.1 | 80.3 / 303.4 | 325.7 / 596.2 |
| oneway | 7.9 / 36.4 | 3.8 / 18.0 | 29.5 / 118.3 | 24.8 / 95.8 | 153.0 / 705.3 | 144.8 / 554.2 | 600.6 / 930.1 |
| fords | 2.0 / 11.8 | 2.0 / 14.1 | 5.7 / 24.3 | 4.4 / 25.5 | 49.7 / 137.1 | 59.3 / 179.2 | 183.1 / 337.7 |
| lakes | 1.2 / 9.3 | 0.8 / 8.8 | 5.0 / 22.9 | 3.9 / 12.5 | 43.8 / 109.9 | 48.5 / 105.0 | 137.7 / 243.4 |

## 6×6

200 boards, 5200 puzzles; 0 of them without a unique solution.

Share of the boards that give a puzzle of exactly the wanted tier, and of the boards that give all of basic, local and regions:

| variant | basic | local | regions | what-if-1 | what-if-2 | basic to regions |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| walls | 100% | 84% | 41% | 1% | 0% | 34% |
| posts | 100% | 100% | 62% | 38% | 78% | 62% |
| oneway | 100% | 100% | 28% | 7% | 5% | 28% |
| oneway-tutorial | 100% | – | – | – | – | – |
| fords | 100% | 39% | 79% | 48% | 62% | 32% |
| lakes | 100% | 94% | 100% | 52% | 19% | 94% |

The puzzles of exactly the wanted tier (medians). *giveaways*: clues other than walls and arrows that settle a side all by themselves. *first pass*: share of the undecided sides that the first propagation settles, with the rules of the easy tier and with all rules. *what-ifs*: single assumptions that have to be refuted after that, with all rules; *deep* ones need more than one round. *depth*: the puzzles by the deepest what-if they need.

| variant | tier | puzzles | clues | of which | giveaways | first pass (easy rules) | first pass (all rules) | what-ifs | deep | depth |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| walls | basic | 200 | 8 | 8 walls | 0 | 100% | 100% | 0 | 0 | P 200 |
| walls | local | 168 | 7 | 7 walls | 0 | 53% | 55% | 1 | 0 | P 40, D1 128 |
| walls | regions | 82 | 7 | 7 walls | 0 | 45% | 45% | 2 | 0 | D1 81, D2 1 |
| walls | what-if-1 | 2 | 8.5 | 8.5 walls | 0 | 47% | 47% | 1 | 0 | D1 2 |
| posts | basic | 200 | 7 | 7 numbers | 1 | 100% | 100% | 0 | 0 | P 200 |
| posts | local | 200 | 6 | 6 numbers | 1 | 23% | 23% | 4 | 0 | D1 192, D2 8 |
| posts | regions | 124 | 6 | 6 numbers | 0 | 13% | 13% | 7 | 0 | D1 87, D2 35, D4 2 |
| posts | what-if-1 | 76 | 7 | 7 numbers | 0 | 13% | 13% | 7 | 2 | D2 76 |
| posts | what-if-2 | 155 | 7 | 7 numbers | 0 | 13% | 13% | 8 | 3 | D2 130, D4 25 |
| oneway | basic | 200 | 8 | 3 walls, 5 one-way uncrossed | 1 | 100% | 100% | 0 | 0 | P 200 |
| oneway | local | 200 | 9 | 1 walls, 4 one-way crossed, 3 one-way uncrossed | 0 | 27% | 27% | 7 | 0 | D1 178, D2 22 |
| oneway | regions | 55 | 9 | 1 walls, 5 one-way crossed, 3 one-way uncrossed | 0 | 22% | 22% | 9 | 1 | D1 19, D2 34, D4 2 |
| oneway | what-if-1 | 14 | 10 | 1 walls, 5.5 one-way crossed, 4 one-way uncrossed | 1 | 21% | 21% | 8 | 1 | D1 2, D2 8, D4 3, DINF 1 |
| oneway | what-if-2 | 10 | 10 | 1 walls, 6 one-way crossed, 4 one-way uncrossed | 0 | 19% | 19% | 9 | 2 | D2 4, D4 5, XX 1 |
| oneway-tutorial | basic | 200 | 10 | 2 walls, 2 one-way crossed, 5 one-way uncrossed, 1 arrows | 1 | 100% | 100% | 0 | 0 | P 200 |
| fords | basic | 200 | 6 | 1 walls, 5 line counts | 2 | 100% | 100% | 0 | 0 | P 200 |
| fords | local | 78 | 6 | 1 walls, 5 line counts | 2 | 47% | 47% | 1 | 0 | P 4, D1 74 |
| fords | regions | 158 | 7 | 1 walls, 6 line counts | 1 | 42% | 42% | 4 | 0 | D1 152, D2 5, D4 1 |
| fords | what-if-1 | 97 | 7 | 1 walls, 6 line counts | 2 | 47% | 47% | 6 | 1 | D1 38, D2 55, D4 3, DINF 1 |
| fords | what-if-2 | 123 | 7 | 1 walls, 6 line counts | 1 | 36% | 36% | 7 | 2 | D2 44, D4 77, DINF 2 |
| lakes | basic | 200 | 6 | 3 walls, 3 lakes, 16 lake cells | 0 | 100% | 100% | 0 | 0 | P 200 |
| lakes | local | 188 | 6 | 3 walls, 3 lakes, 20 lake cells | 0 | 46% | 46% | 2 | 0 | P 10, D1 178 |
| lakes | regions | 200 | 4 | 1 walls, 3 lakes, 19 lake cells | 0 | 14% | 14% | 7.5 | 0 | D1 191, D2 8, XX 1 |
| lakes | what-if-1 | 103 | 3 | 1 walls, 2 lakes, 16 lake cells | 0 | 14% | 14% | 8 | 0 | D1 92, D2 11 |
| lakes | what-if-2 | 38 | 3 | 0.5 walls, 2 lakes, 16 lake cells | 0 | 13% | 13% | 12 | 2 | D2 37, D4 1 |

The same puzzles in named techniques, always taking the cheapest technique that has a step. *steps* and *techniques*: the steps above the basic rung and the different techniques among them (medians). *no what-if*: the puzzles solved without one. *lowest rung*: the puzzles by the lowest rung of the ladder that solves them.

| variant | tier | puzzles | steps | techniques | no what-if | what-if steps | lowest rung |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| walls | basic | 200 | 0 | 0 | 100% | 0 | basic 200 |
| walls | local | 168 | 2 | 1 | 100% | 0 | local 168 |
| walls | regions | 82 | 3.5 | 2 | 100% | 0 | regions 82 |
| walls | what-if-1 | 2 | 6 | 3.5 | 0% | 1 | what-if-1 2 |
| posts | basic | 200 | 0 | 0 | 100% | 0 | basic 200 |
| posts | local | 200 | 3 | 1 | 100% | 0 | local 200 |
| posts | regions | 124 | 6 | 3 | 100% | 0 | regions 124 |
| posts | what-if-1 | 76 | 6 | 3 | 0% | 1 | what-if-1 76 |
| posts | what-if-2 | 155 | 7 | 4 | 0% | 3 | what-if-2 155 |
| oneway | basic | 200 | 0 | 0 | 100% | 0 | basic 200 |
| oneway | local | 200 | 5 | 2 | 100% | 0 | local 200 |
| oneway | regions | 55 | 8 | 4 | 100% | 0 | regions 55 |
| oneway | what-if-1 | 14 | 9 | 5 | 0% | 1 | what-if-1 14 |
| oneway | what-if-2 | 10 | 7 | 3.5 | 0% | 1 | what-if-2 10 |
| oneway-tutorial | basic | 200 | 0 | 0 | 100% | 0 | basic 200 |
| fords | basic | 200 | 0 | 0 | 100% | 0 | basic 200 |
| fords | local | 78 | 1 | 1 | 100% | 0 | local 78 |
| fords | regions | 158 | 4 | 2 | 100% | 0 | regions 158 |
| fords | what-if-1 | 97 | 6 | 3 | 0% | 1 | what-if-1 97 |
| fords | what-if-2 | 123 | 7 | 4 | 0% | 3 | what-if-2 123 |
| lakes | basic | 200 | 0 | 0 | 100% | 0 | basic 200 |
| lakes | local | 188 | 2 | 1 | 100% | 0 | local 188 |
| lakes | regions | 200 | 4 | 2 | 100% | 0 | regions 200 |
| lakes | what-if-1 | 103 | 7 | 3 | 0% | 3 | what-if-1 103 |
| lakes | what-if-2 | 38 | 10 | 4 | 0% | 5 | what-if-2 38 |

Steps per puzzle of each technique after the four basic ones (means; a dot for none at all). *flow* belongs to the basic rung and is not among the steps of the table above.

| variant | tier | flow | junction | inside-outside | corner-audit | cell-patterns | block-patterns | two-ways-in | colour-count | wide-patterns | what-if-1 | what-if-2 | what-if-4 | what-if-deep |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| walls | basic | · | · | · | · | · | · | · | · | · | · | · | · | · |
| walls | local | · | 1.6 | 0.1 | · | · | 0.3 | · | · | · | · | · | · | · |
| walls | regions | · | 2.2 | 0.0 | · | · | 0.2 | 0.7 | 0.7 | · | · | · | · | · |
| walls | what-if-1 | · | 2.0 | · | · | · | · | · | 2.5 | 0.5 | 1.0 | · | · | · |
| posts | basic | · | · | · | · | · | · | · | · | · | · | · | · | · |
| posts | local | · | 0.6 | 0.1 | · | · | 2.9 | · | · | · | · | · | · | · |
| posts | regions | · | 0.9 | 0.1 | · | · | 3.2 | 0.5 | 0.6 | 0.5 | · | · | · | · |
| posts | what-if-1 | · | 0.5 | 0.3 | · | · | 3.0 | 0.2 | 0.4 | 0.5 | 1.4 | · | · | · |
| posts | what-if-2 | · | 0.4 | 0.2 | · | · | 2.4 | 0.2 | 0.5 | 0.6 | 0.6 | 2.1 | · | · |
| oneway | basic | 5.1 | · | · | · | · | · | · | · | · | · | · | · | · |
| oneway | local | 3.8 | 2.4 | 0.1 | · | 2.2 | 0.6 | · | · | · | · | · | · | · |
| oneway | regions | 1.9 | 2.6 | 0.0 | · | 1.5 | 2.1 | 0.1 | 0.6 | 0.7 | · | · | · | · |
| oneway | what-if-1 | 3.2 | 2.2 | 0.1 | · | 2.9 | 1.2 | · | 0.1 | 0.6 | 1.1 | · | · | · |
| oneway | what-if-2 | 3.5 | 2.8 | · | · | 2.8 | 0.3 | · | 0.1 | 0.6 | · | 1.0 | · | · |
| oneway-tutorial | basic | 5.2 | · | · | · | · | · | · | · | · | · | · | · | · |
| fords | basic | · | · | · | · | · | · | · | · | · | · | · | · | · |
| fords | local | · | 0.5 | 0.1 | · | · | 0.7 | · | · | · | · | · | · | · |
| fords | regions | · | 1.0 | 0.0 | · | · | 0.4 | 0.1 | 2.8 | 0.0 | · | · | · | · |
| fords | what-if-1 | · | 0.8 | 0.1 | · | · | 0.3 | 0.1 | 3.0 | 0.2 | 1.4 | · | · | · |
| fords | what-if-2 | · | 0.6 | 0.2 | · | · | 0.5 | 0.1 | 3.0 | 0.1 | 0.9 | 2.0 | · | · |
| lakes | basic | · | · | · | · | · | · | · | · | · | · | · | · | · |
| lakes | local | · | 1.0 | 0.0 | · | · | 0.7 | · | · | · | · | · | · | · |
| lakes | regions | · | 1.2 | 0.0 | · | · | 0.5 | 0.1 | 2.3 | 0.1 | · | · | · | · |
| lakes | what-if-1 | · | 0.8 | 0.2 | · | · | 0.4 | 0.0 | 1.9 | 0.2 | 3.5 | · | · | · |
| lakes | what-if-2 | · | 0.8 | 0.2 | · | · | 0.4 | 0.2 | 2.3 | 0.2 | 2.8 | 2.4 | · | · |

One-way sides: the share of them that the loop crosses (median), and the puzzles in which it crosses none, so that every one-way side could as well be a wall:

| variant | tier | puzzles | crossed | none crossed |
| --- | ---: | ---: | ---: | ---: |
| oneway | basic | 200 | 0% | 72% |
| oneway | local | 200 | 57% | 0% |
| oneway | regions | 55 | 67% | 0% |
| oneway | what-if-1 | 14 | 56% | 0% |
| oneway | what-if-2 | 10 | 61% | 0% |
| oneway-tutorial | basic | 200 | 29% | 0% |

Time to make one puzzle in milliseconds, all attempts together, whether or not the tier was reached:

| variant | tier | median | 90% | slowest | attempts |
| --- | ---: | ---: | ---: | ---: | ---: |
| walls | basic | 0.1 | 0.1 | 8.1 | 1.00 |
| walls | local | 0.7 | 1.9 | 9.5 | 2.29 |
| walls | regions | 2.4 | 6.4 | 14.1 | 3.35 |
| walls | what-if-1 | 4.8 | 9.2 | 17.4 | 4.00 |
| walls | what-if-2 | 5.1 | 10.0 | 22.4 | 4.00 |
| posts | basic | 0.3 | 0.4 | 4.5 | 1.00 |
| posts | local | 1.1 | 4.7 | 5.6 | 1.02 |
| posts | regions | 4.6 | 10.1 | 18.3 | 2.63 |
| posts | what-if-1 | 8.2 | 16.8 | 31.5 | 3.26 |
| posts | what-if-2 | 8.6 | 18.3 | 35.5 | 2.50 |
| oneway | basic | 0.4 | 0.5 | 6.0 | 1.00 |
| oneway | local | 1.4 | 4.9 | 17.4 | 1.00 |
| oneway | regions | 7.9 | 17.2 | 36.4 | 3.50 |
| oneway | what-if-1 | 12.2 | 23.2 | 44.6 | 3.85 |
| oneway | what-if-2 | 13.3 | 24.5 | 43.6 | 3.92 |
| oneway-tutorial | basic | 0.8 | 0.9 | 6.2 | 1.00 |
| fords | basic | 0.2 | 0.2 | 4.3 | 1.00 |
| fords | local | 2.1 | 6.0 | 14.4 | 3.33 |
| fords | regions | 2.0 | 6.3 | 11.8 | 2.14 |
| fords | what-if-1 | 6.3 | 13.8 | 23.0 | 3.00 |
| fords | what-if-2 | 7.2 | 15.6 | 36.8 | 2.78 |
| lakes | basic | 0.3 | 0.3 | 12.4 | 1.00 |
| lakes | local | 0.7 | 2.2 | 12.6 | 1.62 |
| lakes | regions | 1.2 | 4.9 | 9.3 | 1.05 |
| lakes | what-if-1 | 5.7 | 12.7 | 19.1 | 2.86 |
| lakes | what-if-2 | 7.5 | 15.5 | 37.5 | 3.72 |

## 6×6, 2 blocked cells

200 boards, 5200 puzzles; 0 of them without a unique solution.

Share of the boards that give a puzzle of exactly the wanted tier, and of the boards that give all of basic, local and regions:

| variant | basic | local | regions | what-if-1 | what-if-2 | basic to regions |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| walls | 100% | 44% | 18% | 0% | 0% | 4% |
| posts | 100% | 99% | 40% | 20% | 32% | 39% |
| oneway | 100% | 100% | 6% | 0% | 0% | 6% |
| oneway-tutorial | 100% | – | – | – | – | – |
| fords | 100% | 38% | 62% | 25% | 26% | 24% |
| lakes | 100% | 80% | 94% | 28% | 6% | 77% |

The puzzles of exactly the wanted tier (medians). *giveaways*: clues other than walls and arrows that settle a side all by themselves. *first pass*: share of the undecided sides that the first propagation settles, with the rules of the easy tier and with all rules. *what-ifs*: single assumptions that have to be refuted after that, with all rules; *deep* ones need more than one round. *depth*: the puzzles by the deepest what-if they need.

| variant | tier | puzzles | clues | of which | giveaways | first pass (easy rules) | first pass (all rules) | what-ifs | deep | depth |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| walls | basic | 200 | 4 | 4 walls | 0 | 100% | 100% | 0 | 0 | P 200 |
| walls | local | 88 | 4 | 4 walls | 0 | 53% | 55% | 1 | 0 | P 33, D1 55 |
| walls | regions | 35 | 5 | 5 walls | 0 | 63% | 63% | 1 | 0 | D1 35 |
| posts | basic | 200 | 5 | 5 numbers | 1 | 100% | 100% | 0 | 0 | P 200 |
| posts | local | 198 | 3 | 3 numbers | 0 | 37% | 37% | 3 | 0 | P 2, D1 196 |
| posts | regions | 79 | 4 | 4 numbers | 0 | 29% | 29% | 5 | 0 | D1 68, D2 11 |
| posts | what-if-1 | 41 | 4 | 4 numbers | 0 | 26% | 26% | 7 | 1 | D1 9, D2 32 |
| posts | what-if-2 | 63 | 5 | 5 numbers | 0 | 29% | 29% | 6 | 1 | D2 50, D4 13 |
| oneway | basic | 200 | 4.5 | 2 walls, 2 one-way uncrossed | 1 | 100% | 100% | 0 | 0 | P 200 |
| oneway | local | 200 | 5 | 1 walls, 2 one-way crossed, 1 one-way uncrossed | 0 | 38% | 40% | 4 | 0 | D1 195, D2 5 |
| oneway | regions | 13 | 5 | 2 one-way crossed, 1 one-way uncrossed | 0 | 26% | 26% | 6 | 0 | D1 11, D2 2 |
| oneway-tutorial | basic | 200 | 6 | 2 walls, 2 one-way crossed, 2 one-way uncrossed | 1 | 100% | 100% | 0 | 0 | P 200 |
| fords | basic | 200 | 4 | 4 line counts | 2 | 100% | 100% | 0 | 0 | P 200 |
| fords | local | 75 | 4 | 4 line counts | 1 | 51% | 51% | 1 | 0 | P 1, D1 74 |
| fords | regions | 124 | 4 | 4 line counts | 1 | 44% | 44% | 3 | 0 | D1 123, D2 1 |
| fords | what-if-1 | 50 | 5 | 4 line counts | 1 | 43% | 43% | 6 | 1 | D1 12, D2 36, D4 2 |
| fords | what-if-2 | 52 | 5 | 4.5 line counts | 1 | 40% | 40% | 7 | 2 | D2 23, D4 29 |
| lakes | basic | 200 | 3 | 1 walls, 2 lakes, 14 lake cells | 0 | 100% | 100% | 0 | 0 | P 200 |
| lakes | local | 161 | 3 | 1 walls, 2 lakes, 14 lake cells | 0 | 49% | 49% | 2 | 0 | P 7, D1 154 |
| lakes | regions | 188 | 2 | 2 lakes, 14 lake cells | 0 | 37% | 37% | 4 | 0 | D1 187, D2 1 |
| lakes | what-if-1 | 56 | 2 | 2 lakes, 13 lake cells | 0 | 29% | 29% | 5 | 0 | D1 55, D2 1 |
| lakes | what-if-2 | 11 | 2 | 2 lakes, 12 lake cells | 0 | 26% | 26% | 10 | 2 | D2 11 |

The same puzzles in named techniques, always taking the cheapest technique that has a step. *steps* and *techniques*: the steps above the basic rung and the different techniques among them (medians). *no what-if*: the puzzles solved without one. *lowest rung*: the puzzles by the lowest rung of the ladder that solves them.

| variant | tier | puzzles | steps | techniques | no what-if | what-if steps | lowest rung |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| walls | basic | 200 | 0 | 0 | 100% | 0 | basic 200 |
| walls | local | 88 | 2 | 1 | 100% | 0 | local 88 |
| walls | regions | 35 | 3 | 2 | 100% | 0 | regions 35 |
| posts | basic | 200 | 0 | 0 | 100% | 0 | basic 200 |
| posts | local | 198 | 3 | 2 | 100% | 0 | local 198 |
| posts | regions | 79 | 5 | 3 | 100% | 0 | regions 79 |
| posts | what-if-1 | 41 | 5 | 3 | 0% | 1 | what-if-1 41 |
| posts | what-if-2 | 63 | 6 | 3 | 0% | 2 | what-if-2 63 |
| oneway | basic | 200 | 0 | 0 | 100% | 0 | basic 200 |
| oneway | local | 200 | 3 | 2 | 100% | 0 | local 200 |
| oneway | regions | 13 | 6 | 3 | 100% | 0 | regions 13 |
| oneway-tutorial | basic | 200 | 0 | 0 | 100% | 0 | basic 200 |
| fords | basic | 200 | 0 | 0 | 100% | 0 | basic 200 |
| fords | local | 75 | 1 | 1 | 100% | 0 | local 75 |
| fords | regions | 124 | 3 | 2 | 100% | 0 | regions 124 |
| fords | what-if-1 | 50 | 5 | 3 | 0% | 2 | what-if-1 50 |
| fords | what-if-2 | 52 | 7 | 4 | 0% | 2 | what-if-2 52 |
| lakes | basic | 200 | 0 | 0 | 100% | 0 | basic 200 |
| lakes | local | 161 | 2 | 1 | 100% | 0 | local 161 |
| lakes | regions | 188 | 2 | 2 | 100% | 0 | regions 188 |
| lakes | what-if-1 | 56 | 5 | 3 | 0% | 3 | what-if-1 56 |
| lakes | what-if-2 | 11 | 9 | 4 | 0% | 6 | what-if-2 11 |

Steps per puzzle of each technique after the four basic ones (means; a dot for none at all). *flow* belongs to the basic rung and is not among the steps of the table above.

| variant | tier | flow | junction | inside-outside | corner-audit | cell-patterns | block-patterns | two-ways-in | colour-count | wide-patterns | what-if-1 | what-if-2 | what-if-4 | what-if-deep |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| walls | basic | · | · | · | · | · | · | · | · | · | · | · | · | · |
| walls | local | · | 1.5 | 0.1 | · | · | 0.4 | · | · | · | · | · | · | · |
| walls | regions | · | 1.9 | 0.0 | · | · | 0.0 | 0.9 | 0.4 | · | · | · | · | · |
| posts | basic | · | · | · | · | · | · | · | · | · | · | · | · | · |
| posts | local | · | 0.8 | 0.1 | · | · | 2.0 | · | · | · | · | · | · | · |
| posts | regions | · | 1.2 | 0.1 | · | · | 2.2 | 0.5 | 0.5 | 0.5 | · | · | · | · |
| posts | what-if-1 | · | 0.8 | 0.1 | · | · | 1.8 | 0.2 | 0.4 | 0.6 | 1.5 | · | · | · |
| posts | what-if-2 | · | 0.6 | 0.2 | · | · | 1.7 | 0.0 | 0.3 | 0.7 | 0.7 | 1.5 | · | · |
| oneway | basic | 3.0 | · | · | · | · | · | · | · | · | · | · | · | · |
| oneway | local | 2.6 | 2.0 | 0.2 | · | 1.0 | 0.2 | · | · | · | · | · | · | · |
| oneway | regions | 1.3 | 2.6 | 0.2 | · | 0.8 | 1.2 | 0.4 | 0.9 | 0.2 | · | · | · | · |
| oneway-tutorial | basic | 2.8 | · | · | · | · | · | · | · | · | · | · | · | · |
| fords | basic | · | · | · | · | · | · | · | · | · | · | · | · | · |
| fords | local | · | 0.9 | 0.0 | · | · | 0.3 | · | · | · | · | · | · | · |
| fords | regions | · | 1.3 | 0.0 | · | · | 0.0 | 0.2 | 2.0 | 0.0 | · | · | · | · |
| fords | what-if-1 | · | 0.9 | 0.1 | · | · | 0.1 | 0.1 | 2.5 | 0.1 | 1.8 | · | · | · |
| fords | what-if-2 | · | 1.0 | 0.0 | · | · | 0.1 | 0.2 | 2.5 | 0.1 | 1.1 | 1.7 | · | · |
| lakes | basic | · | · | · | · | · | · | · | · | · | · | · | · | · |
| lakes | local | · | 1.1 | 0.1 | · | · | 0.6 | · | · | · | · | · | · | · |
| lakes | regions | · | 0.9 | 0.1 | · | · | 0.2 | 0.1 | 1.4 | 0.1 | · | · | · | · |
| lakes | what-if-1 | · | 0.8 | 0.2 | · | · | 0.3 | 0.1 | 0.9 | 0.0 | 2.8 | · | · | · |
| lakes | what-if-2 | · | 0.8 | 0.5 | · | · | 0.5 | · | 0.6 | 0.3 | 4.7 | 1.6 | · | · |

One-way sides: the share of them that the loop crosses (median), and the puzzles in which it crosses none, so that every one-way side could as well be a wall:

| variant | tier | puzzles | crossed | none crossed |
| --- | ---: | ---: | ---: | ---: |
| oneway | basic | 196 | 0% | 85% |
| oneway | local | 200 | 67% | 1% |
| oneway | regions | 13 | 67% | 8% |
| oneway-tutorial | basic | 200 | 50% | 0% |

Time to make one puzzle in milliseconds, all attempts together, whether or not the tier was reached:

| variant | tier | median | 90% | slowest | attempts |
| --- | ---: | ---: | ---: | ---: | ---: |
| walls | basic | 0.1 | 0.1 | 0.2 | 1.00 |
| walls | local | 0.9 | 4.0 | 13.0 | 3.15 |
| walls | regions | 1.5 | 5.2 | 9.6 | 3.71 |
| walls | what-if-1 | 2.5 | 6.6 | 14.3 | 4.00 |
| walls | what-if-2 | 2.6 | 6.8 | 16.1 | 4.00 |
| posts | basic | 0.2 | 0.3 | 5.5 | 1.00 |
| posts | local | 0.7 | 1.2 | 13.1 | 1.09 |
| posts | regions | 3.1 | 8.0 | 15.7 | 3.27 |
| posts | what-if-1 | 4.8 | 9.9 | 29.2 | 3.63 |
| posts | what-if-2 | 5.4 | 13.0 | 25.9 | 3.44 |
| oneway | basic | 0.3 | 0.4 | 4.4 | 1.00 |
| oneway | local | 0.7 | 1.6 | 9.0 | 1.04 |
| oneway | regions | 3.8 | 8.7 | 18.0 | 3.88 |
| oneway | what-if-1 | 5.8 | 13.4 | 18.6 | 4.00 |
| oneway | what-if-2 | 5.9 | 14.2 | 27.5 | 4.00 |
| oneway-tutorial | basic | 0.6 | 0.7 | 8.7 | 1.00 |
| fords | basic | 0.2 | 0.2 | 7.0 | 1.00 |
| fords | local | 1.6 | 5.6 | 9.9 | 3.11 |
| fords | regions | 2.0 | 5.4 | 14.1 | 2.62 |
| fords | what-if-1 | 4.1 | 9.3 | 25.7 | 3.53 |
| fords | what-if-2 | 4.5 | 10.7 | 22.3 | 3.55 |
| lakes | basic | 0.2 | 0.3 | 8.2 | 1.00 |
| lakes | local | 0.9 | 1.9 | 9.7 | 2.23 |
| lakes | regions | 0.8 | 2.1 | 8.8 | 1.50 |
| lakes | what-if-1 | 3.7 | 8.2 | 18.6 | 3.56 |
| lakes | what-if-2 | 4.2 | 8.6 | 17.7 | 3.88 |

## 8×8

200 boards, 5200 puzzles; 0 of them without a unique solution.

Share of the boards that give a puzzle of exactly the wanted tier, and of the boards that give all of basic, local and regions:

| variant | basic | local | regions | what-if-1 | what-if-2 | basic to regions |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| walls | 100% | 100% | 76% | 6% | 0% | 76% |
| posts | 100% | 100% | 96% | 76% | 94% | 96% |
| oneway | 100% | 100% | 79% | 32% | 32% | 79% |
| oneway-tutorial | 100% | – | – | – | – | – |
| fords | 100% | 84% | 100% | 76% | 91% | 84% |
| lakes | 100% | 100% | 100% | 86% | 34% | 100% |

The puzzles of exactly the wanted tier (medians). *giveaways*: clues other than walls and arrows that settle a side all by themselves. *first pass*: share of the undecided sides that the first propagation settles, with the rules of the easy tier and with all rules. *what-ifs*: single assumptions that have to be refuted after that, with all rules; *deep* ones need more than one round. *depth*: the puzzles by the deepest what-if they need.

| variant | tier | puzzles | clues | of which | giveaways | first pass (easy rules) | first pass (all rules) | what-ifs | deep | depth |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| walls | basic | 200 | 16 | 16 walls | 0 | 100% | 100% | 0 | 0 | P 200 |
| walls | local | 200 | 15 | 15 walls | 0 | 54% | 56% | 2 | 0 | P 36, D1 164 |
| walls | regions | 153 | 15 | 15 walls | 0 | 45% | 46% | 3 | 0 | D1 146, D2 7 |
| walls | what-if-1 | 13 | 14 | 14 walls | 0 | 39% | 39% | 5 | 0 | D1 11, D2 2 |
| walls | what-if-2 | 1 | 14 | 14 walls | 0 | 28% | 28% | 14 | 2 | D2 1 |
| posts | basic | 200 | 16 | 16 numbers | 1 | 100% | 100% | 0 | 0 | P 200 |
| posts | local | 200 | 12.5 | 12.5 numbers | 1 | 12% | 12% | 10 | 0 | D1 184, D2 16 |
| posts | regions | 191 | 12 | 12 numbers | 1 | 12% | 12% | 14 | 0 | D1 102, D2 80, D4 8, DINF 1 |
| posts | what-if-1 | 153 | 13 | 13 numbers | 0 | 7% | 7% | 15 | 3 | D1 18, D2 123, D4 12 |
| posts | what-if-2 | 188 | 13 | 13 numbers | 0 | 7% | 7% | 16.5 | 4.5 | D2 129, D4 58, DINF 1 |
| oneway | basic | 200 | 17 | 7 walls, 1 one-way crossed, 9 one-way uncrossed | 1 | 100% | 100% | 0 | 0 | P 200 |
| oneway | local | 200 | 20 | 3 walls, 9 one-way crossed, 8 one-way uncrossed | 0 | 17% | 17% | 16 | 0 | D1 133, D2 62, D4 4, XX 1 |
| oneway | regions | 158 | 19 | 2 walls, 9 one-way crossed, 7 one-way uncrossed | 0 | 16% | 16% | 18 | 2 | D1 44, D2 69, D4 28, DINF 7, XX 10 |
| oneway | what-if-1 | 64 | 20 | 3 walls, 9 one-way crossed, 8 one-way uncrossed | 0 | 16% | 16% | 18 | 2 | D1 12, D2 33, D4 12, DINF 2, XX 5 |
| oneway | what-if-2 | 65 | 20 | 2 walls, 10 one-way crossed, 7 one-way uncrossed | 0 | 12% | 12% | 19 | 3 | D2 35, D4 23, DINF 1, XX 6 |
| oneway-tutorial | basic | 200 | 18 | 4 walls, 2 one-way crossed, 10.5 one-way uncrossed, 2 arrows | 1 | 100% | 100% | 0 | 0 | P 200 |
| fords | basic | 200 | 13 | 4 walls, 9 line counts | 1 | 100% | 100% | 0 | 0 | P 200 |
| fords | local | 167 | 13 | 4 walls, 9 line counts | 1 | 49% | 52% | 1 | 0 | P 15, D1 152 |
| fords | regions | 200 | 12 | 3 walls, 9 line counts | 1 | 29% | 30% | 9 | 0 | D1 151, D2 31, D4 10, DINF 4, XX 4 |
| fords | what-if-1 | 152 | 13 | 3 walls, 10 line counts | 1 | 29% | 30% | 14 | 1 | D1 47, D2 83, D4 17, DINF 4, XX 1 |
| fords | what-if-2 | 182 | 12.5 | 3 walls, 9 line counts | 1 | 27% | 27% | 16 | 4 | D2 52, D4 120, DINF 7, XX 3 |
| lakes | basic | 200 | 11 | 6 walls, 5 lakes, 35 lake cells | 0 | 100% | 100% | 0 | 0 | P 200 |
| lakes | local | 200 | 10 | 5 walls, 5 lakes, 35 lake cells | 0 | 49% | 49% | 4 | 0 | P 7, D1 193 |
| lakes | regions | 200 | 7 | 2 walls, 5 lakes, 36 lake cells | 0 | 10% | 10% | 17 | 0 | D1 192, D2 8 |
| lakes | what-if-1 | 173 | 6 | 1 walls, 5 lakes, 37 lake cells | 0 | 7% | 7% | 19 | 0 | D1 146, D2 24, D4 2, XX 1 |
| lakes | what-if-2 | 69 | 6 | 1 walls, 5 lakes, 35 lake cells | 0 | 7% | 7% | 25 | 3 | D2 57, D4 11, XX 1 |

The same puzzles in named techniques, always taking the cheapest technique that has a step. *steps* and *techniques*: the steps above the basic rung and the different techniques among them (medians). *no what-if*: the puzzles solved without one. *lowest rung*: the puzzles by the lowest rung of the ladder that solves them.

| variant | tier | puzzles | steps | techniques | no what-if | what-if steps | lowest rung |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| walls | basic | 200 | 0 | 0 | 100% | 0 | basic 200 |
| walls | local | 200 | 3 | 2 | 100% | 0 | local 200 |
| walls | regions | 153 | 6 | 3 | 100% | 0 | regions 153 |
| walls | what-if-1 | 13 | 8 | 4 | 0% | 1 | what-if-1 13 |
| walls | what-if-2 | 1 | 17 | 4 | 0% | 6 | what-if-2 1 |
| posts | basic | 200 | 0 | 0 | 100% | 0 | basic 200 |
| posts | local | 200 | 7 | 2 | 100% | 0 | local 200 |
| posts | regions | 191 | 10 | 4 | 100% | 0 | regions 191 |
| posts | what-if-1 | 153 | 12 | 5 | 0% | 1 | what-if-1 153 |
| posts | what-if-2 | 188 | 14 | 5 | 0% | 4 | what-if-2 188 |
| oneway | basic | 200 | 0 | 0 | 100% | 0 | basic 200 |
| oneway | local | 200 | 13 | 3 | 100% | 0 | local 200 |
| oneway | regions | 158 | 14 | 4 | 100% | 0 | regions 158 |
| oneway | what-if-1 | 64 | 15 | 5 | 0% | 1 | what-if-1 64 |
| oneway | what-if-2 | 65 | 16 | 5 | 0% | 2 | what-if-2 65 |
| oneway-tutorial | basic | 200 | 0 | 0 | 100% | 0 | basic 200 |
| fords | basic | 200 | 0 | 0 | 100% | 0 | basic 200 |
| fords | local | 167 | 1 | 1 | 100% | 0 | local 167 |
| fords | regions | 200 | 6 | 2 | 100% | 0 | regions 200 |
| fords | what-if-1 | 152 | 10 | 4 | 0% | 1 | what-if-1 152 |
| fords | what-if-2 | 182 | 13 | 5 | 0% | 4 | what-if-2 182 |
| lakes | basic | 200 | 0 | 0 | 100% | 0 | basic 200 |
| lakes | local | 200 | 3 | 2 | 100% | 0 | local 200 |
| lakes | regions | 200 | 9 | 3 | 100% | 0 | regions 200 |
| lakes | what-if-1 | 173 | 13 | 4 | 0% | 4 | what-if-1 173 |
| lakes | what-if-2 | 69 | 17 | 5 | 0% | 6 | what-if-2 69 |

Steps per puzzle of each technique after the four basic ones (means; a dot for none at all). *flow* belongs to the basic rung and is not among the steps of the table above.

| variant | tier | flow | junction | inside-outside | corner-audit | cell-patterns | block-patterns | two-ways-in | colour-count | wide-patterns | what-if-1 | what-if-2 | what-if-4 | what-if-deep |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| walls | basic | · | · | · | · | · | · | · | · | · | · | · | · | · |
| walls | local | · | 2.6 | 0.2 | · | · | 0.7 | · | · | · | · | · | · | · |
| walls | regions | · | 3.4 | 0.2 | · | · | 0.4 | 0.7 | 1.1 | · | · | · | · | · |
| walls | what-if-1 | · | 3.8 | 0.2 | · | · | 0.2 | 0.6 | 2.1 | · | 1.5 | · | · | · |
| walls | what-if-2 | · | 5.0 | · | · | · | · | · | 6.0 | · | 4.0 | 2.0 | · | · |
| posts | basic | · | · | · | · | · | · | · | · | · | · | · | · | · |
| posts | local | · | 1.3 | 0.4 | · | · | 6.0 | · | · | · | · | · | · | · |
| posts | regions | · | 1.5 | 0.4 | · | · | 6.3 | 0.6 | 0.9 | 1.0 | · | · | · | · |
| posts | what-if-1 | · | 1.4 | 0.5 | · | · | 6.0 | 0.4 | 0.9 | 1.2 | 1.7 | · | · | · |
| posts | what-if-2 | · | 1.4 | 0.6 | · | · | 5.4 | 0.3 | 1.0 | 1.5 | 1.0 | 3.2 | · | · |
| oneway | basic | 11.1 | · | · | · | · | · | · | · | · | · | · | · | · |
| oneway | local | 6.8 | 4.1 | 0.4 | · | 5.8 | 2.1 | · | · | · | · | · | · | · |
| oneway | regions | 5.0 | 3.9 | 0.3 | · | 4.8 | 3.3 | 0.2 | 0.7 | 1.1 | · | · | · | · |
| oneway | what-if-1 | 5.3 | 4.2 | 0.2 | · | 5.2 | 3.0 | 0.0 | 0.6 | 1.2 | 1.4 | · | · | · |
| oneway | what-if-2 | 5.2 | 3.9 | 0.3 | 0.0 | 5.4 | 2.9 | 0.0 | 0.3 | 1.2 | 0.7 | 1.4 | · | · |
| oneway-tutorial | basic | 12.4 | · | · | · | · | · | · | · | · | · | · | · | · |
| fords | basic | · | · | · | · | · | · | · | · | · | · | · | · | · |
| fords | local | · | 0.8 | 0.2 | · | · | 0.7 | · | · | · | · | · | · | · |
| fords | regions | · | 1.3 | 0.2 | · | · | 0.7 | 0.2 | 4.3 | 0.0 | · | · | · | · |
| fords | what-if-1 | · | 1.5 | 0.2 | · | · | 0.7 | 0.2 | 5.7 | 0.1 | 1.9 | · | · | · |
| fords | what-if-2 | · | 1.5 | 0.4 | · | · | 0.8 | 0.3 | 5.3 | 0.2 | 1.7 | 3.0 | · | · |
| lakes | basic | · | · | · | · | · | · | · | · | · | · | · | · | · |
| lakes | local | · | 1.5 | 0.1 | · | · | 1.2 | · | · | · | · | · | · | · |
| lakes | regions | · | 2.9 | 0.1 | · | · | 1.1 | 0.1 | 4.7 | 0.2 | · | · | · | · |
| lakes | what-if-1 | · | 2.4 | 0.4 | · | · | 1.0 | 0.1 | 4.3 | 0.4 | 4.7 | · | · | · |
| lakes | what-if-2 | · | 2.7 | 0.5 | · | · | 0.9 | 0.2 | 4.0 | 0.6 | 4.9 | 2.6 | · | · |

One-way sides: the share of them that the loop crosses (median), and the puzzles in which it crosses none, so that every one-way side could as well be a wall:

| variant | tier | puzzles | crossed | none crossed |
| --- | ---: | ---: | ---: | ---: |
| oneway | basic | 200 | 9% | 24% |
| oneway | local | 200 | 54% | 0% |
| oneway | regions | 158 | 55% | 0% |
| oneway | what-if-1 | 64 | 50% | 0% |
| oneway | what-if-2 | 65 | 59% | 0% |
| oneway-tutorial | basic | 200 | 16% | 0% |

Time to make one puzzle in milliseconds, all attempts together, whether or not the tier was reached:

| variant | tier | median | 90% | slowest | attempts |
| --- | ---: | ---: | ---: | ---: | ---: |
| walls | basic | 0.3 | 0.4 | 0.9 | 1.00 |
| walls | local | 1.4 | 3.4 | 9.4 | 1.27 |
| walls | regions | 6.4 | 11.6 | 24.7 | 2.48 |
| walls | what-if-1 | 16.8 | 23.9 | 46.3 | 3.92 |
| walls | what-if-2 | 18.1 | 28.1 | 49.9 | 3.99 |
| posts | basic | 1.1 | 1.2 | 5.1 | 1.00 |
| posts | local | 4.4 | 6.0 | 13.2 | 1.00 |
| posts | regions | 10.2 | 20.4 | 37.9 | 1.51 |
| posts | what-if-1 | 26.5 | 51.6 | 107.2 | 2.43 |
| posts | what-if-2 | 28.3 | 53.2 | 113.9 | 1.68 |
| oneway | basic | 1.5 | 1.7 | 10.6 | 1.00 |
| oneway | local | 8.3 | 13.6 | 26.8 | 1.00 |
| oneway | regions | 29.5 | 49.8 | 118.3 | 2.37 |
| oneway | what-if-1 | 54.9 | 89.3 | 144.0 | 3.48 |
| oneway | what-if-2 | 57.9 | 92.5 | 151.9 | 3.40 |
| oneway-tutorial | basic | 2.5 | 2.9 | 10.4 | 1.00 |
| fords | basic | 0.6 | 0.7 | 4.7 | 1.00 |
| fords | local | 3.4 | 7.4 | 22.9 | 2.06 |
| fords | regions | 5.7 | 9.3 | 24.3 | 1.12 |
| fords | what-if-1 | 19.3 | 36.8 | 79.3 | 2.31 |
| fords | what-if-2 | 20.6 | 40.0 | 96.3 | 1.71 |
| lakes | basic | 0.9 | 1.1 | 5.2 | 1.00 |
| lakes | local | 2.3 | 4.5 | 14.9 | 1.25 |
| lakes | regions | 5.0 | 7.2 | 22.9 | 1.00 |
| lakes | what-if-1 | 16.0 | 30.8 | 65.6 | 2.09 |
| lakes | what-if-2 | 29.9 | 49.8 | 102.2 | 3.33 |

## 8×8, 2 blocked cells

200 boards, 5200 puzzles; 0 of them without a unique solution.

Share of the boards that give a puzzle of exactly the wanted tier, and of the boards that give all of basic, local and regions:

| variant | basic | local | regions | what-if-1 | what-if-2 | basic to regions |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| walls | 100% | 94% | 60% | 2% | 0% | 57% |
| posts | 100% | 100% | 94% | 67% | 76% | 94% |
| oneway | 100% | 100% | 52% | 14% | 9% | 52% |
| oneway-tutorial | 100% | – | – | – | – | – |
| fords | 100% | 83% | 98% | 69% | 84% | 82% |
| lakes | 100% | 100% | 100% | 70% | 20% | 100% |

The puzzles of exactly the wanted tier (medians). *giveaways*: clues other than walls and arrows that settle a side all by themselves. *first pass*: share of the undecided sides that the first propagation settles, with the rules of the easy tier and with all rules. *what-ifs*: single assumptions that have to be refuted after that, with all rules; *deep* ones need more than one round. *depth*: the puzzles by the deepest what-if they need.

| variant | tier | puzzles | clues | of which | giveaways | first pass (easy rules) | first pass (all rules) | what-ifs | deep | depth |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| walls | basic | 200 | 12 | 12 walls | 0 | 100% | 100% | 0 | 0 | P 200 |
| walls | local | 189 | 11 | 11 walls | 0 | 58% | 61% | 1 | 0 | P 46, D1 143 |
| walls | regions | 119 | 11 | 11 walls | 0 | 49% | 49% | 3 | 0 | D1 114, D2 5 |
| walls | what-if-1 | 5 | 13 | 13 walls | 0 | 51% | 51% | 5 | 0 | D1 5 |
| posts | basic | 200 | 13 | 13 numbers | 1.5 | 100% | 100% | 0 | 0 | P 200 |
| posts | local | 200 | 10 | 10 numbers | 1 | 20% | 20% | 10 | 0 | D1 187, D2 13 |
| posts | regions | 187 | 10 | 10 numbers | 0 | 18% | 18% | 12 | 0 | D1 117, D2 57, D4 12, DINF 1 |
| posts | what-if-1 | 134 | 10 | 10 numbers | 1 | 18% | 18% | 13 | 1 | D1 39, D2 91, D4 4 |
| posts | what-if-2 | 152 | 11 | 11 numbers | 0 | 17% | 17% | 14 | 4 | D2 107, D4 45 |
| oneway | basic | 200 | 13 | 5 walls, 7 one-way uncrossed | 1 | 100% | 100% | 0 | 0 | P 200 |
| oneway | local | 200 | 13 | 2 walls, 6 one-way crossed, 5 one-way uncrossed | 0 | 22% | 23% | 13 | 0 | D1 169, D2 30, D4 1 |
| oneway | regions | 104 | 13 | 2 walls, 6 one-way crossed, 5.5 one-way uncrossed | 0 | 20% | 21% | 15 | 0 | D1 59, D2 44, XX 1 |
| oneway | what-if-1 | 28 | 13.5 | 2 walls, 6 one-way crossed, 6 one-way uncrossed | 1 | 24% | 24% | 16 | 1 | D1 11, D2 16, D4 1 |
| oneway | what-if-2 | 18 | 15 | 1.5 walls, 7 one-way crossed, 5 one-way uncrossed | 0 | 17% | 18% | 16 | 2 | D2 9, D4 9 |
| oneway-tutorial | basic | 200 | 14 | 3 walls, 2 one-way crossed, 8 one-way uncrossed, 1 arrows | 1 | 100% | 100% | 0 | 0 | P 200 |
| fords | basic | 200 | 10 | 3 walls, 8 line counts | 1 | 100% | 100% | 0 | 0 | P 200 |
| fords | local | 166 | 11 | 3 walls, 8 line counts | 1 | 54% | 56% | 1 | 0 | P 17, D1 149 |
| fords | regions | 197 | 10 | 2 walls, 8 line counts | 1 | 36% | 36% | 9 | 0 | D1 157, D2 25, D4 15 |
| fords | what-if-1 | 138 | 10 | 2 walls, 8.5 line counts | 1 | 32% | 32% | 13 | 1 | D1 43, D2 80, D4 13, DINF 2 |
| fords | what-if-2 | 167 | 10 | 1 walls, 9 line counts | 1 | 31% | 31% | 16 | 4 | D2 59, D4 100, DINF 7, XX 1 |
| lakes | basic | 200 | 9 | 4 walls, 4 lakes, 29 lake cells | 0 | 100% | 100% | 0 | 0 | P 200 |
| lakes | local | 200 | 8 | 4 walls, 4 lakes, 31 lake cells | 0 | 50% | 52% | 2 | 0 | P 18, D1 182 |
| lakes | regions | 200 | 5 | 1 walls, 4 lakes, 30 lake cells | 0 | 21% | 21% | 12.5 | 0 | D1 195, D2 5 |
| lakes | what-if-1 | 141 | 5 | 1 walls, 4 lakes, 30 lake cells | 0 | 15% | 15% | 13 | 0 | D1 132, D2 9 |
| lakes | what-if-2 | 41 | 5 | 1 walls, 4 lakes, 31 lake cells | 0 | 14% | 14% | 18 | 2 | D2 41 |

The same puzzles in named techniques, always taking the cheapest technique that has a step. *steps* and *techniques*: the steps above the basic rung and the different techniques among them (medians). *no what-if*: the puzzles solved without one. *lowest rung*: the puzzles by the lowest rung of the ladder that solves them.

| variant | tier | puzzles | steps | techniques | no what-if | what-if steps | lowest rung |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| walls | basic | 200 | 0 | 0 | 100% | 0 | basic 200 |
| walls | local | 189 | 3 | 2 | 100% | 0 | local 189 |
| walls | regions | 119 | 5 | 3 | 100% | 0 | regions 119 |
| walls | what-if-1 | 5 | 7 | 3 | 0% | 2 | what-if-1 5 |
| posts | basic | 200 | 0 | 0 | 100% | 0 | basic 200 |
| posts | local | 200 | 7 | 2 | 100% | 0 | local 200 |
| posts | regions | 187 | 9 | 3 | 100% | 0 | regions 187 |
| posts | what-if-1 | 134 | 10 | 4 | 0% | 1 | what-if-1 134 |
| posts | what-if-2 | 152 | 12 | 5 | 0% | 3 | what-if-2 152 |
| oneway | basic | 200 | 0 | 0 | 100% | 0 | basic 200 |
| oneway | local | 200 | 10 | 3 | 100% | 0 | local 200 |
| oneway | regions | 104 | 12 | 4 | 100% | 0 | regions 104 |
| oneway | what-if-1 | 28 | 13 | 5 | 0% | 1 | what-if-1 28 |
| oneway | what-if-2 | 18 | 13 | 5 | 0% | 2 | what-if-2 18 |
| oneway-tutorial | basic | 200 | 0 | 0 | 100% | 0 | basic 200 |
| fords | basic | 200 | 0 | 0 | 100% | 0 | basic 200 |
| fords | local | 166 | 2 | 1 | 100% | 0 | local 166 |
| fords | regions | 197 | 6 | 2 | 100% | 0 | regions 197 |
| fords | what-if-1 | 138 | 10 | 4 | 0% | 2 | what-if-1 138 |
| fords | what-if-2 | 167 | 12 | 5 | 0% | 4 | what-if-2 167 |
| lakes | basic | 200 | 0 | 0 | 100% | 0 | basic 200 |
| lakes | local | 200 | 2 | 1 | 100% | 0 | local 200 |
| lakes | regions | 200 | 6 | 3 | 100% | 0 | regions 200 |
| lakes | what-if-1 | 141 | 10 | 4 | 0% | 3 | what-if-1 141 |
| lakes | what-if-2 | 41 | 14 | 5 | 0% | 7 | what-if-2 41 |

Steps per puzzle of each technique after the four basic ones (means; a dot for none at all). *flow* belongs to the basic rung and is not among the steps of the table above.

| variant | tier | flow | junction | inside-outside | corner-audit | cell-patterns | block-patterns | two-ways-in | colour-count | wide-patterns | what-if-1 | what-if-2 | what-if-4 | what-if-deep |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| walls | basic | · | · | · | · | · | · | · | · | · | · | · | · | · |
| walls | local | · | 2.3 | 0.2 | · | · | 0.6 | · | · | · | · | · | · | · |
| walls | regions | · | 2.9 | 0.1 | · | · | 0.4 | 0.6 | 1.2 | · | · | · | · | · |
| walls | what-if-1 | · | 3.0 | · | · | · | 0.2 | 0.2 | 1.8 | 0.2 | 2.0 | · | · | · |
| posts | basic | · | · | · | · | · | · | · | · | · | · | · | · | · |
| posts | local | · | 1.3 | 0.4 | · | · | 5.2 | · | · | · | · | · | · | · |
| posts | regions | · | 1.7 | 0.3 | · | · | 5.1 | 0.4 | 0.9 | 0.8 | · | · | · | · |
| posts | what-if-1 | · | 1.4 | 0.4 | · | · | 5.0 | 0.2 | 0.7 | 1.1 | 1.7 | · | · | · |
| posts | what-if-2 | · | 1.3 | 0.7 | · | · | 4.5 | 0.2 | 0.7 | 1.2 | 1.1 | 2.6 | · | · |
| oneway | basic | 8.4 | · | · | · | · | · | · | · | · | · | · | · | · |
| oneway | local | 5.2 | 3.8 | 0.5 | · | 3.9 | 1.4 | · | · | · | · | · | · | · |
| oneway | regions | 3.7 | 3.6 | 0.7 | · | 3.5 | 2.3 | 0.2 | 0.8 | 0.7 | · | · | · | · |
| oneway | what-if-1 | 4.0 | 3.1 | 0.5 | · | 3.8 | 2.1 | · | 0.7 | 1.3 | 1.4 | · | · | · |
| oneway | what-if-2 | 3.9 | 3.3 | 0.4 | · | 4.6 | 2.4 | · | 0.1 | 0.7 | 0.4 | 1.7 | · | · |
| oneway-tutorial | basic | 9.5 | · | · | · | · | · | · | · | · | · | · | · | · |
| fords | basic | · | · | · | · | · | · | · | · | · | · | · | · | · |
| fords | local | · | 1.0 | 0.2 | · | · | 0.7 | · | · | · | · | · | · | · |
| fords | regions | · | 1.2 | 0.1 | · | · | 0.5 | 0.2 | 4.0 | 0.0 | · | · | · | · |
| fords | what-if-1 | · | 1.5 | 0.2 | · | · | 0.5 | 0.2 | 5.4 | 0.2 | 2.0 | · | · | · |
| fords | what-if-2 | · | 1.3 | 0.4 | · | · | 0.7 | 0.2 | 5.1 | 0.1 | 1.6 | 2.6 | · | · |
| lakes | basic | · | · | · | · | · | · | · | · | · | · | · | · | · |
| lakes | local | · | 1.2 | 0.2 | · | · | 1.0 | · | · | · | · | · | · | · |
| lakes | regions | · | 2.3 | 0.2 | · | · | 0.8 | 0.1 | 3.2 | 0.1 | · | · | · | · |
| lakes | what-if-1 | · | 2.0 | 0.5 | · | · | 0.9 | 0.0 | 3.3 | 0.1 | 3.8 | · | · | · |
| lakes | what-if-2 | · | 2.0 | 0.6 | · | · | 0.9 | 0.1 | 3.0 | 0.2 | 5.2 | 2.6 | · | · |

One-way sides: the share of them that the loop crosses (median), and the puzzles in which it crosses none, so that every one-way side could as well be a wall:

| variant | tier | puzzles | crossed | none crossed |
| --- | ---: | ---: | ---: | ---: |
| oneway | basic | 200 | 0% | 52% |
| oneway | local | 200 | 55% | 0% |
| oneway | regions | 104 | 51% | 0% |
| oneway | what-if-1 | 28 | 50% | 0% |
| oneway | what-if-2 | 18 | 58% | 0% |
| oneway-tutorial | basic | 200 | 20% | 0% |

Time to make one puzzle in milliseconds, all attempts together, whether or not the tier was reached:

| variant | tier | median | 90% | slowest | attempts |
| --- | ---: | ---: | ---: | ---: | ---: |
| walls | basic | 0.3 | 0.3 | 4.3 | 1.00 |
| walls | local | 1.2 | 4.5 | 11.1 | 1.60 |
| walls | regions | 6.6 | 12.6 | 26.4 | 2.97 |
| walls | what-if-1 | 11.8 | 22.9 | 46.8 | 3.97 |
| walls | what-if-2 | 12.4 | 24.7 | 38.9 | 4.00 |
| posts | basic | 0.9 | 1.1 | 6.0 | 1.00 |
| posts | local | 3.5 | 7.2 | 20.3 | 1.00 |
| posts | regions | 10.0 | 19.8 | 42.3 | 1.94 |
| posts | what-if-1 | 21.6 | 42.2 | 65.8 | 2.78 |
| posts | what-if-2 | 23.2 | 43.7 | 122.0 | 2.23 |
| oneway | basic | 1.3 | 1.7 | 9.4 | 1.00 |
| oneway | local | 5.5 | 10.0 | 23.7 | 1.00 |
| oneway | regions | 24.8 | 45.0 | 95.8 | 3.12 |
| oneway | what-if-1 | 34.4 | 56.9 | 124.3 | 3.75 |
| oneway | what-if-2 | 36.1 | 67.9 | 124.1 | 3.86 |
| oneway-tutorial | basic | 2.3 | 2.7 | 11.0 | 1.00 |
| fords | basic | 0.5 | 0.6 | 4.6 | 1.00 |
| fords | local | 3.1 | 7.4 | 18.2 | 2.06 |
| fords | regions | 4.4 | 8.9 | 25.5 | 1.18 |
| fords | what-if-1 | 16.8 | 30.9 | 86.5 | 2.44 |
| fords | what-if-2 | 18.5 | 40.4 | 102.7 | 2.14 |
| lakes | basic | 0.8 | 0.9 | 4.9 | 1.00 |
| lakes | local | 1.9 | 5.6 | 15.3 | 1.20 |
| lakes | regions | 3.9 | 7.6 | 12.5 | 1.01 |
| lakes | what-if-1 | 15.2 | 27.3 | 56.7 | 2.65 |
| lakes | what-if-2 | 23.4 | 42.8 | 84.8 | 3.69 |

## 10×10

100 boards, 2600 puzzles; 0 of them without a unique solution.

Share of the boards that give a puzzle of exactly the wanted tier, and of the boards that give all of basic, local and regions:

| variant | basic | local | regions | what-if-1 | what-if-2 | basic to regions |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| walls | 100% | 100% | 91% | 16% | 5% | 91% |
| posts | 100% | 100% | 100% | 92% | 100% | 100% |
| oneway | 100% | 100% | 93% | 52% | 52% | 93% |
| oneway-tutorial | 100% | – | – | – | – | – |
| fords | 100% | 100% | 100% | 96% | 100% | 100% |
| lakes | 100% | 100% | 100% | 95% | 46% | 100% |

The puzzles of exactly the wanted tier (medians). *giveaways*: clues other than walls and arrows that settle a side all by themselves. *first pass*: share of the undecided sides that the first propagation settles, with the rules of the easy tier and with all rules. *what-ifs*: single assumptions that have to be refuted after that, with all rules; *deep* ones need more than one round. *depth*: the puzzles by the deepest what-if they need.

| variant | tier | puzzles | clues | of which | giveaways | first pass (easy rules) | first pass (all rules) | what-ifs | deep | depth |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| walls | basic | 100 | 28 | 28 walls | 0 | 100% | 100% | 0 | 0 | P 100 |
| walls | local | 100 | 26 | 26 walls | 0 | 50% | 53% | 3 | 0 | P 7, D1 93 |
| walls | regions | 91 | 26 | 26 walls | 0 | 45% | 45% | 7 | 0 | D1 80, D2 8, D4 3 |
| walls | what-if-1 | 16 | 27 | 27 walls | 0 | 47% | 49% | 7.5 | 0 | D1 10, D2 4, D4 2 |
| walls | what-if-2 | 5 | 26 | 26 walls | 0 | 36% | 36% | 16 | 4 | D2 1, D4 3, XX 1 |
| posts | basic | 100 | 28 | 27 numbers | 1 | 100% | 100% | 0 | 0 | P 100 |
| posts | local | 100 | 21 | 21 numbers | 1 | 8% | 8% | 19 | 0 | D1 82, D2 18 |
| posts | regions | 100 | 21 | 21 numbers | 0 | 4% | 4% | 25 | 2 | D1 29, D2 62, D4 8, DINF 1 |
| posts | what-if-1 | 92 | 22 | 22 numbers | 1 | 8% | 8% | 27 | 5 | D1 9, D2 69, D4 12, DINF 2 |
| posts | what-if-2 | 100 | 21 | 21 numbers | 0 | 4% | 4% | 29 | 8.5 | D2 54, D4 45, DINF 1 |
| oneway | basic | 100 | 30 | 12 walls, 2 one-way crossed, 16 one-way uncrossed | 1 | 100% | 100% | 0 | 0 | P 100 |
| oneway | local | 100 | 34 | 4 walls, 15 one-way crossed, 15 one-way uncrossed | 0 | 14% | 14% | 30 | 2 | D1 41, D2 51, D4 7, DINF 1 |
| oneway | regions | 93 | 33 | 4 walls, 14 one-way crossed, 14 one-way uncrossed | 0 | 11% | 11% | 31 | 3 | D1 9, D2 53, D4 20, DINF 5, XX 6 |
| oneway | what-if-1 | 52 | 34.5 | 4 walls, 16 one-way crossed, 15 one-way uncrossed | 0 | 10% | 10% | 32 | 2.5 | D1 8, D2 27, D4 4, DINF 3, XX 10 |
| oneway | what-if-2 | 52 | 34.5 | 4 walls, 16.5 one-way crossed, 15 one-way uncrossed | 0 | 12% | 12% | 30 | 4.5 | D2 11, D4 23, DINF 5, XX 13 |
| oneway-tutorial | basic | 100 | 31 | 5 walls, 2 one-way crossed, 21 one-way uncrossed, 4 arrows | 1 | 100% | 100% | 0 | 0 | P 100 |
| fords | basic | 100 | 22.5 | 11 walls, 12 line counts | 0 | 100% | 100% | 0 | 0 | P 100 |
| fords | local | 100 | 23 | 11 walls, 12 line counts | 0.5 | 42% | 48% | 2 | 0 | P 9, D1 91 |
| fords | regions | 100 | 21 | 8 walls, 13 line counts | 0 | 21% | 21% | 22 | 2 | D1 31, D2 30, D4 17, DINF 12, XX 10 |
| fords | what-if-1 | 96 | 21 | 8 walls, 13 line counts | 1 | 19% | 19% | 26 | 4 | D1 5, D2 46, D4 26, DINF 8, XX 11 |
| fords | what-if-2 | 100 | 21 | 8 walls, 14 line counts | 0 | 19% | 20% | 25 | 7 | D2 18, D4 51, DINF 14, XX 17 |
| lakes | basic | 100 | 18 | 10 walls, 8 lakes, 55 lake cells | 0 | 100% | 100% | 0 | 0 | P 100 |
| lakes | local | 100 | 17 | 9 walls, 8 lakes, 58 lake cells | 0 | 46% | 48% | 6 | 0 | P 2, D1 98 |
| lakes | regions | 100 | 12 | 3 walls, 9 lakes, 60 lake cells | 0 | 6% | 6% | 31 | 0 | D1 92, D2 7, D4 1 |
| lakes | what-if-1 | 95 | 10 | 2 walls, 8 lakes, 57 lake cells | 0 | 6% | 6% | 35 | 0 | D1 80, D2 13, D4 2 |
| lakes | what-if-2 | 46 | 10 | 2 walls, 8 lakes, 58.5 lake cells | 0 | 5% | 5% | 41.5 | 3 | D2 42, D4 3, XX 1 |

The same puzzles in named techniques, always taking the cheapest technique that has a step. *steps* and *techniques*: the steps above the basic rung and the different techniques among them (medians). *no what-if*: the puzzles solved without one. *lowest rung*: the puzzles by the lowest rung of the ladder that solves them.

| variant | tier | puzzles | steps | techniques | no what-if | what-if steps | lowest rung |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| walls | basic | 100 | 0 | 0 | 100% | 0 | basic 100 |
| walls | local | 100 | 6 | 2 | 100% | 0 | local 100 |
| walls | regions | 91 | 9 | 3 | 100% | 0 | regions 91 |
| walls | what-if-1 | 16 | 8 | 3 | 0% | 2 | what-if-1 16 |
| walls | what-if-2 | 5 | 16 | 5 | 0% | 3 | what-if-2 5 |
| posts | basic | 100 | 0 | 0 | 100% | 0 | basic 100 |
| posts | local | 100 | 14 | 3 | 100% | 0 | local 100 |
| posts | regions | 100 | 17 | 4 | 100% | 0 | regions 100 |
| posts | what-if-1 | 92 | 19 | 5.5 | 0% | 2 | what-if-1 92 |
| posts | what-if-2 | 100 | 23 | 6 | 0% | 6 | what-if-2 100 |
| oneway | basic | 100 | 0 | 0 | 100% | 0 | basic 100 |
| oneway | local | 100 | 22 | 4 | 100% | 0 | local 100 |
| oneway | regions | 93 | 24 | 5 | 100% | 0 | regions 93 |
| oneway | what-if-1 | 52 | 26 | 6 | 0% | 1 | what-if-1 52 |
| oneway | what-if-2 | 52 | 28 | 7 | 0% | 3 | what-if-2 52 |
| oneway-tutorial | basic | 100 | 0 | 0 | 100% | 0 | basic 100 |
| fords | basic | 100 | 0 | 0 | 100% | 0 | basic 100 |
| fords | local | 100 | 3 | 2 | 100% | 0 | local 100 |
| fords | regions | 100 | 12 | 3 | 100% | 0 | regions 100 |
| fords | what-if-1 | 96 | 16 | 4 | 0% | 2 | what-if-1 96 |
| fords | what-if-2 | 100 | 19 | 5 | 0% | 6 | what-if-2 100 |
| lakes | basic | 100 | 0 | 0 | 100% | 0 | basic 100 |
| lakes | local | 100 | 4 | 2 | 100% | 0 | local 100 |
| lakes | regions | 100 | 16 | 4 | 100% | 0 | regions 100 |
| lakes | what-if-1 | 95 | 21 | 5 | 0% | 5 | what-if-1 95 |
| lakes | what-if-2 | 46 | 25 | 6 | 0% | 10 | what-if-2 46 |

Steps per puzzle of each technique after the four basic ones (means; a dot for none at all). *flow* belongs to the basic rung and is not among the steps of the table above.

| variant | tier | flow | junction | inside-outside | corner-audit | cell-patterns | block-patterns | two-ways-in | colour-count | wide-patterns | what-if-1 | what-if-2 | what-if-4 | what-if-deep |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| walls | basic | · | · | · | · | · | · | · | · | · | · | · | · | · |
| walls | local | · | 4.4 | 0.5 | · | · | 1.3 | · | · | · | · | · | · | · |
| walls | regions | · | 5.2 | 0.3 | · | · | 0.9 | 0.6 | 1.9 | · | · | · | · | · |
| walls | what-if-1 | · | 4.5 | 0.3 | · | · | 0.5 | 0.2 | 2.0 | 0.1 | 2.2 | · | · | · |
| walls | what-if-2 | · | 5.6 | 0.8 | · | · | 1.0 | 0.2 | 3.4 | · | 2.6 | 1.2 | · | · |
| posts | basic | · | · | · | · | · | · | · | · | · | · | · | · | · |
| posts | local | · | 2.0 | 0.8 | · | · | 10.6 | · | · | · | · | · | · | · |
| posts | regions | · | 2.5 | 0.9 | · | · | 10.9 | 0.5 | 1.4 | 1.3 | · | · | · | · |
| posts | what-if-1 | · | 1.9 | 0.9 | · | · | 10.3 | 0.4 | 1.4 | 1.9 | 1.9 | · | · | · |
| posts | what-if-2 | · | 2.1 | 0.8 | · | · | 9.7 | 0.5 | 1.4 | 2.3 | 1.7 | 4.8 | · | · |
| oneway | basic | 18.9 | · | · | · | · | · | · | · | · | · | · | · | · |
| oneway | local | 10.2 | 5.9 | 0.8 | · | 9.9 | 5.7 | · | · | · | · | · | · | · |
| oneway | regions | 8.7 | 5.9 | 0.8 | · | 9.4 | 5.3 | 0.1 | 0.9 | 1.8 | · | · | · | · |
| oneway | what-if-1 | 8.6 | 6.0 | 0.8 | · | 9.8 | 5.1 | 0.1 | 0.7 | 2.2 | 1.5 | · | · | · |
| oneway | what-if-2 | 8.4 | 5.6 | 0.8 | · | 9.5 | 5.6 | 0.2 | 0.8 | 2.1 | 1.1 | 1.9 | · | · |
| oneway-tutorial | basic | 24.5 | · | · | · | · | · | · | · | · | · | · | · | · |
| fords | basic | · | · | · | · | · | · | · | · | · | · | · | · | · |
| fords | local | · | 1.3 | 0.3 | · | · | 1.1 | · | · | · | · | · | · | · |
| fords | regions | · | 2.1 | 0.3 | · | · | 1.2 | 0.3 | 7.8 | 0.1 | · | · | · | · |
| fords | what-if-1 | · | 2.3 | 0.5 | · | · | 1.3 | 0.3 | 9.0 | 0.3 | 2.5 | · | · | · |
| fords | what-if-2 | · | 2.0 | 0.8 | · | · | 1.2 | 0.2 | 8.1 | 0.3 | 2.4 | 4.5 | · | · |
| lakes | basic | · | · | · | · | · | · | · | · | · | · | · | · | · |
| lakes | local | · | 2.1 | 0.3 | · | · | 1.7 | · | · | · | · | · | · | · |
| lakes | regions | · | 4.8 | 0.5 | · | · | 1.9 | 0.3 | 8.2 | 0.4 | · | · | · | · |
| lakes | what-if-1 | · | 4.4 | 0.8 | · | · | 1.6 | 0.2 | 7.5 | 0.5 | 6.4 | · | · | · |
| lakes | what-if-2 | · | 4.1 | 0.7 | · | · | 1.4 | 0.2 | 7.8 | 0.7 | 8.4 | 2.5 | · | · |

One-way sides: the share of them that the loop crosses (median), and the puzzles in which it crosses none, so that every one-way side could as well be a wall:

| variant | tier | puzzles | crossed | none crossed |
| --- | ---: | ---: | ---: | ---: |
| oneway | basic | 100 | 12% | 10% |
| oneway | local | 100 | 51% | 0% |
| oneway | regions | 93 | 50% | 0% |
| oneway | what-if-1 | 52 | 52% | 0% |
| oneway | what-if-2 | 52 | 53% | 0% |
| oneway-tutorial | basic | 100 | 9% | 0% |

Time to make one puzzle in milliseconds, all attempts together, whether or not the tier was reached:

| variant | tier | median | 90% | slowest | attempts |
| --- | ---: | ---: | ---: | ---: | ---: |
| walls | basic | 0.8 | 5.8 | 13.0 | 1.00 |
| walls | local | 8.1 | 15.7 | 40.8 | 1.04 |
| walls | regions | 29.3 | 74.8 | 134.2 | 1.93 |
| walls | what-if-1 | 110.4 | 171.7 | 257.5 | 3.78 |
| walls | what-if-2 | 136.3 | 196.1 | 270.6 | 3.92 |
| posts | basic | 6.9 | 14.4 | 22.9 | 1.00 |
| posts | local | 33.8 | 51.2 | 63.6 | 1.00 |
| posts | regions | 74.2 | 139.8 | 215.1 | 1.23 |
| posts | what-if-1 | 194.2 | 344.7 | 609.5 | 2.08 |
| posts | what-if-2 | 190.9 | 430.4 | 855.8 | 1.24 |
| oneway | basic | 12.0 | 16.4 | 32.5 | 1.00 |
| oneway | local | 77.4 | 117.1 | 157.4 | 1.00 |
| oneway | regions | 153.0 | 315.8 | 705.3 | 1.57 |
| oneway | what-if-1 | 430.0 | 738.3 | 947.3 | 3.03 |
| oneway | what-if-2 | 441.7 | 791.8 | 1013.4 | 2.98 |
| oneway-tutorial | basic | 17.3 | 30.7 | 36.5 | 1.00 |
| fords | basic | 1.4 | 9.2 | 17.5 | 1.00 |
| fords | local | 17.8 | 35.2 | 80.4 | 1.43 |
| fords | regions | 49.7 | 85.0 | 137.1 | 1.00 |
| fords | what-if-1 | 133.6 | 259.4 | 442.6 | 1.64 |
| fords | what-if-2 | 160.2 | 348.4 | 622.3 | 1.23 |
| lakes | basic | 6.7 | 14.7 | 22.7 | 1.00 |
| lakes | local | 16.4 | 31.1 | 49.2 | 1.11 |
| lakes | regions | 43.8 | 78.4 | 109.9 | 1.00 |
| lakes | what-if-1 | 96.2 | 253.8 | 344.2 | 1.51 |
| lakes | what-if-2 | 238.4 | 470.8 | 650.7 | 3.17 |

## 10×10, 2 blocked cells

100 boards, 2600 puzzles; 0 of them without a unique solution.

Share of the boards that give a puzzle of exactly the wanted tier, and of the boards that give all of basic, local and regions:

| variant | basic | local | regions | what-if-1 | what-if-2 | basic to regions |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| walls | 100% | 100% | 85% | 14% | 0% | 85% |
| posts | 100% | 100% | 100% | 85% | 99% | 100% |
| oneway | 100% | 100% | 96% | 46% | 32% | 96% |
| oneway-tutorial | 100% | – | – | – | – | – |
| fords | 100% | 99% | 100% | 94% | 99% | 99% |
| lakes | 100% | 100% | 100% | 95% | 30% | 100% |

The puzzles of exactly the wanted tier (medians). *giveaways*: clues other than walls and arrows that settle a side all by themselves. *first pass*: share of the undecided sides that the first propagation settles, with the rules of the easy tier and with all rules. *what-ifs*: single assumptions that have to be refuted after that, with all rules; *deep* ones need more than one round. *depth*: the puzzles by the deepest what-if they need.

| variant | tier | puzzles | clues | of which | giveaways | first pass (easy rules) | first pass (all rules) | what-ifs | deep | depth |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| walls | basic | 100 | 23 | 23 walls | 0 | 100% | 100% | 0 | 0 | P 100 |
| walls | local | 100 | 22 | 22 walls | 0 | 54% | 56% | 3 | 0 | P 15, D1 84, D2 1 |
| walls | regions | 85 | 22 | 22 walls | 0 | 42% | 42% | 7 | 0 | D1 77, D2 7, D4 1 |
| walls | what-if-1 | 14 | 22.5 | 22.5 walls | 0 | 40% | 40% | 8.5 | 0 | D1 12, D2 2 |
| posts | basic | 100 | 25 | 24 numbers | 1 | 100% | 100% | 0 | 0 | P 100 |
| posts | local | 100 | 19 | 19 numbers | 1 | 11% | 11% | 18.5 | 0 | D1 80, D2 20 |
| posts | regions | 100 | 18 | 18 numbers | 0 | 9% | 9% | 22 | 1 | D1 44, D2 51, D4 5 |
| posts | what-if-1 | 85 | 19 | 19 numbers | 1 | 9% | 9% | 26 | 4 | D1 10, D2 67, D4 7, DINF 1 |
| posts | what-if-2 | 99 | 18 | 18 numbers | 0 | 9% | 9% | 27 | 6 | D2 63, D4 34, DINF 2 |
| oneway | basic | 100 | 26 | 10 walls, 2 one-way crossed, 14 one-way uncrossed | 1 | 100% | 100% | 0 | 0 | P 100 |
| oneway | local | 100 | 28 | 3 walls, 12 one-way crossed, 12 one-way uncrossed | 0 | 14% | 15% | 27 | 0 | D1 62, D2 37, D4 1 |
| oneway | regions | 96 | 27 | 3 walls, 12 one-way crossed, 12 one-way uncrossed | 0 | 14% | 14% | 27.5 | 2 | D1 30, D2 49, D4 13, DINF 3, XX 1 |
| oneway | what-if-1 | 46 | 27 | 3 walls, 12 one-way crossed, 11 one-way uncrossed | 0 | 14% | 15% | 29.5 | 2 | D1 8, D2 28, D4 3, DINF 5, XX 2 |
| oneway | what-if-2 | 32 | 27 | 3 walls, 13 one-way crossed, 11 one-way uncrossed | 0 | 13% | 13% | 30 | 4 | D2 13, D4 11, DINF 3, XX 5 |
| oneway-tutorial | basic | 100 | 27 | 5 walls, 2 one-way crossed, 17 one-way uncrossed, 3 arrows | 1 | 100% | 100% | 0 | 0 | P 100 |
| fords | basic | 100 | 20 | 9 walls, 11 line counts | 1 | 100% | 100% | 0 | 0 | P 100 |
| fords | local | 99 | 19 | 8 walls, 11 line counts | 0 | 42% | 49% | 2 | 0 | P 10, D1 89 |
| fords | regions | 100 | 18 | 6 walls, 12 line counts | 0 | 20% | 20% | 18.5 | 1 | D1 37, D2 27, D4 13, DINF 9, XX 14 |
| fords | what-if-1 | 94 | 19 | 5 walls, 13 line counts | 0 | 21% | 22% | 24.5 | 4 | D1 5, D2 49, D4 18, DINF 12, XX 10 |
| fords | what-if-2 | 99 | 18 | 5 walls, 13 line counts | 0 | 20% | 20% | 28 | 7 | D2 17, D4 51, DINF 20, XX 11 |
| lakes | basic | 100 | 16 | 8 walls, 8 lakes, 53 lake cells | 0 | 100% | 100% | 0 | 0 | P 100 |
| lakes | local | 100 | 15 | 7 walls, 8 lakes, 55 lake cells | 0 | 43% | 45% | 7 | 0 | P 4, D1 96 |
| lakes | regions | 100 | 10 | 2 walls, 8 lakes, 54 lake cells | 0 | 9% | 9% | 27 | 0 | D1 84, D2 15, D4 1 |
| lakes | what-if-1 | 95 | 9 | 2 walls, 7 lakes, 52 lake cells | 0 | 8% | 8% | 27 | 0 | D1 84, D2 10, D4 1 |
| lakes | what-if-2 | 30 | 9 | 2 walls, 7 lakes, 51 lake cells | 0 | 8% | 8% | 34.5 | 2.5 | D2 28, D4 2 |

The same puzzles in named techniques, always taking the cheapest technique that has a step. *steps* and *techniques*: the steps above the basic rung and the different techniques among them (medians). *no what-if*: the puzzles solved without one. *lowest rung*: the puzzles by the lowest rung of the ladder that solves them.

| variant | tier | puzzles | steps | techniques | no what-if | what-if steps | lowest rung |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| walls | basic | 100 | 0 | 0 | 100% | 0 | basic 100 |
| walls | local | 100 | 5 | 2 | 100% | 0 | local 100 |
| walls | regions | 85 | 8 | 3 | 100% | 0 | regions 85 |
| walls | what-if-1 | 14 | 11.5 | 4 | 0% | 1 | what-if-1 14 |
| posts | basic | 100 | 0 | 0 | 100% | 0 | basic 100 |
| posts | local | 100 | 13 | 2 | 100% | 0 | local 100 |
| posts | regions | 100 | 16 | 4 | 100% | 0 | regions 100 |
| posts | what-if-1 | 85 | 19 | 6 | 0% | 2 | what-if-1 85 |
| posts | what-if-2 | 99 | 21 | 7 | 0% | 4 | what-if-2 99 |
| oneway | basic | 100 | 0 | 0 | 100% | 0 | basic 100 |
| oneway | local | 100 | 20.5 | 4 | 100% | 0 | local 100 |
| oneway | regions | 96 | 21 | 5 | 100% | 0 | regions 96 |
| oneway | what-if-1 | 46 | 24 | 6 | 0% | 1 | what-if-1 46 |
| oneway | what-if-2 | 32 | 25 | 7 | 0% | 2 | what-if-2 32 |
| oneway-tutorial | basic | 100 | 0 | 0 | 100% | 0 | basic 100 |
| fords | basic | 100 | 0 | 0 | 100% | 0 | basic 100 |
| fords | local | 99 | 2 | 2 | 100% | 0 | local 99 |
| fords | regions | 100 | 12.5 | 3 | 100% | 0 | regions 100 |
| fords | what-if-1 | 94 | 15.5 | 4 | 0% | 2 | what-if-1 94 |
| fords | what-if-2 | 99 | 19 | 5 | 0% | 6 | what-if-2 99 |
| lakes | basic | 100 | 0 | 0 | 100% | 0 | basic 100 |
| lakes | local | 100 | 4 | 2 | 100% | 0 | local 100 |
| lakes | regions | 100 | 13 | 3 | 100% | 0 | regions 100 |
| lakes | what-if-1 | 95 | 19 | 5 | 0% | 5 | what-if-1 95 |
| lakes | what-if-2 | 30 | 23 | 6 | 0% | 8 | what-if-2 30 |

Steps per puzzle of each technique after the four basic ones (means; a dot for none at all). *flow* belongs to the basic rung and is not among the steps of the table above.

| variant | tier | flow | junction | inside-outside | corner-audit | cell-patterns | block-patterns | two-ways-in | colour-count | wide-patterns | what-if-1 | what-if-2 | what-if-4 | what-if-deep |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| walls | basic | · | · | · | · | · | · | · | · | · | · | · | · | · |
| walls | local | · | 3.9 | 0.4 | · | · | 1.0 | · | · | · | · | · | · | · |
| walls | regions | · | 5.1 | 0.4 | · | · | 1.1 | 0.8 | 1.7 | · | · | · | · | · |
| walls | what-if-1 | · | 6.4 | 0.3 | · | · | 0.7 | 0.4 | 2.6 | 0.1 | 1.7 | · | · | · |
| posts | basic | · | · | · | · | · | · | · | · | · | · | · | · | · |
| posts | local | · | 2.5 | 0.8 | · | · | 9.9 | · | · | · | · | · | · | · |
| posts | regions | · | 2.7 | 0.8 | · | · | 9.5 | 0.4 | 1.3 | 1.4 | · | · | · | · |
| posts | what-if-1 | · | 2.6 | 0.9 | · | · | 9.9 | 0.4 | 1.3 | 2.1 | 2.1 | · | · | · |
| posts | what-if-2 | · | 2.3 | 0.9 | · | · | 8.7 | 0.5 | 1.3 | 2.2 | 1.8 | 3.7 | · | · |
| oneway | basic | 17.0 | · | · | · | · | · | · | · | · | · | · | · | · |
| oneway | local | 8.4 | 5.4 | 1.1 | · | 8.9 | 5.0 | · | · | · | · | · | · | · |
| oneway | regions | 7.5 | 5.2 | 1.1 | · | 7.7 | 4.9 | 0.3 | 0.9 | 1.1 | · | · | · | · |
| oneway | what-if-1 | 7.4 | 5.7 | 0.7 | · | 7.5 | 4.8 | 0.1 | 0.9 | 1.7 | 1.7 | · | · | · |
| oneway | what-if-2 | 7.0 | 6.2 | 1.1 | · | 7.5 | 4.7 | 0.2 | 0.7 | 1.6 | 1.3 | 1.3 | · | · |
| oneway-tutorial | basic | 20.5 | · | · | · | · | · | · | · | · | · | · | · | · |
| fords | basic | · | · | · | · | · | · | · | · | · | · | · | · | · |
| fords | local | · | 1.1 | 0.3 | · | · | 1.0 | · | · | · | · | · | · | · |
| fords | regions | · | 2.2 | 0.3 | · | · | 1.0 | 0.5 | 7.9 | 0.1 | · | · | · | · |
| fords | what-if-1 | · | 2.2 | 0.5 | · | · | 1.1 | 0.3 | 8.5 | 0.2 | 2.5 | · | · | · |
| fords | what-if-2 | · | 2.1 | 0.8 | · | · | 1.1 | 0.4 | 8.4 | 0.2 | 2.4 | 4.0 | · | · |
| lakes | basic | · | · | · | · | · | · | · | · | · | · | · | · | · |
| lakes | local | · | 2.0 | 0.4 | · | · | 1.9 | · | · | · | · | · | · | · |
| lakes | regions | · | 4.1 | 0.3 | · | · | 1.6 | 0.2 | 6.3 | 0.2 | · | · | · | · |
| lakes | what-if-1 | · | 3.8 | 0.6 | · | · | 1.8 | 0.2 | 6.4 | 0.6 | 5.3 | · | · | · |
| lakes | what-if-2 | · | 4.0 | 1.0 | · | · | 1.6 | 0.2 | 6.1 | 0.6 | 7.1 | 2.4 | · | · |

One-way sides: the share of them that the loop crosses (median), and the puzzles in which it crosses none, so that every one-way side could as well be a wall:

| variant | tier | puzzles | crossed | none crossed |
| --- | ---: | ---: | ---: | ---: |
| oneway | basic | 100 | 11% | 8% |
| oneway | local | 100 | 50% | 0% |
| oneway | regions | 96 | 50% | 0% |
| oneway | what-if-1 | 46 | 50% | 0% |
| oneway | what-if-2 | 32 | 58% | 0% |
| oneway-tutorial | basic | 100 | 11% | 0% |

Time to make one puzzle in milliseconds, all attempts together, whether or not the tier was reached:

| variant | tier | median | 90% | slowest | attempts |
| --- | ---: | ---: | ---: | ---: | ---: |
| walls | basic | 0.8 | 12.7 | 16.9 | 1.00 |
| walls | local | 12.5 | 20.2 | 77.2 | 1.10 |
| walls | regions | 47.5 | 82.1 | 128.1 | 2.11 |
| walls | what-if-1 | 125.4 | 185.9 | 244.9 | 3.72 |
| walls | what-if-2 | 134.1 | 196.6 | 305.6 | 4.00 |
| posts | basic | 10.3 | 15.8 | 22.8 | 1.00 |
| posts | local | 44.5 | 61.0 | 80.2 | 1.00 |
| posts | regions | 80.3 | 161.7 | 303.4 | 1.25 |
| posts | what-if-1 | 181.8 | 372.7 | 711.8 | 2.02 |
| posts | what-if-2 | 203.2 | 399.6 | 601.4 | 1.35 |
| oneway | basic | 14.1 | 19.9 | 28.0 | 1.00 |
| oneway | local | 86.1 | 135.1 | 164.1 | 1.00 |
| oneway | regions | 144.8 | 376.0 | 554.2 | 1.66 |
| oneway | what-if-1 | 463.3 | 677.7 | 957.1 | 3.29 |
| oneway | what-if-2 | 505.5 | 701.7 | 914.5 | 3.43 |
| oneway-tutorial | basic | 21.6 | 34.3 | 54.2 | 1.00 |
| fords | basic | 1.3 | 13.3 | 25.3 | 1.00 |
| fords | local | 17.9 | 35.9 | 55.1 | 1.32 |
| fords | regions | 59.3 | 95.6 | 179.2 | 1.00 |
| fords | what-if-1 | 128.7 | 301.4 | 460.9 | 1.64 |
| fords | what-if-2 | 165.6 | 332.2 | 532.0 | 1.27 |
| lakes | basic | 7.5 | 15.1 | 22.7 | 1.00 |
| lakes | local | 18.7 | 35.4 | 58.8 | 1.05 |
| lakes | regions | 48.5 | 76.3 | 105.0 | 1.00 |
| lakes | what-if-1 | 111.7 | 259.9 | 504.2 | 1.73 |
| lakes | what-if-2 | 272.2 | 406.7 | 663.8 | 3.38 |

## 12×12

10 boards, 260 puzzles; 0 of them without a unique solution.

Share of the boards that give a puzzle of exactly the wanted tier, and of the boards that give all of basic, local and regions:

| variant | basic | local | regions | what-if-1 | what-if-2 | basic to regions |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| walls | 100% | 100% | 100% | 40% | 0% | 100% |
| posts | 100% | 100% | 100% | 100% | 100% | 100% |
| oneway | 100% | 100% | 100% | 90% | 40% | 100% |
| oneway-tutorial | 100% | – | – | – | – | – |
| fords | 100% | 100% | 100% | 100% | 100% | 100% |
| lakes | 100% | 100% | 100% | 100% | 70% | 100% |

The puzzles of exactly the wanted tier (medians). *giveaways*: clues other than walls and arrows that settle a side all by themselves. *first pass*: share of the undecided sides that the first propagation settles, with the rules of the easy tier and with all rules. *what-ifs*: single assumptions that have to be refuted after that, with all rules; *deep* ones need more than one round. *depth*: the puzzles by the deepest what-if they need.

| variant | tier | puzzles | clues | of which | giveaways | first pass (easy rules) | first pass (all rules) | what-ifs | deep | depth |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| walls | basic | 10 | 42 | 42 walls | 0 | 100% | 100% | 0 | 0 | P 10 |
| walls | local | 10 | 41 | 41 walls | 0 | 51% | 54% | 4 | 0 | P 2, D1 8 |
| walls | regions | 10 | 38 | 38 walls | 0 | 40% | 43% | 9.5 | 0 | D1 10 |
| walls | what-if-1 | 4 | 38.5 | 38.5 walls | 0 | 39% | 39% | 9.5 | 0 | D1 3, D2 1 |
| posts | basic | 10 | 41 | 41 numbers | 2 | 100% | 100% | 0 | 0 | P 10 |
| posts | local | 10 | 32.5 | 32.5 numbers | 1 | 9% | 9% | 30 | 0 | D1 9, D2 1 |
| posts | regions | 10 | 34.5 | 34.5 numbers | 1 | 5% | 5% | 39 | 3 | D1 1, D2 9 |
| posts | what-if-1 | 10 | 33 | 33 numbers | 1 | 6% | 6% | 36 | 4 | D1 1, D2 8, D4 1 |
| posts | what-if-2 | 10 | 33 | 33 numbers | 1.5 | 8% | 8% | 45.5 | 15 | D2 4, D4 5, DINF 1 |
| oneway | basic | 10 | 44 | 18 walls, 3 one-way crossed, 22 one-way uncrossed | 1.5 | 100% | 100% | 0 | 0 | P 10 |
| oneway | local | 10 | 50 | 7 walls, 24.5 one-way crossed, 18.5 one-way uncrossed | 0 | 10% | 10% | 43.5 | 1 | D1 5, D2 5 |
| oneway | regions | 10 | 50.5 | 5.5 walls, 23.5 one-way crossed, 21 one-way uncrossed | 0 | 8% | 8% | 52.5 | 6 | D1 1, D2 4, D4 4, XX 1 |
| oneway | what-if-1 | 9 | 52 | 6 walls, 23 one-way crossed, 22 one-way uncrossed | 0 | 8% | 8% | 44 | 5 | D2 3, D4 3, XX 3 |
| oneway | what-if-2 | 4 | 47 | 7 walls, 19.5 one-way crossed, 21 one-way uncrossed | 0 | 8% | 8% | 48 | 8 | D2 1, D4 3 |
| oneway-tutorial | basic | 10 | 43.5 | 7 walls, 2 one-way crossed, 28 one-way uncrossed, 8 arrows | 0.5 | 100% | 100% | 0 | 0 | P 10 |
| fords | basic | 10 | 37 | 22 walls, 15 line counts | 0 | 100% | 100% | 0 | 0 | P 10 |
| fords | local | 10 | 34.5 | 18.5 walls, 15 line counts | 0 | 32% | 33% | 3.5 | 0 | P 1, D1 9 |
| fords | regions | 10 | 32 | 16 walls, 16 line counts | 0 | 13% | 13% | 25 | 2.5 | D1 1, D2 2, D4 2, XX 5 |
| fords | what-if-1 | 10 | 32.5 | 17 walls, 17 line counts | 0 | 14% | 14% | 34.5 | 5 | D1 1, D2 3, D4 2, DINF 1, XX 3 |
| fords | what-if-2 | 10 | 33 | 16 walls, 18 line counts | 0 | 14% | 14% | 41 | 15 | D4 2, DINF 3, XX 5 |
| lakes | basic | 10 | 27 | 13.5 walls, 12 lakes, 86.5 lake cells | 0 | 100% | 100% | 0 | 0 | P 10 |
| lakes | local | 10 | 24.5 | 11 walls, 12.5 lakes, 87 lake cells | 0 | 52% | 56% | 6 | 0 | D1 10 |
| lakes | regions | 10 | 18 | 4 walls, 13.5 lakes, 91 lake cells | 0 | 5% | 5% | 50.5 | 0 | D1 9, D2 1 |
| lakes | what-if-1 | 10 | 15.5 | 3 walls, 12 lakes, 84.5 lake cells | 0 | 4% | 4% | 51 | 0 | D1 8, D2 1, XX 1 |
| lakes | what-if-2 | 7 | 14 | 2 walls, 12 lakes, 83 lake cells | 0 | 3% | 3% | 62 | 3 | D2 6, D4 1 |

The same puzzles in named techniques, always taking the cheapest technique that has a step. *steps* and *techniques*: the steps above the basic rung and the different techniques among them (medians). *no what-if*: the puzzles solved without one. *lowest rung*: the puzzles by the lowest rung of the ladder that solves them.

| variant | tier | puzzles | steps | techniques | no what-if | what-if steps | lowest rung |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| walls | basic | 10 | 0 | 0 | 100% | 0 | basic 10 |
| walls | local | 10 | 7 | 2.5 | 100% | 0 | local 10 |
| walls | regions | 10 | 14.5 | 3.5 | 100% | 0 | regions 10 |
| walls | what-if-1 | 4 | 14 | 4.5 | 0% | 1.5 | what-if-1 4 |
| posts | basic | 10 | 0 | 0 | 100% | 0 | basic 10 |
| posts | local | 10 | 21.5 | 3 | 100% | 0 | local 10 |
| posts | regions | 10 | 26.5 | 5 | 100% | 0 | regions 10 |
| posts | what-if-1 | 10 | 23.5 | 5.5 | 0% | 2 | what-if-1 10 |
| posts | what-if-2 | 10 | 34 | 7 | 0% | 10.5 | what-if-2 10 |
| oneway | basic | 10 | 0 | 0 | 100% | 0 | basic 10 |
| oneway | local | 10 | 34 | 3 | 100% | 0 | local 10 |
| oneway | regions | 10 | 37.5 | 5 | 100% | 0 | regions 10 |
| oneway | what-if-1 | 9 | 39 | 7 | 0% | 2 | what-if-1 9 |
| oneway | what-if-2 | 4 | 38 | 8 | 0% | 2.5 | what-if-2 4 |
| oneway-tutorial | basic | 10 | 0 | 0 | 100% | 0 | basic 10 |
| fords | basic | 10 | 0 | 0 | 100% | 0 | basic 10 |
| fords | local | 10 | 3.5 | 2 | 100% | 0 | local 10 |
| fords | regions | 10 | 24 | 4 | 100% | 0 | regions 10 |
| fords | what-if-1 | 10 | 20 | 4.5 | 0% | 2 | what-if-1 10 |
| fords | what-if-2 | 10 | 32.5 | 6 | 0% | 13.5 | what-if-2 10 |
| lakes | basic | 10 | 0 | 0 | 100% | 0 | basic 10 |
| lakes | local | 10 | 5 | 2 | 100% | 0 | local 10 |
| lakes | regions | 10 | 23 | 4 | 100% | 0 | regions 10 |
| lakes | what-if-1 | 10 | 28.5 | 5 | 0% | 5.5 | what-if-1 10 |
| lakes | what-if-2 | 7 | 36 | 7 | 0% | 11 | what-if-2 7 |

Steps per puzzle of each technique after the four basic ones (means; a dot for none at all). *flow* belongs to the basic rung and is not among the steps of the table above.

| variant | tier | flow | junction | inside-outside | corner-audit | cell-patterns | block-patterns | two-ways-in | colour-count | wide-patterns | what-if-1 | what-if-2 | what-if-4 | what-if-deep |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| walls | basic | · | · | · | · | · | · | · | · | · | · | · | · | · |
| walls | local | · | 5.2 | 1.4 | · | · | 1.2 | · | · | · | · | · | · | · |
| walls | regions | · | 7.6 | 0.7 | · | · | 2.0 | 1.0 | 1.4 | · | · | · | · | · |
| walls | what-if-1 | · | 7.0 | 0.8 | · | · | 1.2 | 0.2 | 3.0 | · | 1.8 | · | · | · |
| posts | basic | · | · | · | · | · | · | · | · | · | · | · | · | · |
| posts | local | · | 4.3 | 0.9 | · | · | 16.5 | · | · | · | · | · | · | · |
| posts | regions | · | 3.3 | 1.8 | · | · | 16.7 | 0.3 | 1.5 | 2.5 | · | · | · | · |
| posts | what-if-1 | · | 2.0 | 0.8 | · | · | 15.4 | 0.7 | 1.4 | 1.0 | 2.5 | · | · | · |
| posts | what-if-2 | · | 2.9 | 2.0 | · | · | 14.8 | 0.5 | 2.4 | 3.2 | 2.3 | 8.0 | · | · |
| oneway | basic | 28.6 | · | · | · | · | · | · | · | · | · | · | · | · |
| oneway | local | 14.3 | 8.2 | 1.1 | · | 15.3 | 8.4 | · | · | · | · | · | · | · |
| oneway | regions | 12.5 | 7.8 | 1.2 | · | 13.8 | 9.3 | 0.5 | 1.3 | 2.9 | · | · | · | · |
| oneway | what-if-1 | 12.1 | 7.4 | 1.3 | · | 14.3 | 8.7 | 0.3 | 2.0 | 3.3 | 2.1 | · | · | · |
| oneway | what-if-2 | 8.5 | 6.2 | 1.0 | · | 10.0 | 12.0 | 1.5 | 1.5 | 4.0 | 1.8 | 2.0 | · | · |
| oneway-tutorial | basic | 34.2 | · | · | · | · | · | · | · | · | · | · | · | · |
| fords | basic | · | · | · | · | · | · | · | · | · | · | · | · | · |
| fords | local | · | 2.2 | 0.3 | · | · | 1.0 | · | · | · | · | · | · | · |
| fords | regions | · | 5.1 | 1.3 | · | · | 1.4 | 0.5 | 14.1 | 0.1 | · | · | · | · |
| fords | what-if-1 | · | 3.4 | 1.0 | · | · | 1.2 | 0.3 | 11.0 | 0.5 | 2.7 | · | · | · |
| fords | what-if-2 | · | 4.1 | 1.5 | · | · | 1.7 | 0.6 | 13.5 | 0.2 | 4.0 | 7.8 | · | · |
| lakes | basic | · | · | · | · | · | · | · | · | · | · | · | · | · |
| lakes | local | · | 2.1 | 0.5 | · | · | 2.6 | · | · | · | · | · | · | · |
| lakes | regions | · | 6.5 | 0.9 | · | · | 3.9 | 0.6 | 10.4 | 0.7 | · | · | · | · |
| lakes | what-if-1 | · | 6.3 | 1.0 | · | · | 2.9 | 0.6 | 10.9 | 0.7 | 6.6 | · | · | · |
| lakes | what-if-2 | · | 7.0 | 1.9 | · | · | 2.4 | 0.3 | 11.3 | 0.9 | 9.1 | 2.6 | · | · |

One-way sides: the share of them that the loop crosses (median), and the puzzles in which it crosses none, so that every one-way side could as well be a wall:

| variant | tier | puzzles | crossed | none crossed |
| --- | ---: | ---: | ---: | ---: |
| oneway | basic | 10 | 13% | 0% |
| oneway | local | 10 | 54% | 0% |
| oneway | regions | 10 | 53% | 0% |
| oneway | what-if-1 | 9 | 53% | 0% |
| oneway | what-if-2 | 4 | 49% | 0% |
| oneway-tutorial | basic | 10 | 7% | 0% |

Time to make one puzzle in milliseconds, all attempts together, whether or not the tier was reached:

| variant | tier | median | 90% | slowest | attempts |
| --- | ---: | ---: | ---: | ---: | ---: |
| walls | basic | 1.8 | 9.9 | 10.4 | 1.00 |
| walls | local | 27.0 | 38.8 | 40.8 | 1.00 |
| walls | regions | 89.3 | 238.5 | 250.7 | 1.60 |
| walls | what-if-1 | 319.6 | 465.2 | 555.6 | 3.30 |
| walls | what-if-2 | 524.8 | 644.1 | 745.3 | 4.00 |
| posts | basic | 21.7 | 32.0 | 42.0 | 1.00 |
| posts | local | 144.9 | 172.0 | 181.4 | 1.00 |
| posts | regions | 325.7 | 492.8 | 596.2 | 1.00 |
| posts | what-if-1 | 446.4 | 596.0 | 640.0 | 1.20 |
| posts | what-if-2 | 944.9 | 1763.2 | 2016.0 | 1.00 |
| oneway | basic | 35.4 | 42.0 | 42.1 | 1.00 |
| oneway | local | 310.2 | 425.7 | 438.8 | 1.00 |
| oneway | regions | 600.6 | 774.7 | 930.1 | 1.20 |
| oneway | what-if-1 | 1075.8 | 2481.0 | 2542.4 | 2.20 |
| oneway | what-if-2 | 1326.5 | 2804.6 | 2827.5 | 3.00 |
| oneway-tutorial | basic | 48.8 | 62.6 | 78.6 | 1.00 |
| fords | basic | 14.4 | 18.6 | 18.6 | 1.00 |
| fords | local | 46.9 | 58.7 | 60.8 | 1.00 |
| fords | regions | 183.1 | 317.4 | 337.7 | 1.00 |
| fords | what-if-1 | 368.0 | 533.9 | 609.4 | 1.20 |
| fords | what-if-2 | 624.5 | 832.6 | 1031.6 | 1.10 |
| lakes | basic | 16.1 | 35.2 | 45.9 | 1.00 |
| lakes | local | 51.4 | 68.6 | 69.9 | 1.00 |
| lakes | regions | 137.7 | 217.2 | 243.4 | 1.00 |
| lakes | what-if-1 | 275.6 | 472.6 | 621.1 | 1.50 |
| lakes | what-if-2 | 715.8 | 1161.1 | 2213.9 | 2.60 |

