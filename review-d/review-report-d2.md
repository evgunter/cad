# Review of 670b65da34a..3fd7a0e77d4 (the coverage's slope reading)
**APPROVE WITH FIXES.** All three claims hold. The one fix: a row that fails when the slope of a cone's rulings is wrong (R1).

Paths are `crates/geom-brep/src/pair_section/ruling.rs` where none is given.

## The claims
**1. A true bound over the cell: holds, read and seen.** `D = B^2 - AC` is a polynomial in the angle's cosine and sine, so `D(phi) = D(m) + D'(x)(phi
- m)`, with `x` between the two and so in the cell. The derivative at `:3767` is right term by term. Nothing divides and no root is taken, so an
unknown sign of `D'`, a branch that ends and a double root need no case of their own. The step is symmetric about `m`, so a slope of the wrong sign
gives the same bound. Seen: 864 000 random cells in all, 1e-9 to 0.13 rad wide, over cylinder, elliptic cylinder and cone ruled, against cylinder,
elliptic cylinder, cone and sphere, at the origin and 30 m off, two fifths of the pairs set close to a touch. At 9 angles of each cell, 7.8 million in
all: `D` outside its reading 0 times, a meeting in a cell told as holding none 0, a meeting off its cell's box 0. About 67 000 of the cells had zero
inside `D`'s reading. The check bites: with the slope halved, a third of the samples fall outside.
**2. A dropped branch is still `Missed`: holds, seen.** The 95 dropped branches at 1e-6: 95 `Missed`, 0 `Short`. On one wall's rulings alone, 190 of
190 `Missed`. The first seed dropped (`RA_FAULT=44`): 27 of 27 two-loop cylinder pairs panic. More: 101 dropped at 1e-9 and 248 at 1e-6 with another
seed, all `Missed`; three one-wall readings that were `Short` before are `Missed` now. The thin rod with branch 1 dropped, which the cone's rulings
told as `Short` (my F1), is `Missed` on both walls. `Missed` itself is read at one angle from the plain reading (`:3910`), so the slope cannot make a
false one.
**3. No pose read whole before runs out now: holds, seen.** Old and new reading side by side in one binary, on every section and on both walls: 110
readings at 1e-6, 116 at 1e-9, 268 at 1e-6 with the other seed, and 95 at 1.37e-12 before my time limit. None was lost and none took more cells. Five
that were `Short` close.

| run | cells before | cells now |
|---|---|---|
| 1e-6, seed 1 | 1 672 292 | 62 260 |
| 1e-9, seed 1 | 5 185 208 | 153 588 |
| 1e-6, seed 3 | 1 059 894 | 99 356 |

The thin rod closes in 20 550 cells on the rod's rulings, as claimed, and in 15 866 on the cone's. `a_thin_rod_beside_the_tangency_builds` is green
(599 s here, beside other work; the list says 433 s).

**My 300 cone poses: no change.** 377 s against 409 s before, and 3.7 s for the round twins, with the same verdicts. The probe does not carry its
sections, so the coverage is not on its path: that time is the pose's own sweep.

## MINOR
**R1. A wrong slope on a cone's rulings leaves the 48 rows I ran green, and it can hide a loss.** Seen. `:3769`, the term `C * q(a, a')`, which is zero on a
cylinder's rulings and not on a cone's. With it dropped, 48 lib rows (coverage, thin rod and drill, ruling, abreast) stay green. In my check `D` then
lies outside its reading at 191 000 of 972 000 samples (a cone's rulings against a cylinder, an elliptic cylinder and a cone), and ten true meetings
lie in cells told as holding none, which is a covered cell. The debug assertion that the two readings share a value (`:3778`) turned no row red
either. Halving the whole slope does turn the thin rod's row red.

## NOTE
**R2. An elliptic partner's squares are read as products.** Read, and seen to cost 4 cells in 99 356. `:3717` with `:3749`: the form's `q(w, w)` is
now `x.times(x)`, where the old reading took `x.square()`. Over a cell where `x` crosses zero the product reaches below zero and the square does not.
It is sound, and no pose got worse by it.
**R3. The rod's row does not hold the reading on the rod's rulings.** Seen. `crates/geom-brep/src/pair_section.rs:7444` asks `coverage_of_either`.
With the slope of a cylinder's rulings dropped the row stays green (by the cone's rulings, I infer), while the tracker row says that it closes "on the rod's
rulings". The run of 48 rows took 108 s then, against 14 s.

## Style
Exercised: Q2, Q3, Q5. The class: *a formula of three terms held by one pose, which needs only some of them*.
- **S1 (Q3, sure).** R1 is the one that matters. The row's named mutant removes the whole reading, and no row takes a term.
- **S2 (Q2, likely).** `:3751-3761`. A comment argues the mean value theorem beside code that no test checks against a value of `D`. The argument is
right.
- **S3 (Q5, unsure).** The tracker row's "no pose is known that does" (stops short on both walls) rests on the poses tried.

## Not checked
The whole suites; a sphere partner in a real section (the bound alone); the thin rod at 1.37e-12, whose sweep runs out of `ruling_cells` before any
coverage; the 1.37e-12 run past 95 readings. Probes: `probes-d/d2/`.
