# What a moved direction holds: round 4, designer A

**I now agree with B: a line stores its vector as made, and the read returns the unit vector along it. *(Likely.)*** In round 3 I said a rule for `Interval` reads that does not widen would change my answer. There is one, and with it no verdict is lost in the kernel's tests that I ran.

"As made" is B's state; "unit stored" is today's code, which stands in for the agreed state (they differ only on the rare move that rescales a line). The scratch kernel is `round-4-kernel.patch`, on `df09918427`: `Line::dir` keeps its vector, a chord keeps `b − a`, a move stores `M·v`, and every read divides. A line built from a direction that was already unit keeps that vector, so B's real version would divide less often.

## B's round 3: what moved me

- **B is right that dividing at the mint gives no single form.** I said `(3, 4, 0)` and `(6, 8, 0)` store the same numbers. They do, but B shows that 45.9% of such pairs do not. Whether two parallel directions agree in their bits is then rounding luck.
- **My compounding argument is answered twice.** A derived vector stays a vector in B's version, so only a stored direction built from another's read divides again. I found no chain of these longer than one in the kernel (I looked; I did not prove it). And the widening itself came from the formula, below.
- **Not answered:** a frame's axis keeps its own rule. I accept that: a frame has no form in which every state is valid, and a vector does.

## Interval and Sym: what the kernel does

**The read that does not widen.** Each component of `v/|v|` is `x/√(x² + q)` with `q = y² + z²`. It rises with `x` and moves one way with `q`, so its range over a box is found at two corners. The plain quotient counts the length's width twice (`probe/src/bin/sharp_read.rs`):

| Width against a direction held unit (median) | plain quotient | two corners |
|---|---|---|
| a moved line, inputs points / 1e-6 wide | 1.90 / 1.15 | 1.03 / 1.06 |
| six directions, each divided from the last | 35 / 51 | 2.0 / 2.4 |

**The suites of geom, geom-brep and topo** (9,656 fast rows, every scalar, default ε; all pass with the unit stored):

| | plain quotient | two corners |
|---|---|---|
| rows that fail | 11 | 9 |
| an `Interval` row that goes from decided to undecided | 1 | **0** |
| undecided to decided | 0 | 0 |

- **The one lost row** is `a_short_normal_reads_the_frames_part_per_member`: an edge whose direction turns by an interval of angle. This is the real path for widening: a direction that carries a parameter's width. Two corners restore it.
- **The nine that remain** lose no verdict. Two test that the factor exists, and retire in either state. One moves a stored component by one ulp and expects another carrier, which my conversion breaks: it compares the unit vectors read, and should compare the stored ones. Four pin exact bits or rounding-sized widths. One refuses as before with other advice, its margin reading 1.1e-16 m where it read 0. One (`f64`) still refuses at the band but names a different pair of faces.
- **The slow set, in part.** About 580 of geom and geom-brep's slow rows and 39 of topo's 70 slow `Interval` rows ran on both kernels before I stopped them. They agree, except for one row with a random seed, and with that seed the unit-stored kernel fails too.
- **`Sym`** rows are in the fast suite (28 by name) and none changed. They read by the plain quotient; whether a wide `Sym` form suffers is not shown.

## f64: what a read costs

**Why B and I differed.** B wrote the length by hand; I called the kernel's `Vec3::norm`, which squares by three calls to a general power function (`powi`) that the compiler does not inline. On one box: 2.8 ns with the unit stored, 4.6 by hand, 14.4 through `norm`. B's figure is the cost of the division, and mine was mostly those calls. Inlining the square is worth its own tracker row, whatever Ev decides. I filed nothing.

**One body of only straight edges** (two 80-sided star prisms; mean of the best time in three runs; `probe/lines_bench.rs`, `round-4-bench.txt`; the inlined square is an edit to `powi` that is not in the patch; an earlier second run of the last column used a stale binary and was thrown away):

| | unit stored | as made | unit stored, square inlined | as made, square inlined |
|---|---|---|---|---|
| build and finish | 84.3 ms | 94.8 ms | 79.7 ms | 80.6 ms |
| union | 209.0 ms | 224.8 ms | 197.6 ms | 205.9 ms |
| mesh | 1.53 ms | 1.47 ms | 1.57 ms | 1.47 ms |

With the square inlined, as made costs 1% on the build and 4% on the union, and nothing on the mesh. That beats today's kernel. It is a worst case: every edge is a line and no loop reads its unit vector once.

## 1. Recommendation and what would turn it

**As made, with the two-corner read at `Interval`.** Likely. What it buys: no rule for when to make a direction unit, no exception to it, no factor. The fact that would turn it is B's to find: that many `UnitVec3` values outside a line are held *and later moved*. The make-unit rule would come back for those, and we would have two rules where the agreed state has one. If B finds no body on which exact digits matter, my answer stands: I rest it on the type, not on the digits.

## 2. The principle

- **B's is a clause: `[unrepresentable]`**, "ask whether a change of type removes it". No `f64` vector can be relied on to be exactly unit, but every finite nonzero vector is exactly a direction. `[sizes]` already does this for a length: finite and positive, decided at one mint.
- **Mine is not a clause.** I found none that says a value takes its one form when made. The nearest is `[one-way]`, and dividing does not give one form (45.9%).
- **Does it decide this?** Not alone. `[simple.conditioned]` treats `f64` values as real numbers, and under it a stored unit vector *is* unit, so the agreed state breaks no clause. `[simple.uniform]` tips it: as made, one sentence replaces a rule and its exception. *(Likely; this is my reading of the clauses.)*

## 3. The section I would sign (B's, with the `Interval` read added)

> **A stored direction.** A direction stores a vector as given or computed, and means the unit vector along it. Every vector of finite nonzero length is a direction exactly, so nothing makes one unit again: an operation that moves a direction stores the image it computed. A reader that needs the unit vector asks for it (today, the vector over its length at each read; at `Interval`, each component's range over the box). A direction is made by deciding that a vector has one, and nothing can claim that three numbers are unit. A frame's axes are not directions: a frame means the rotation nearest them. A line's point at `t` is its origin plus `t` times that unit vector, so a rigid motion keeps its parameter.

**Not run:** the rest of the slow set, any ε but the default, the suites of sweep, editor-core and step-import (their libraries compile), and anything on `Dual` by name.
