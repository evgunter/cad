# Review of PR 11485 at 4813f7a0ae8

**Verdict: APPROVE-WITH-FIXES.** 0 MAJOR, 4 MINOR, 6 NOTE.

The core fix is right. I tested it on random inputs that the PR's tests do not use, and found no wrong derivative at `Dual64`, `Dual64x4` or `Dual<Interval>`. The four MINORs are:
- one false claim in the body, at `Sym` over a dual;
- a sweep that missed live members of the same class;
- a filed row ranked P1 whose reachable effect is rounding;
- no test at `Dual<Interval>`, where a planted unsoundness survives.

The probe source is kept at `/tmp/claude-0/s/196687540365/scratchpad/rev11485-zz_probe.rs`. It needs a `[[test]]` entry in `crates/sweep/Cargo.toml`.

## Findings

### MINOR 1. "Values are unchanged at every scalar, bit for bit" is false at `Sym` over a dual
- **Where:** `crates/geom-core/src/sym.rs` `moving_as`; `crates/sweep/src/skin.rs:1226-1230` and `:1427`; the PR body. DEMONSTRATED. Confidence: sure.
- **Scenario:** `skin` at `Sym<Dual64>`, five unevenly spaced quadratic sections, weights `1, 0.8, 1`, section 1's weights moving.
  - 3 of 15 output weights part from the plain skin's: `0.9999999999999999` twice for `1.0`, and `0.7999999999999997` for `0.8`.
  - 10 of 45 coordinates part as well.
- **It is new in this PR.** With `by` emptied in the same tree, which restores the old behaviour, 0 weights and 0 coordinates differ.
- **Why it matters:** this is the "change of kind" that `skin_with`'s own doc warns about, a solved weight an ulp off `1.0`. That doc now says that such a row "keeps the lane's values", and still says that its weights are "never a solved value".
- **What limits it:** `locate.rs` does disclose that "`Sym` over a dual is `read` whole". I found `Sym<Dual>` named only in tests and docs, with no production build at it. So correcting the body and the skin's doc would do.

### MINOR 2. The sweep missed live members of the class, and a tracked row says that they cannot happen
- **Where:** `crates/geom-brep/src/edge_nurbs.rs:1708` (`row_end_weights`), and `crates/geom-brep/src/pcurve_cache.rs:11535` (`arc_rim_normal_weight`) and `:11554` (`one_value`). `row_end_weights` is DEMONSTRATED; `arc_rim_normal_weight` is BY-INSPECTION. Confidence: sure.
- **Scenario, `row_end_weights`:** it drops an arc rim image's `ends` where the end weights are equal in value. I took a quarter-arc wall with weights `1, cos(π/4), 1`, the last end weight moving at rate 1, and read `arc_rim_candidates(..)[0].eval(t).x`:

| t | tangent at `Dual64` | central difference |
|---|---|---|
| 0.3 | 0 | −0.0803 |
| 0.8 | 0 | −0.1250 |
| 1.2 | 0 | −0.0928 |

- **Scenario, `arc_rim_normal_weight`:** it answers `w1/w0` for `w1/√(w0·w2)`. The tangent in `w0` is twice the right one, and the tangent in `w2` is dropped.
- **Why the sweep missed them:** the body's pattern is `plain_constant`, `point_value`, `stated_point`, `eq_bits` and `same_content`. These sites read `is_exact_zero`, as do these siblings:
  - `Ray::start_point`, `from_start` and `past_start` (`crates/geom/src/curves.rs:1101-1133`). DEMONSTRATED: a start of value 0 moving at rate 1 gives `deriv: 0.0` at all three.
  - `profile`'s `bulge_leg`, and `Tube::new`.
- **The tracker:** `work/onehome/exact-zero-shortcuts-that-can-drop-a-dual-derivative.md` (P2, open) lists most of these. It files the three weight sites under "Cannot drop a derivative", because held weights "are points in every channel". This PR's premise, and the probe, contradict that. The PR should correct the row and cite it from the body.
- These defects are on main already and need not be fixed here.

### MINOR 3. The P1 row overstates what can be reached
- **Where:** `work/pcert/a-stretched-image-keeps-a-moving-coefficient-unstretched.md`. DEMONSTRATED for the stretch factor. Confidence: likely.
- `Pcurve::stretched`'s production callers are both in `topo::transform` (`:797` through the cache row, `:824` directly). There `k` is the length that `UnitVec3::through_isometry` divides by, which is 1 for every member up to rounding.
- **Measured:** 50,000 chains of 12 rotations, each at unit rate. The largest `|dk|` was 1.2e-14. There was no case of `k == 1` with a nonzero tangent, since `kept_or_squared` returns the constant one where it keeps the bits.
- So the second site ("a stretch that is 1 in value and moves") did not occur. The first site's error in production is about `|k − 1|`.
- The row's arithmetic at `k = 2` is right, but only tests pass such a `k`. The row should say so and be ranked lower; `work/README.md` allows for an effect that "was measured and is small".

