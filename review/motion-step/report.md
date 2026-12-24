# Review: a rigid motion is made by a construction, and a product steps to its nearest rotation

Unit `a-rigid-motion-is-made-by-a-construction-and-a-product-steps-to-its-nearest-rotation`,
frozen head `1e9eded12e52a4a8c46d537483f676a704d604ec` (`oneround/motion-step`),
read as a diff against `ca18c0256e`. Full review.

## VERDICT

**APPROVE-WITH-FIXES.** No MAJOR. The step does what it says at `f64`,
`Dual64` and `Interval` in everything I could run, and base and head give
the same verdict on every moved body I built. The fixes are a missing
negative-side row for the exact arm (a planted mutant survives geom-core's
suite), one value-only read in the symbolic lane that the docs do not
own up to, stale sentences, and one silent change in editor-core.

## Findings

### MAJOR

None.

### MINOR

**m1. The exact arm reads one value of a symbolic form, and a re-valued chain built on it drifts.**
`crates/geom-core/src/linalg/rigid_motion.rs:685` (`nearest_rotation`) and `:703` (`permutes_axes`).
At `Sym` the arm is chosen from the factor's value where it was built, and
the choice is not recorded in the form. A product built where a factor's
value permutes the axes (a spin at θ = 0) is a plain-product form; re-valued
at θ = 0.3 it is an unstepped product, and a chain of them drifts linearly.
The page's "no chain drifts" and C3 ("the scalar value-only read is safe")
do not hold for a form read at a second value. `revalue` has no production
caller today and base kept bits in the same place, so nothing shipped
breaks; the claim is what is wrong. Confidence: sure. **DEMONSTRATED**
(probe rows below, `cargo test -p geom-core --lib review_probe::c3_sym -- --nocapture`):

```
C3 sym: built at θ=0,   re-valued at θ=0.3: 3/9 entries part from the build at θ=0.3
C3 sym: built at θ=0.1, re-valued at θ=0.3: 0/9 entries part from the build at θ=0.3
C3 sym chain of 10  built at θ=0,   re-valued at θ=0.3:   3.17u off its rotation
C3 sym chain of 10  built at θ=0.1, re-valued at θ=0.3:   0.46u
C3 sym chain of 100 built at θ=0,   re-valued at θ=0.3:  29.19u
C3 sym chain of 100 built at θ=0.1, re-valued at θ=0.3:   0.69u
C3 sym chain of 400 built at θ=0,   re-valued at θ=0.3: 123.47u
C3 sym chain of 400 built at θ=0.1, re-valued at θ=0.3:   0.73u
```

**m2. No row holds the exact arm to "every entry 0 or ±1".**
`crates/geom-core/src/linalg/rigid_motion.rs:703` (`permutes_axes`); tests `mint_rows`.
Mutant M2 widens the arm to "a factor has *any* entry exactly 0 or ±1" (so
every spin about a world axis skips the step). `cargo test -p geom-core --lib`
passes all 1041 with it planted. The arm is pinned only from the positive
side (permutation in, bits kept). The row at the end of this report reads
1.53u unmutated and 256.72u under M2. Confidence: sure (for geom-core's
lib suite; I did not run geom's or topo's suites against M2).

**m3. Stale sentences about a kept axis (C10).**
`crates/geom-core/src/linalg/rigid_motion.rs:2266-2271` (`from_aim_and_reference`):
"The axis is not re-decided … the axis the caller holds and the axis the
frame carries would differ in their last bits" — the door now divides the
aim by its length at a point scalar (`held::Axes::squared_about`, `:455`),
so they do differ, and C6 says so. Same class: `:2447` and
`crates/sweep/src/skin.rs:2710` ("aimed verbatim"); the `w()` accessor's
"or the aim the aim mints took". Confidence: sure for the first, likely
for the others.

