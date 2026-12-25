# Two units: a loop's view states its ends without `from_computed`, then the method leaves the dual

Common brief: `briefs/implementer-common.md`, read whole. Parent (P1): `work/scalar/from-computed-claims-a-zero-tangent-at-a-dual.md`, its last two sections above all. Rule: `crates/geom-core/README.md` DL5.2.

**What is left.** Three places where a dual reaches `Real::from_computed`, which claims a zero tangent for a number that may move. Two are the ruling sweep's (`crates/geom-brep/src/pair_section/ruling.rs`, `Cell::new`), being built on `scalar/the-ruling-sweep-runs-on-the-value-channel`; leave them alone. The third is yours, and nobody has it: `crates/geom/src/curves/periodic_nurbs.rs`, `restated`. When the three are gone the method can leave the dual by type, and the P1 closes.

## Unit 1: `restated`

Row: `work/inlane/an-edges-parameter-ends-enter-a-carrier-piece-as-constants.md` (P2, INLANE's, a program that is not running; SCALAR takes this one site, says so on the row, and leaves the row open for its other sites). Its last section, "`restated`, read for a smaller fix", is what a lane found on 2026-12-24. It considered the caller's **moving** end alone, and found that the cut then has to move too.

**First, what is a view's end?** Answer it by its readers before you build, and send me the answer.

- List the callers of `PeriodicNurbs3::clamped_view` and `Curve3::clamped_net` in production, and for each what it reads: the curve between the ends, or the ends themselves, as the edge's own? Which keep the view, or a number off its ends, in something stored? At which of them can the scalar be a dual?
- Why is an end stated at the number that was asked for, and not at the cut's knot plus the turns, which is in `T` and needs no re-entry? Something compares the two by equality, presumably: what, and does it need the number in `T`, or only on the value channel?
- A cut inside the two-turn opening goes through `inserted`, which enters its `f64` as a **constant** (`from_f64`, owed to the same row). So the same view states its ends two ways, by where on the loop it lies. Whatever you choose answers for both, or says why not.

Then the choice. The ones I see, and there may be a better one:

1. **The end is the cut's knot plus the turns, at `T`**, and whoever needs the asked number gets it as an `f64` beside the view. No re-entry at all.
2. **The end is a place** (DL5.2: chosen to cut at; it claims a zero tangent; "not a `T` that a body can hold"), entered by `from_place`, if no reader takes it as the edge's end and none stores it. The place steps are a roster in `scripts/gates/from-computed-sites.sh`.
3. **The end and the cut in `T`**, as the row has it, in four steps. The largest, and right if some reader does want the edge's end with its motion.

Prefer the first that the readers allow. At `f64`, nothing moves by a bit, on views of a period other than 1 too, which the row says that nobody has measured. At `Sym`, count what moves. At a dual, a row that differences a restated view against its loop while the loop moves (two exist: `at_a_dual_a_clamped_view_reads_the_loops_derivative_wherever_it_is_cut`, `at_a_dual_a_whole_turns_shift_moves_with_the_period`), and one for the reader that you found most sensitive.

Branch `scalar/a-views-ends-are-the-loops`. Size S or M by the choice; tier SINGLE.

## Unit 2: the method leaves the dual

The draft on the parent row took `T: Real<Value = T>` at every generic call and found 38 lines, of which three are left. It also names what stands beside them: `Sym`'s own impl, and ten test lines behind a bound that a dual meets.

- Say first where the method goes: a bound at the calls, or a trait that only a scalar with no tangent has. **Which one makes the next misuse a compile error, and which leaves it to the gate?** The first is what the parent asks for. Read what `Certifies` and `Real::Value` already say before you add a trait.
- What the gate still has to hold afterwards, and what of it goes.
- `from_place` is **not** in this unit. A place claims a zero tangent by rule.
- The parent's table of marks and its counts are of 2026-12-24: 19 marked sites and 9 owed on main today. Bring it up to date. What is still owed and no dual reaches (`spline_trim`'s two, `RowAllowance::measured`) keeps its own row, and does not hold the parent open: say so on it.

Branch `scalar/from-computed-leaves-the-dual`, on unit 1, with the ruling sweep's branch merged in once that has a head. Size M, SINGLE. It closes the parent.

## Both

One PR each, a draft, its number and head to me as soon as it compiles and its own rows pass, without waiting for long runs. Before unit 1 merges: the fast sets of `geom`, `geom-brep`, `topo` and `sweep`; the periodic rows, slow ones too, at the default ε, 1e-6 and 1.37e-12.
