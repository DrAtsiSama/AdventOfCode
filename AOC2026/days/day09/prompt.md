# Day 9: Peaceful Parlor

## Part One

The Elves don't actually need a shipment of anything from this ice cream
parlor. They just wanted to stop for ice cream.

You all head inside and start to order when the staff there politely
inform you that their soft serve machine is currently broken. Seeing
the look of dismay on the Elves' faces, you sigh and ask for a
screwdriver.

The inside of the machine is a tangled mess of wires. You locate the
mainboard and discover that something has damaged most of the traces!
The side with all the components seems fine, so you make a quick
sketch of the damaged side (your puzzle input).

The mainboard uses an unusual design; everything is aligned to a grid.
Each position on the grid contains one of the following tiles:

- `#` is an obstruction; no traces can pass through this tile.
- `.` is a damaged trace. A trace clearly was supposed to be here,
  but you can't tell what shape it needs to be.
- `|` is a vertical trace. It connects to the tiles above and below it.
- `-` is a horizontal trace. It connects to its left and right.
- `F` connects to the tile below it and the tile to the right.
- `7` connects to the tile below it and the tile to the left.
- `L` connects to the tile above it and the tile to the right.
- `J` connects to the tile above it and the tile to the left.

Every tile on this side of the mainboard is supposed to be either an
obstruction or a trace; you just need to figure out what the damaged
traces are supposed to be.

Fortunately, if you can figure out the traces, the ice cream parlor
has a PCB printer you can use to make a replacement mainboard.

Traces always seem to connect in exactly two directions.
There are no T-shaped junctions, for example.

### First example

```text
...#..
......
F...F.
L..7..
......
...#..
```

The top-left corner must be an F shape, since there is no trace above
it or to its left.

```text
F..#..
......
F...F.
L..7..
......
...#..
```

The damaged trace just left of the topmost obstruction must be a 7.

```text
F.7#..
......
F...F.
L..7..
......
...#..
```

The trace between those two must be horizontal.

```text
F-7#..
......
F...F.
L..7..
......
...#..
```

Continuing this way produces the partially repaired board:

```text
F-7#F7
L.....
F..JF.
L..7..
F.....
L-J#LJ
```

### Printing time

Each trace requires a different base number of microseconds to print.

| Trace | Base time |
|---|---:|
| `\|` | 2 |
| `-` | 3 |
| `F` | 5 |
| `7` | 7 |
| `L` | 11 |
| `J` | 13 |

The actual print time is the base time multiplied by the position
factor.

The position factor starts at 1, increases by 1 for each row below
the top edge, and increases by 1000 for each column to the right
of the left edge.

For zero-based coordinates (x, y):

    position factor = 1 + y + 1000 * x

The bottom-right tile of a board which is 26 tiles tall and 3 tiles
wide has a position factor of 2026.

A J-shaped trace at that position takes 26338 microseconds to print.

Add the print time of all known and deduced traces. Do not add any
time for obstructions or traces whose shape cannot be deduced.

The first example takes 290521 microseconds.

### Small example

```text
F-7
|#|
L-J
```

Printing this board takes 50104 microseconds.

### Larger example

```text
..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........
```

After deducing as many traces as possible:

```text
F7F-.....7
|||F..|L..
..||FJL-..
...LJF-..J
L..7#L..-7
F..JF-.F7|
|F7#L..|||
|||F...JLJ
||||..---7
LJLJL----J
```

Printing this board takes 1853455 microseconds.

### Question

Deduce the shapes of as many damaged traces as you can on the soft
serve machine's mainboard.

How many microseconds would it take to print a partially-repaired
mainboard with as many traces as you can deduce?

## Part Two

It still isn't clear where the remaining damaged traces need to go,
so you analyze the components on the other side of the mainboard.

After some careful scrutiny (and accidentally poking yourself at
least once with a particularly sharp bit of wire), you determine
that the machine will only function if every trace on the board
forms a single connected circuit.

You'll need to deduce the shape of every damaged trace on the board
so that all of the traces form a single giant closed loop.

Consider again where the first example from above left off:

```text
F-7#F7
L.....
F..JF.
L..7..
F.....
L-J#LJ
```

You can repair the rest of the damaged traces to make a single
closed loop like this:

```text
F-7#F7
L7|FJ|
FJLJFJ
L7F7L7
FJ|L7|
L-J#LJ
```

Printing the above mainboard would take 662985 microseconds.

The larger example mainboard from above can be repaired like this:

```text
F7F-7F7F-7
|||FJ||L7|
||||FJL-J|
|LJLJF---J
L--7#L---7
F--JF-7F7|
|F7#L7||||
|||F7|LJLJ
|||||L---7
LJLJL----J
```

This larger mainboard would take 2663193 microseconds to print.

### Question

Figure out how to fully repair every damaged trace in the soft
serve machine's mainboard.

How many microseconds would it take to print?