**m4. The module's opening still tells the old story.**
`crates/geom-core/src/linalg/rigid_motion.rs:23-30`: "at `f64`, rigid up
to rounding" / "A motion ADMITTED at the `f64` door is rigid up to
rounding" opens the page, with a long `check_rigid` section before the
reader meets the rule this unit makes (every mint stores the nearest
rotation, within `MINT_UNITS`). A reader takes the witness framing as the
contract. Confidence: likely.

**m5. `a_turn_repeated_a_hundred_times_keeps_a_far_points_distance` tests less than its doc says.**
`crates/geom-core/src/linalg/rigid_motion.rs:6043-6064`. The doc promises
"the turn composed onto itself, and the frame it carries, each hold the
distance"; the body applies `transform_vec` a hundred times and composes
nothing and carries no frame. It is a row about one mint's rounding, not
about a product. Confidence: sure.

**m6. `a_moved_cylinders_axis_is_decided_along_its_caps_normal` cannot go red for the thing it names.**
`crates/sweep/tests/a_moved_cylinders_axis_is_decided_along_its_caps_normal.rs`.
The decision is taken at the band over a 5 m lever, so the axis and the
cap's normal would have to part by some thousands of units of roundoff
before it refuses; the only line that tells base from head is `parted > 0`.
It records that the bits part; it does not show the decision carries
weight. Confidence: likely.

**m7. A squared column left raw is caught only by a bit pin.**
Mutant M4 (`held::Axes::squared` stores `v` as computed) is killed by
`tests::to_affine_is_the_hand_spelling_bit_for_bit` alone; no row measures
the squared doors' columns against the bound for it. `every_mint_stores_a_rotation_within_its_bound`
(`:5822`) should have caught it and did not, since a raw cross of two
unit columns is already within 4u. That is true to the bound, but then
the bit pin is the only spec of that column. Confidence: likely.

**m8. The restated rows are looser than the ones they replace.**
The brick row restated 60×40 → 15×160 keeps tier 3 only at 40 and loosens
the reach to 2e-12 at 160; `a_stretched_lines_closed_form_rows_are_restated_not_dropped`
doubles its loop 400 → 800 to keep its premise; five mesh digests are
re-pinned; two rows move to nextest's slow set (among them
`a_chain_of_compositions_stays_within_the_bound`, `:6016`, the only row
besides `motion_rows::a_deep_composition…` that kills "compose left
unstepped", M6). Each is defensible alone; together the fast set's hold
on the step is thinner than the item says. I did not run the original
60×40 body on head. Confidence: likely.

### NOTE

**n1. Two doors store a caller's columns and are in neither door list (C1).**
`held::Axes::about_at_an_enclosure` (`:511`) stores a caller's `aim` as
`w` at an enclosure; `enclosed` (`:499`) and `carried` (`:538`) store what
the caller's closure or array holds. All are `pub(super)` and their
callers are honest today, so C1 stands, but the `held` doc (`:384`,
"with no arithmetic taken on them") and the README's list omit the first,
and `selected` (`:527`) and `relabelled` (`:598`) do take (exact)
arithmetic. Confidence: sure.

**n2. `f · f⁻¹` takes the exact arm without a permutation factor.**
`nearest_rotation` (`:685`) tests the product too; 12–19 of 2000 general
`f.compose(f.inverse())` products computed to an exact permutation and
were stored unstepped. Harmless (the stored frame is the exact identity),
but it is not what "a factor permutes the axes" says. Confidence: sure.

**n3. The step is sign-equivariant per column and not permutation-equivariant.**
Read for C6: two frames that shared `w` bit for bit before a general move
do not share them after it when their `u`, `v` differ (the step mixes
columns). I found no exact-comparison reader that this turns from "one"
to "two" (details under C6). Confidence: likely.

**n4. The bound is tight on paper.** My worst-case count for one step from
a product of two stored frames is about 3.5u against `MINT_UNITS = 4`
(`:316`); the worst I drew in 20,000 draws a door was 2.51u
(`squared_about` with an axis 64u off unit). Confidence: unsure of the
analytic figure.