### MINOR 4. Nothing tests either construction at `Dual<Interval>`, and a planted unsoundness survives
- **Where:** `crates/geom-brep/src/nurbs_iso.rs`, `whole_collapse`'s hull over spans. DEMONSTRATED. Confidence: sure.
- **Fault planted:** `rows.take(1)`, so that a box of `u` astride a knot reads the first span's tangent alone.
- All 12 `nurbs_iso` tests stay green. My probe counts 6,779 tangents outside their boxes under it, and 0 without it.
- `whole_collapse` hulls the spans itself, so this is new code with no test.

### NOTEs
1. **The skin test's slot assertion cannot catch a slot mix-up.** `skin.rs`, `a_constant_weight_row_moves_with_one_sections_weight`.
   - I planted `moves.fill(true)` in `Dual::moving_as`, so every slot reads `read` once one moves. The test stays green, because the points hold still and both tangents are 0 in a still slot.
   - Its doc claims "a still slot among them". With moving points the fault shows at once (my probe goes red).
   - The geom-core door test should catch it, since it expects `[1, 20, 3, 40]`; I did not run it. DEMONSTRATED for the skin, sure.
2. **"A solve refuses on the parameters alone" is not true.** `skin.rs`, the "Unreached" comment. `interpolate_columns_held` also refuses `NonFinitePoint` on the data, and the weighted rows hold `p·w`, which can overflow where `p` does not. The answer there is a poison tangent on every moving row, so it is loud. BY-INSPECTION, sure.
3. **The tangent can be unbounded where the value is not.** On a net constant along `u`, `exact` divides by nothing, while `whole_collapse` divides by an enclosure of `Σ Nᵢwᵢⱼ`. DEMONSTRATED, sure:

| `u` box (quarter knots, astride a knot) | value width | tangent width |
|---|---|---|
| ± 0.1 | 7.5 | infinite |
| ± 0.05 | 3.5 | 53 |

   At ± 1e-3 both widths are ordinary. It is still an enclosure, but neither doc mentions it.
4. **`moving_as`'s precondition is stated and not checked.** "`exact` and `read` are one function of everything while `by` holds still" has no debug check, and an incomplete `by` silently drops a tangent. Both present callers are complete. BY-INSPECTION, sure.
5. **A closed row still names the old door.** `work/msolve/a-mate-charts-aligned-test-at-a-dual-reads-every-slot-and-selects-by-tangent.md:67` names `SolveScalar::read_exactly`. The MSOLVE log covers it. Sure.
6. **No hosted run covers this head.** On the frozen commit only `change filter`, `merge ref` and `gate ok` ran, and every test, lint and interval job was skipped. `gate ok` there shows nothing about the tests. The body's evidence is local, and it says so. Sure.

## The seven claims

1. **Falsified at `Sym` over a dual (MINOR 1). Held elsewhere that I tested.**
   - `Dual64` and `Dual64x4` matched the plain build bit for bit on 332 random skins and 600 random iso rows.
   - `f64`, `Interval` and `Probe` hold by inspection, as does the mate solver.
2. **Held.**
   - Skins: 2 to 7 sections, u-degrees 1 to 4, v-degrees 1 to 4, uneven knots, all weights moving, and points moving in half the cases. The worst relative error against central differences was 4.2e-10. With the fix disabled it is 1.0.
   - Iso rows: all three cases, `u` moving too, boundary-side parameters and interior knots included. The worst was 2.2e-14 against the surface's tangent, and 2.1e-9 against central differences away from knots. With the fix disabled it is 0.81.
   - A net constant along both directions was one third of the iso cases.
3. **Held at the dual.**
   - K-slot builds equal the one-slot builds bit for bit on every case above.
   - `by` is complete at both callers: `exact` ignores only the other weights.
   - `-0.0` reads as still, and a NaN tangent as moving.
   - A nested dual does not compile, since `KinkJacobian` is implemented for `f64` and `Interval` alone, so the old nested arm was dead.
   - `Sym` over a dual gives up the slot-wise property, which its doc says.
4. **Held.**
   - Iso rows: 1,200 boxed rows, 878 of them on nets where the box is laid astride a knot, sampled at 9 members each. No value or tangent fell outside its box.
   - Skins: 78 boxed skins, none outside. The other boxed skins were refused by `skin`, and I did not look into why.
   - NOTE 3 is about width, not soundness.
