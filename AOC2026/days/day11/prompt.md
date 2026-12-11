# Day 11: Sprawling Warehouse

## Part One

The warehouse logistics software uses a single accumulator.

Two operations are available:

- `acc = acc + X`
- `acc = X - acc`

Each instruction may have an optional condition:

- `if acc < Y`
- `if acc > Y`

Initialize the accumulator to 2026 and execute the
instructions in their original order.

Determine the final accumulator value.

Example result: 3545.

## Part Two

The software actually maps location IDs to item numbers.

Location IDs are arbitrary integers, including negative values.

Determine how many initial accumulator values produce
the final value 2026.

Example result: 40.