**n5. `certified_endpoint_census::every_production_endpoint_read_is_counted_and_dispositioned` fails on head and on base** (`ca18c0256e`) alike; not this unit's.

**n6. Two sweep rows take over ten minutes at the least ε on head and on
base alike** (`a_spline_loft_mirrors_to_its_image`,
`every_surface_class_keeps_its_verdict_under_a_move`); see "What I executed".

## Per claim

| | Claim | Result |
|---|---|---|
| C1 | no frame stored by another door | **stands (read only)**, with n1; M1/M4/M5/M6/M7 planted raw stores were each killed |
| C2 | one step is enough | **stands (executed)** at `f64`: 17 doors × 20,000 draws, worst 2.51u; chains of 100 and 10,000, worst 1.58u. Measured only against the f64 oracle `polar_distances`, not in a wider float |
| C3 | the exact arm | **stands (executed)** at `f64` (24 signed permutations × 2000 frames bit-identical to the plain product; general products moved 1981–1983/2000) and at `Dual64`; **falsified** at `Sym` re-valued (m1) |
| C4 | derivative and form are the plain columns' | **stands (executed)**: 22 doors × 4 parameter values at `Dual64`, value bits equal f64's in all 88, derivative within 4.6e-10 of a central difference, sym(MᵀdM) ≤ 1.05e-15; `nearest_rotation`/`nearest_unit` keep the input derivative. Form by evaluation: executed at θ where no arm switches (0/9 entries differ), see m1 for where one does |
| C5 | `Interval` columns enclose | **stands (executed)** for enclosure: 14 doors, half-widths 0…1e-6, 6 members × 400 rounds, worst member outside 0 (1.00u on `aimed`, 0.31u on `squared`, both the f64 member's own rounding). Width against base: not run |
| C6 | a held axis no longer keeps its bits | **stands (read only)**: my own pattern (`equals_exactly|same_bits|is_exactly|restates|same_locus|one_line|to_bits`) over geom, geom-brep, topo, sweep, mesh, editor-core, step-import. Exact readers of directions: `topo/src/injective.rs` (`stated_parallel`, `one_stored_line`, `one_stated_conic`), `editor-core/src/mate/coset.rs` (`PartialEq`, tests and diagnostics), `sweep/src/skin.rs:2703`. None turns one carrier into two: lines move by `turn` (unchanged), conic twins by exact negation (kept by sign-equivariance, row executed), quarter-turned twins already read "two" on base |
| C7 | mirror, scale, shear cannot be spelled | **stands (read only)**: `Reflection`'s field is private, `MapScalar` is a projection, no public unchecked `UnitVec3` door, `check_rigid` refuses det −1. `reflected_by` mint rows executed |
| C8 | what moves | **stands (executed)**: 9 bodies × 24 moves (a mirror every fourth) × finish, three booleans, offset, fillet = 498 verdicts, identical between base and head at each of default ε, 1e-6 and 1.37e-12 |
| C9 | the tests | **falsified in part**: 8 mutants planted, 7 killed, M2 survives (m2); M4 killed by a bit pin only (m7); m5, m6, m8 |
| C10 | sentences nobody changed | **falsified**: m3, m4 |

## Spec deviations

- Doors from twelve numbers split to the next unit — **reported** in the item.
- `crates/editor-core/src/mate/value.rs`: the least turn's
  `renormalized(POSE_UNIT_NORM, band)` branch and its `degenerate()`
  refusal are gone — **SILENT**. The step makes it redundant at a point
  scalar; at a frame lane the old code already skipped it; but a refusal
  path was removed without a line saying so.
- step-import `decided_frame`/`snapped_frame` now go through
  `from_axis_and_reference`, which decides a length again on an axis that
  was already held — **SILENT** (unsure it changes any verdict; the
  recognise rows pass per the lane, I did not run them).
- The item's "base against head on STEP placements … sent to the
  orchestrator" is not in the built section — **SILENT** (unsure; it may
  have gone by message).

