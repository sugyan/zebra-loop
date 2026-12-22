# zebra-loop-sampler

Exact counting, listing and uniform sampling of the loops of a board: closed loops
through every open cell of an `n×n` grid, in graph terms the Hamiltonian cycles of
the grid graph of open cells.

## Fields

A side of a `Field` is *free* (the loop may cross it), *forbidden* (the loop must not
cross it) or *forced* (the loop must cross it). The sides of a black cell are never
crossed. Forbidding and forcing add up: a side that is forced although it is forbidden
or belongs to a black cell leaves the field without any loop.

`Field::from_puzzle` takes the black cells of a puzzle and its walls, as forbidden
sides. It ignores the line counts, so a field can have more loops than the puzzle has
solutions.

Cells and sides have the ids of
[`zebra-loop-core`](../zebra-loop-core/README.md#conventions).