5. **Held, by inspection.** The new `Dual` arm equals the old at every inner scalar that compiles. `Sym`'s probe of the inner door answers as `holds_a_tangent` did.
6. **Falsified (MINOR 2).** I searched for `is_exact_zero`, `value_channel() ==`, `== 1.0`, `to_bits()` equality, `one_value` and `Sign::Zero` arms.
   - One more to look at (unsure): `cylinder_rim_axial` (`pcurve_cache.rs:15233`) replaces in-band `a` and `b` by `T::zero()`, tangents included. It comes from a decision, not a value test.
   - `averaged_knots_in`'s merge also drops held values, and is already tracked.
7. **Partly.**
   - The two CURVE rows read accurate and fairly ranked. I checked their cited readers by reading.
   - The PCERT row is overranked (MINOR 3).
   - The tests can go red. Planted and caught: `by` without section 0; the weight channel's tangent dropped; `whole_collapse`'s scale fixed at one; `by` as row 0 alone; the fix disabled in the skin.
   - Planted and not caught by the two constructions' tests: the span hull (MINOR 4); slot mixing (NOTE 1); and `Interval::moving_as` answering `read`.

## Deviations
- **Reported in the body:** the split into two PRs; what is left for the second; suites not run.
- **Silent:** the `Sym<Dual>` value change; the sweep leaving out `is_exact_zero`; the existing P2 row on the same class.
- Against DL5.3 I found no conflict. The selection still reads the value, and `moving_as` branches on a tangent only to choose a tangent. No ratified text is changed.

## Rubric
- **Idiom and structure: 4.** The two doors sit in the right crate and are declared per scalar, but the collapse is now written twice.
- **Test quality: 3.** Real central differences, and five of the planted faults go red. There is nothing at `Dual<Interval>`, and the skin's slot check is vacuous.
- **Honesty of docs and comments: 3.** Limits are mostly stated. "Every scalar, bit for bit", "a solve refuses on the parameters alone" and the P1 row's reach are not right.

## Style

Questions exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7, Q8. The three that matter most come first.

1. **Q1. `whole_collapse` is a second copy of `interior_iso_u`'s loop** (`nurbs_iso.rs:99-140` against `:215-277`). Span walk, basis, weighted sum and hull are all written again. The first uses a `for` with `continue`, the second `flat_map` and `filter_map`. The untested hull is in the copy. Sure.
2. **Q4. This PR invalidates a premise cited elsewhere.** "A held weight is a point at every scalar", so its derivative is zero, is used by `one_value`'s doc (`pcurve_cache.rs:11549-11553`) and by the ONEHOME row. A weight can be a point and move. Search for "held weight" for others. Sure.
3. **Q7. `Sym` learns whether its scalar has a tangent by passing a closure that sets a flag** (`sym.rs`, twice). It replaced a named `holds_a_tangent()`. Asking a door by its side effect is harder to read, and an inner impl that ran `read` for another reason would change the answer. Likely.
4. **Q1. `Dual::moving_as` with every slot moving is `Dual::read_exactly`**, and the point scalars now state two identical bodies each. The two could be one door and a mask. Likely.
5. **Q2 and Q7. `moving_as`'s contract lives in prose**: what `by` must hold is known only to the caller, and nothing ties it to what `exact` ignored. NOTE 4 is the consequence. Likely.
6. **Q7. `skin_with` allocates a `by` vector per row, and `Dual::moving_as` a mask per control point**, the first at `f64` too, where nobody reads it. Probably cheap. Unsure whether it matters.
7. **Q2. `skin_with`'s doc keeps growing by one section for each change.** The new paragraph sits after "never a solved value", which it qualifies, and a reader who stops there has the old rule. Likely.
8. **Q5. The iso doc says that "the row carries weights `1.0`"** in the case constant along `v`. At a dual those weights now move, which is said only two paragraphs later. Likely.
9. **Q3. No test pins the door at `Interval`**: `read` not running is checked at `f64` alone. The class is a claim "at every scalar" tested at one. Sure.
10. **Q8. Explicit link targets inside running prose** (`mate/solve.rs:457`, `mate/value.rs:3716`, `eval/mod.rs:5708`) make long lines that an import would avoid. Sure, and trivial.

## What I ran
- One probe binary in `sweep`: random skins, random iso rows, `Sym<Dual64>`, box widths, `Ray` and the stretch factor, and the arc rim.
- Seven planted faults plus "fix disabled", against the PR's own skin and iso tests and the probe.
- The required docs, the row, the PR and its comments. There are no comments.

## What I did not check
- geom-core's door test under my faults, and any mate solver test. Claim 5 rests on reading.
- Knots that move, in either construction.
- A whole body built at a dual through either construction.
- The second PR.
- `one-stored-point…` and `a-cells-weight-form…` were read, not run.

My worktree and target directory are removed. Nothing was posted or pushed.

