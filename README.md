# pleccative

Arithmetic that remembers cancellation.

`5 + -5 = 0` forgets that five positive and five negative units annihilated.
A *pleccative* keeps that zero: `p5` counts five cancelled pairs. The meme
version also wants a sign for which side came first, `5 + -5 = +p5` and
`-5 + 5 = -p5`. No associative group can have that: moving a step past a
pleccative would have to flip its sign once and twice at the same time. This
crate implements the three consistent ways out.

| Type | Remembers | Gives up | Known as |
|---|---|---|---|
| `Ledger` | cancelled pairs | order: `+p5 == -p5` | split-complex numbers |
| `Heisenberg` | pairs, plus the signed area of the history | inverses, and a single `±` | positive Heisenberg monoid |
| `Fold` | pairs, signed by the side that came first | associativity of `+` | a class-2 nilpotent loop |

```mermaid
graph LR
    H[History] -->|sum| He[Heisenberg]
    H -->|fold_left / fold_right| F[Fold]
    He -->|forget area| L[Ledger]
    H -->|sum| L
```

## Usage

```rust
use pleccative::{Fold, Heisenberg, History};

// The rule as stated, and what it costs.
let (a, b, c) = (Fold::from(5), Fold::from(-5), Fold::from(5));
assert_eq!((a + b).to_string(), "+p5");
assert_eq!(((a + b) + c).to_string(), "5 + p5");
assert_eq!((a + (b + c)).to_string(), "5 - p5");

// Associative and order-aware: the order lives in the area.
let h = Heisenberg::from(-5) + Heisenberg::from(5);
assert_eq!((h.pleccative_count(), h.orientation()), (5, -1.0));

// Keep the whole history and pick a model afterwards.
let history: History<i64> = [7, -5, 3, -8].into_iter().collect();
// Prints "-3 + p10 | -3 + p10 @ +0.769 | -3 + p10".
println!("{} | {} | {}", history.ledger(), history.heisenberg(), history.fold_left());
```

Every model is generic over the signed integers and floats; with integers
every operation is exact. The crate is `no_std` (it needs `alloc` for
`History`) and has no dependencies by default.

## Features

- `complex`: `ComplexFold`, the fold over the complex plane, where the
  pleccative is half the triangle-inequality shortfall pointing along the
  first operand. Adds a dependency on `num-complex`.

## Visualizer

`task run:visualizer` opens a window that draws a sum in every model. The
Heisenberg staircase comes first: swap two steps at a corner and watch the
area change while the value stays. A second page draws the complex pleccative
as the tangent from the corner of a triangle to its inscribed circle.
`task dev` serves the same program in the browser, and the Pages workflow
publishes it to <https://sunsided.github.io/pleccative/>. It lives in
`visualizer/` and is not part of the published crate.

## What the tests pin down

`tests/it` checks each model's laws with property tests: the ledger is a
commutative ring; Heisenberg addition is associative and its area flips
under reversal; the fold satisfies both alternative laws, has central
pleccatives and a distributive product, and fails associativity,
flexibility and two-sided inverses, with the smallest counterexamples
spelled out.

## Physical reading

`cargo run --example heat_engine -- -5 5` reads a positive step as an
isobaric expansion (litres) and a negative step as an isochoric pressure
rise (bar), runs the history as a cycle, and checks that the net work equals
`-twice_area`: the Heisenberg area is measurable energy.

Complex pleccatives are destroyed loudness. `cargo run --example interference
--features complex -- 1@0 1@120 1@240` mixes three waves, given as
`amplitude@degrees`, down to silence. Each wave's pleccative is half of the
amplitude that it destroyed, checked against the peaks of the sampled waves.

## License

Licensed under any of

- European Union Public Licence 1.2 ([`LICENSE-EUPL`](https://github.com/sunsided/pleccative/blob/main/LICENSE-EUPL))
- MIT license ([`LICENSE-MIT`](https://github.com/sunsided/pleccative/blob/main/LICENSE-MIT))
- Apache License 2.0 ([`LICENSE-APACHE`](https://github.com/sunsided/pleccative/blob/main/LICENSE-APACHE))

at your option (`EUPL-1.2 OR MIT OR Apache-2.0`).