## Style

Questions exercised: Q1 (one spelling), Q2 (names), Q3 (structure), Q4
(comments say what is true), Q5 (tests), Q6 (dead weight), Q8 (docs
kept in step). Q7 not exercised. The three that matter most are marked ★.

- ★ **S1 (Q1).** `rigid_motion.rs:685` — every product door hand-supplies
  its `factors` slice (4 call sites), and `spun_onto` (`:1915`) builds a
  turn matrix whose only use is to feed the exact-arm check, a second
  spelling of the columns it already has. The class: the arm's premise
  is restated by each caller instead of being held by the product. sure.
- ★ **S2 (Q2).** `rigid_motion.rs:685,695` vs `real.rs:843,852` vs
  `sym/scalar.rs:841,849` — three layers each name a function
  `nearest_rotation` / `nearest_unit` with different signatures and
  different meaning (arm choice; the step; a posed node's evaluator). A
  grep lands on all three. sure.
- ★ **S3 (Q8).** The door list is hand-kept in the module doc, the `held`
  doc (`:384`) and the README; they already disagree (n1). likely.
- **S4 (Q1).** `UnitVec3::squared` and `Real::nearest_unit` are two
  spellings of divide-by-length; `held::Axes` has five near-parallel
  squaring doors (`:448-491`) that differ in which column is trusted. likely.
- **S5 (Q3).** `sym/scalar.rs:81-111` — `Posed` payload ranges are
  hand-numbered (6..8, 9..17) with the widths in a second match and no
  check that they do not overlap. likely.
- **S6 (Q6).** `held::Axes::aimed` (`:482`) at a point scalar computes
  and discards the caller's `v`. unsure.
- **S7 (Q1).** `sym.rs:5773` reuses the dot product's operand plumbing
  for the rotation's nine operands; at an exact base a product mints nine
  identity `Reading` nodes. unsure.
- **S8 (Q5).** `test_support::admitted`, the new
  `admitted_within_its_rounding`, and `Frame::admitted` are three
  near-names for three different things. likely.
- **S9 (Q4).** `turn`/`swing` docs still speak of kept/squared/poison;
  true of the `UnitVec3` family they describe, but beside the new rule
  they read as the frame's. unsure.
- **S10 (Q5).** Row docs quote measured figures ("200,000 draws read
  `1.4e-11` m", `:6048`) that no assertion holds. likely.

## Rubric

- **Idiom and structure: 4.** Private `held::Axes` makes the rule
  structural; the hand-supplied `factors` (S1) is the one soft joint.
- **Test quality: 3.** The mint row and the chain row are real; M2
  survives, M4 dies only to a bit pin, and three named rows (m5, m6, m8)
  say more than they test.
- **Doc and comment honesty: 3.** New text is careful; m1's claim is
  wider than the code, and m3/m4 are stale.

## What I executed, and what I only read

Executed (own target dirs, `Compiling geom-core` / `Compiling topo` seen;
base in a second worktree of `ca18c0256e` with its own target dir):

- geom-core fast set, head, default ε: 1575 of 1577 reported, 1574 pass,
  1 fail (n5, fails on base too); 2 slow-set tests not finished (killed
  by me after 240 s).
- geom fast set, head, default ε: 830 of 831 reported, all pass; the one
  left (`curves::fit::tests::the_banded_fit_reproduces_the_dense_solve_at_four_thousand_samples`,
  over 240 s) I stopped unfinished.
- Probes at `f64`/`Dual64`/`Interval`/`Sym`: 9 probe rows (C2 17 doors ×
  20,000; C3 48,000 products; C4 88 rows; C5 14 doors × 5 widths × 400).
- 8 mutants against `cargo test -p geom-core --lib` (1041 tests): M1
  `reflected_by` raw (killed), M2 arm widened (**survives**), M3 third
  column's correction dropped (6 fail), M4 squared `v` raw (1 fail, bit
  pin), M5 held axis not divided (killed), M6 compose unstepped (killed
  by two rows, one in the slow set), M7 `from_linear` unstepped (6 fail),
  M8 one off-diagonal correction dropped (2 fail).
- C8: 498 verdicts × 3 ε × 2 heads.
- The unit's sweep rows (13) on head: all pass at default ε and at 1e-6.
  At 1.37e-12: 11 pass; `a_spline_loft_mirrors_to_its_image` and
  `every_surface_class_keeps_its_verdict_under_a_move` were still running
  after more than ten minutes on head and on base alike (733 s and
  649 s) when I stopped them — **not finished at the least ε**.
- The unit's topo rows (31: `transform::`, mirror,
  `a_slit_pairs_after_a_general_turn`, `a_quarter_turned_seam…`) on head:
  pass at default ε, 1e-6 and 1.37e-12.

