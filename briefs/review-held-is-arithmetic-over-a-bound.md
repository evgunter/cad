# Review: a bound that takes part in arithmetic is held as a bound

Common brief: `briefs/reviewer-common.md`. Verification follows `docs/prompts/ci-and-merging.md`: run what can tell you something. The frozen head and the PR are in your prompt. One PR in review (10923) stands on this type, so send your report as soon as its verdict and its MAJORs stand; what comes later goes in a second message.

Row: `work/scalar/lever-arms-read-as-f64-bounds-still-enter-lever-t.md`. Implementer's brief: `briefs/held-is-arithmetic-over-a-bound.md`; the decision it builds: `briefs/fork-bound/decision.md`, points 3 and 4. Rules: `crates/geom-core/README.md` DL5.2 and DL5.3; DESIGN `[scalars]`, `[tolerance.recourse]`.

**In one line.** What is computed from a bound and from readings at `T` goes into `Held<T>`, which leaves only as a margin or as an `f64` end, so no bound becomes a `T` again.

**Known.** `swept_along`'s site is open: the author is measuring whether its proofs at `Sym` hold with the lever at the reach, and puts the power of two back as a constant if one is lost. Give your view of it, and do not wait for it. `topo`'s source fence `the_link_decides_only_through_its_doors` was mended and not run again. `editor-core` reds at `mfkrh` under `per-op-postcondition` are main's.

## Claims to falsify

1. **No `T` comes out**, by any path: a trait's method, a `Deref`, a generic over `Arithmetic` that a caller instantiates at a `Real` and at a `Held` in turn, `Held::ends` fed back through a door that takes an `f64` and gives a `T`. The compile-fail rows hold the paths the author thought of.
2. **At `f64` nothing moves but the two things named** (`swept_along`'s lever, and the lever that an ill-conditioned turn reports). Compare the sites with the merge base over inputs that reach them, the arm gate, a crossing's arm, a wedge's turn, the sector charge, the pierce, `least_turn`: the operations and their *order* are claimed kept.
3. **At a dual nothing read the tangent that is now dropped.** Each value is claimed to have gone into a decision. Trace them: is any of the sites' numbers also stored, reported or handed on?
4. **At `Sym` an unknown becomes a node that a read takes at its number.** So a margin that was undecided may decide, or certify. That is the dangerous direction: find a site where the bound's number read at a member of the box is no bound over the box, and see whether the margin then certifies something false.
5. **A refusal that rests on a bound is open, and one that does not is final as before.** `Held` marks that a bound went in. Can the mark be lost (a `min` or `max` that picks the reading, a product by an exact zero), and can an all-reading refusal become open?
6. **The rounding reach is a constant and no bound** (`RoundingReach::at`). By DL5.2's own words, and at every caller?
7. **The table of one-sided sites is complete and right**: nine functions take a side that the bound does not show as an answer, as they did before. Two of them go on with it (`sectors::cut_ray`, `least_turn`'s pole). Check those two on the merge base and here, and look for a tenth.
8. **`least_turn`, `least_turn_selected` and `turned_onto` take `Lever<f64>`** where a caller had a `Lever<T>`. Does a caller lose a proof or a tangent it used?
9. **The rows would have caught it**: let a margin of a held number forget that a bound went in; let `bound` round down; read a reading's `T` where the value is meant; swap two operands at one site.

The style lane is the other half. There are now three ways for a bound to meet a margin (an allowance, a held number, two ends, the last in PR 10933): does each door's doc say when it is the one, in words that someone who writes a fourth kernel lane can follow? Is a trait `Arithmetic` beside `Real` worth its place?
