# The "bored ball": a rod cut to length by a ball

**Correction: it is not bored.** It is the ball **and** the rod, their
intersection: a thin rod with two rounded ends. I misread my own draw, and that is
why random bored balls do not show the refusal.

| | |
|---|---|
| Ball | centre at the origin, radius 0.04301414100601775, its poles on z |
| Rod | radius 0.0048427876272373075, axis along (0, 0.11848617671472168, 0.992955701895874) through (0.004608554281754237, 0, 0) |
| Body | 3 faces (1 cylinder, 2 of the sphere), 3 edges, 2 vertices; volume 6.28e-6 |

The rod's axis leans 0.119 rad from the poles and passes 4.6 mm off the centre, so
the rod's wall passes 0.23 mm from the centre. By my arithmetic the pole stands about
2 mm outside the rod, so no cap holds a pole.

| File | Digits | States |
|---|---|---|
| `full.step`, `c6.step` | full | 1e-6 (the same contents) |
| `c5.step` | full | 1e-5 |
| `r7.step` | 7 | 1e-5 |
| `r8.step` | 8 | 1e-6 |

**Readings**, all five files alike:

| ε | `c6438114eef` | `a3dc59d7885` | `7c20fec5a28` |
|---|---|---|---|
| 1e-9, 3e-9, 1e-8, 3e-8 | read | not run | read |
| 1e-7, 1e-6 | read | refused | refused |

The refusal is the at-rest gate's: "a solid's volume could not be computed to check
that it is not inside-out: a face's contribution is undecided". The body was built by
the kernel's own Boolean at 1e-6 at `dafc1455108`.

**To read them**: copy `rv_ball.rs` to `crates/step-import/examples/`, then

    CAD_TOLERANCE_EPS=1e-6 cargo run -p step-import --example rv_ball -- full.step

`full.step` at 1e-6 is enough for a bisect, about 2 s at optimisation level 1.