Read only: C1's door census, C6, C7, C10; step-import, editor-core and
mesh diffs and their rows; the README; geom's diffs.

## Rows worth lifting

Kills M2 (helpers: `units` = max of `test_support::polar_distances` over
`UNIT_ROUNDOFF`; `turn` = `RigidMotion::rotation(UnitVec3::squared(random), range(-7, 7))`):

```rust
#[test]
fn a_chain_of_turns_about_a_world_axis_stays_within_the_bound() {
    let mut rng = fuzz::start("rigid_motion::mint_rows::world_axis_chain");
    let mut worst = 0.0f64;
    for _ in 0..4 {
        let mut m = turn(&mut rng);
        for k in 0..10_000 {
            let axis = [UnitVec3::exact_x(), UnitVec3::exact_y(), UnitVec3::exact_z()][k % 3];
            let spin = RigidMotion::rotation(axis, rng.range(-7.0, 7.0)).unwrap();
            m = if k % 2 == 0 { m.compose(spin).unwrap() } else { m.carried_by(spin) };
            worst = worst.max(units(&m));
        }
    }
    assert!(worst <= 4.0, "a chain of turns about world axes drifts: {worst:.2}u");
}
```

Shows m1 (inside `geom-core`, `Sym<f64>`):

```rust
#[test]
fn a_form_built_on_the_exact_arm_is_read_at_a_second_value() {
    use crate::sym::{revalue::revalue, with_session};
    use crate::{ParamSymbol, Sym, SymBudget};
    type S = Sym<f64>;
    let budget = SymBudget { max_terms: 64, max_degree: 8 };
    let p = ParamSymbol::new(1);
    let build = |theta: S| -> Vec<S> {
        let c = |x: f64| S::from_f64(x);
        let spin = RigidMotion::rotation(UnitVec3::<S>::exact_z(), theta).unwrap();
        let f = RigidMotion::rotation(
            UnitVec3::squared(Vec3::new(c(0.3), c(-0.7), c(0.2))), c(1.234)).unwrap();
        let l = spin.compose(f).unwrap().linear();
        vec![l.c0.x, l.c0.y, l.c0.z, l.c1.x, l.c1.y, l.c1.z, l.c2.x, l.c2.y, l.c2.z]
    };
    let (revalued, _) = with_session(budget, || {
        let built = build(S::param(p, 0.0));
        let env = |s: ParamSymbol| (s == p).then_some(0.3);
        built.iter().map(|x| revalue(x.node(), &env)).collect::<Vec<_>>()
    });
    let (fresh, _) = with_session(budget, || {
        build(S::param(p, 0.3)).iter().map(|x| x.value()).collect::<Vec<_>>()
    });
    // Today: 3 of 9 entries differ.
    for (a, b) in revalued.iter().zip(&fresh) {
        assert_eq!(a.map(f64::to_bits), Some(b.to_bits()));
    }
}
```
