# Day 10: Icy Expanse

[Official puzzle](https://adventofcode.com/2026/day/10)

This document contains a reformulated summary of the puzzle.

## Part One

The Elves travel across a frozen lake where robots collect
time crystals.

Each region contains a grid:

- `#`: crystal or obstacle.
- `.`: accessible tile.
- `@`: robot starting position.
- `S`: shelter.

Regions are separated by blank lines.

An instruction moves one robot by one orthogonal tile.
Robots cannot occupy the same tile simultaneously.

Find the minimum total number of instructions required
to move every robot into a shelter in each region.

Multiply the regional minimums.

### Example

Regional minimums:

- Region 1: 28.
- Region 2: 36.
- Region 3: 48.

Expected result: `48384`.

## Part Two

Instructions are now broadcast to every robot in a region.

Each instruction specifies one direction:

- `U`: up.
- `R`: right.
- `D`: down.
- `L`: left.

Every robot attempts to move in that direction.
A robot blocked by an obstacle remains stationary.

Robots can leave shelters when receiving new instructions.

Find the shortest sequence that places every robot in a
shelter simultaneously.

Multiply the regional minimums.

### Example

Regional minimums:

- Region 1: 21.
- Region 2: 16.
- Region 3: 34.

Expected result: `11424`.
