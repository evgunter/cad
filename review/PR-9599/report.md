# Review of PR 9599 — `oneround/span-projection` at `23b3c47084a49c1740c36508e2a20652850e7cb3`

Unit U9, `a-spans-projection-is-read-from-its-own-start-and-charges-nothing`.
Merge base read against: `819bd42a2`. Everything below is about the frozen
head only. No other review of this PR and no `analysis/` branch was read.

## VERDICT: NOT-MERGEABLE-AS-IS

Two reasons, either sufficient. (a) By the PR's own fit criterion the
one-line family does not fit main's floor over the session box (MAJOR 1), so
by the unit's merge-order rule this lands after the floor unit (PR 9580),
not before; against 32·u·D it fits with room. (b) `profile`'s collinear arm
loses a contract main kept, on input `profile` does not reject (MAJOR 2), and
the PR removed the rows that witnessed it instead of reporting it. Inside
the session box, at ε ≥ 1e-12, I found no wrong verdict anywhere.

## Findings

### MAJOR

**M1. The family's fit under main's floor is overstated; the PR cannot merge
before the floor unit.** `crates/geom-core/src/one_line.rs`,
`rows::the_readings_fit_under_the_admission_floor_across_a_kilometre_and_a_half`
(line 180) and the PR body's "0.544 of the floor at 1.5 km, fits to about
2 km". The row draws `a0` in ±500 m and the span scale log-uniform over six
decades, so far ends are almost never drawn. With the ends drawn anywhere in
the ±1000 m box and the farthest end between 0.75·reach and reach of `a0`,
the row's own measure (`spread`, line 153) exceeds the floor at every reach
tried. The true f64 error of the chain stays under main's floor (measured
exactly, below), so this is the instrument's enclosure width and not a wrong
read; but the criterion the PR states is the one that fails, and the box
diagonal is 3464 m, past the 2 km the PR claims. Confidence: sure.
DEMONSTRATED. Row lifted into `one_line::rows` (same `spread`, same
`direction`):

```rust
#[test]
fn review_the_family_over_the_whole_box() {
    for reach in [1500.0, 2000.0, 2500.0, 3464.2] {
        let mut rng = fuzz::start("review-one-line-box");
        let mut worst = 0.0f64;
        let mut n = 0;
        while n < 100_000 {
            let p = |rng: &mut fuzz::Rng| Point3::new(
                rng.range(-1000.0, 1000.0), rng.range(-1000.0, 1000.0), rng.range(-1000.0, 1000.0));
            let (a0, a1, b0, b1) = (p(&mut rng), p(&mut rng), p(&mut rng), p(&mut rng));
            let far = [a1, b0, b1].iter().map(|q| (*q - a0).norm()).fold(0.0, f64::max);
            if far > reach || far < 0.75 * reach { continue; }
            n += 1;
            let d = (a1 - a0).normalize();
            let got = on_one_line(unit(d), (a0, a1), (b0, b1));
            let real = on_one_line(unit(d.map(Interval::from)), /* the same ends lifted */);
            worst = worst.max(spread(got, real));
        }
        assert!(worst <= ADMISSION_FLOOR, "reach {reach}: {} of the floor", worst / ADMISSION_FLOOR);
    }
}
```

```
reach 1500   : worst spread 1.152 of the floor
reach 2000   : 1.408
reach 2500   : 2.048
reach 3464.2 : 2.304
```

True error of the census chain `len − (b0 − a0)·û` against exact rational
arithmetic, 40 000 draws per bin (`review/PR-9599/scratch-head.diff` holds the
Rust side; the exact side was a Python `fractions` script): 0.118 of the
floor at 300–450 m, 0.417 at 900–1500 m, 0.553 at 1500–2000 m, 0.780 at
2000–3464 m.

**M2. `profile`'s collinear arm now reads a definite gap as a touch on input
the crate accepts; main keeps its contract there; the witnesses were
deleted.** `crates/profile/src/seg.rs`, `collinear_overlap` (line 1857),
and the rows `the_collinear_arm_keeps_its_contract_on_the_real_overlap`,
`a_gap_read_apart_is_a_real_gap…`. The PR shrinks these rows from main's
ranges (coordinates to ±2e5 m, lengths `k` 10²–10⁴ grid steps) to ≤ 250 m and
re-words them "inside the session box", and deletes
`a_collinear_pair_a_hair_inside_the_band_edge_escalates`,
`a_shared_end_touch_is_read_only_past_the_overlaps_charge` and
`a_straight_continuation_straddling…`. But `profile` enforces no box
(`crates/profile/src/lib.rs:123`, "Nothing in this crate rejects geometry
outside the documented model size range"; `sugar.rs:1541` calls the box
"deferred"). With main's ranges put back, head fails the exact-contract row
and base passes it. Whether a later lift refuses such a profile at topo's box
check I did not verify; the reading itself is handed back by `profile` as a
decided `Touch`. The PR body says no verdict moves and does not mention
this. Confidence: sure for the flip, likely for its reach to a caller.
DEMONSTRATED. Main's ranges restored through env switches (diff in
`review/PR-9599/scratch-head.diff`, `R9599_FAR`, `R9599_EPS`):

```
R9599_FAR=1 R9599_EPS=1e-12 CAD_FUZZ_SEED=0x4 cargo nextest run -p profile \
  the_collinear_arm_keeps_its_contract_on_the_real_overlap
head: FAIL  read touch at a real overlap of -1.164e-11 m (ε 1e-12)        [gap > Kε read as touch]
      seeds 0x1..0x3: "read overlap at real 9.31e-12", "read disjoint at -6.85e-12",
                      "read touch at -4.01e-12"; at ε 1e-9: "read disjoint at -9.99967e-9"
base (819bd42a2), same seeds, 400 000 draws at ε 1e-12: PASS
head, in-box variant (R9599_BOX, lengths 300–900 m, 3 × 600 000 draws): PASS
```

**M3. A newly refusing class inside the box at the least ε.**
`crates/topo/src/census.rs`, `span_cmp` (line 5989) / `projected_overlap`
(line 6072), row `pm_census_ee_overlap`. Two collinear edges of 900–1500 m
that touch at one stored coordinate but do not share a point key: main reads
every one a touch; head escalates about a third of them at ε = ε_min. The PR
body says no class newly refuses. It is in the refusing direction, it does
not occur at ε = 1e-12 below 2 km, and across my overlap probes head refuses
far less than main overall (≈6000 of 40 000 against 27 077 at the same
setting), so the net is a gain; the claim as written is still false.
Confidence: sure. DEMONSTRATED (probe `review/PR-9599/census-probe.rs.txt`,
planted as `census::review_9599`, f64, 20 000 poses per cell):

```
                     ε = 1e-12                    ε = 1.974e-13
length          head            base          head                   base
100–300 m       —               —             20000 touch            —
300–450 m       20000 touch     20000 touch   20000 touch            20000 touch
900–1500 m      20000 touch     20000 touch   12910 touch, 7090 esc  20000 touch
2000–3400 m     19999 + 1 esc   20000 touch   not run                not run
```

### MINOR

**m1. No census row pins which end a projection is read from.**
`crates/topo/src/census.rs`, `collinear_overlap` and the `Span` it builds.
My mutant 10 (read both spans from `a`'s far end, `len + (b − a1)·dir`)
survives the whole topo fast set, 5346 of 5346. The geom-core row
`each_projection_is_read_from_the_first_spans_start` kills the same mutant in
`one_line`, but census does not call `one_line`. The unit's title is the
property with no census witness. Confidence: sure.

**m2. No pierce-named row reads a negative lever.**
`crates/topo/src/census/pierce_rows.rs`, `pierce_fuzz.rs`. Every pose puts
`p0` on the positive side. Mutant 8 (`t = r0/|lever|`) fails 55 body-level
tests and none whose name or module is the pierce; mutant 7 (lever decided
without `.abs()`) fails 163, of which 3 are pierce-flavoured body rows and 0
are in `pierce_rows`/`pierce_fuzz` fast rows. They are killed, but by
accident of other suites. Confidence: sure.

**m3. The shrunk test ranges stop well short of the claimed reach.** Census
misread row 3.5 km → ≤ 450 m; `gap_rows` 1e6 m → 200/400 m; the T-junction
row 2^40 → 512 m; profile rows 2e5 m → 200 m. The PR claims fit to ~2 km and
the box holds 3.4 km spans; nothing in the suite now draws a span past
~500 m except `kilometre_spans_read_their_ends_as_they_are`. Confidence: sure.

**m4. "Byte for byte main's" is false for the router's charge.**
`crates/geom-brep/src/curve_pair/pose.rs` (the two `bare-rounding: re-pose`
sites). Main summed `((P + n1) + n2) + n3`; head sums `P + ((n1 + n2) + n3)`.
The two differ in the last bit in 32 763 of 100 000 random draws (Python
replay of both orders). No verdict effect found or expected; the sentence in
the PR body should not say byte for byte. Confidence: sure.

**m5. The parent row is left describing deleted code as live.**
`work/oneround/site-rounding-charges-owed-a-re-posing.md` lines 47–49 and
276–278 still name `span_reach`, `span_charge` and `pm_census_span_precision`
as present charges. Confidence: sure.

### NOTE

**n1.** The unit's premise, "read from the origin of space", does not
describe `one_line` on main: main already projected from `a0`. In `one_line`
the PR deletes a charge and the reads built on it; only census's
`span_reach`/`Stretch` carried a world-origin term. The module doc and PR
body present both as the same change. Confidence: sure.

**n2.** The filed row
`work/oneround/a-quotient-by-a-decided-sine-rounds-past-the-floor-on-the-definite-arm.md`
states "fits no floor" from an analytic bound; it is not measured, and reading
end-to-line distances instead of the quotient is not weighed there.
Confidence: likely.

**n3.** One probe configuration (overlap misread, ε_min, lengths
2000–3400 m) was stopped at its time limit on rejection sampling and is not
part of any number above.

**n4.** The hosted run did not exercise the least ε anywhere, the closure
crates at ε 1e-6 / 1e-12, any slow set outside the kernel gate, `interval`,
the Python suite, the tools, or the demos. See C8.

## Claims

| | Claim | Result |
|---|---|---|
| C1 | no verdict moves | **falsified** — M2 (profile, out of an unenforced box: gap → touch), M3 (in box at ε_min: touch → escalation). In the box at ε ≥ 1e-12: no move found (executed, counts below) |
| C2 | each deleted charge's chain fits the floor | **falsified** as stated for `one_line` (M1: 1.15–2.30 of the floor by the PR's measure); the true error is ≤ 0.78 of the floor to the diagonal (executed). Pierce and validate chains: stands (executed) |
| C3 | the pierce re-posing is sound | stands (executed) |
| C4 | what stays charged stays as main | stands (executed) but for m4 |
| C5 | deletions are whole | stands (executed for the workspace grep and builds; read only for excluded roots and the wheel) |
| C6 | mutants | stands (executed): every kill the PR claims reproduced; own survivors m1, m2 |
| C7 | no door added to `geom_core::running`; nothing at f64 holds a rounding bound | stands (read only) |
| C8 | the hosted run | stands (read only): two reds, both main's known reds |
| C9 | merge order | **falsified** if the PR is to go before the floor unit; stands if after |

Detail.

- **C1, in the box.** Census overlap against an `Interval` oracle, 40 000
  poses per cell, head: 0 read none at a real overlap and 0 read overlap at a
  real gap, at ε 1e-12 (300–450, 900–1500, 1500–3400 m) and at ε_min
  (300–450, 900–1500, 1500–2000 m); about 6000 escalated per cell. Validate
  `gaps_apart`: 0 wrong of 20 000 at ε 1e-12 and ε_min up to 3 km. step-import
  fast set: head 449/449 at default ε, 1e-6 and 1e-12; at 1.974e-13 head and
  base fail the same 5. Sweep fast set at ε_min, time-boxed: 719 tests
  decided on both sides, 0 differ (17 fail on both).
- **C3.** 1500 poses at each of 3, 30, 300, 1000, 3000 m, ε 1e-12: wrong f64
  reads 4, 4, 0, 0, 0; all 8 have an exact height at the face's edge
  ≤ 3.7e-18 m and `interiors_meet(edge, that side)` reads `Some(true)` for
  8 of 8, so the edge–edge reading carries them; `Interval` wrong 0, refused
  367/460/617/688/764; placed fraction outside [0, 1]: 0. The undecided arm's
  placement is dropped by `Branch::carries`.
- **C4.** `gap_from_ends` and `reach_from_end` are md5-identical between base
  and head. Both router sites carry the marker; the gate
  (`scripts/gates/bare-rounding-allowlist.sh`) flagged my own unmarked
  scratch charges in `census.rs`, so it does see these files.
- **C5.** No reference to `span_charge`, `charged_cmp`, `SPAN_*`,
  `is_span_precision`, `LineSpanPrecision`, `SpanOverlap`, `PierceSpan`,
  `residual_charge`, `span_clear_as`, `span_reach`, `reported_rung` or the
  deleted `pm_census_*` rows in crates, demos, tools, benches, pncad-py or
  the Python stubs. Stale prose: m5.
- **C6.** geom-core: M1 (origin of space) killed by
  `each_projection_is_read_from_the_first_spans_start` — note the floor row
  stays green under it; M4 (charge off `apart`) killed by
  `a_point_inside…` and `spans_meeting_end_to_end…`; M9 (own, via far end)
  killed. topo: M2, M3, M13 killed by
  `pierce_fuzz::the_crossing_is_placed_only_on_the_levers_definite_arm`; M5
  by `kilometre_spans_read_their_ends_as_they_are` and
  `ends_that_are_one_point_read_as_one_point`; M6 by `kilometre_spans…`
  (one failure); M7 163 failures; M8 55; M10 survives.
- **C7.** `crates/geom-core/src/running.rs` is not in the diff. The only
  f64 rounding-bound arithmetic the diff adds is the router's relocated
  charge, marked and disclosed.
- **C8.** `test (kernel)`: default ε 13367/13368, the red is
  `geom-core enclosure_mints::every_variant_of_held_is_a_named_mint`; ε 1e-6
  and 1e-12 8903/8903 each. `slow set`: the red is
  `topo boolean::refusal_routes::offer_rows::every_withdrawn_tolerance_stays_withdrawn`.
  `gate ok` is red only through those. Closure job: 6364 passed, 1717
  skipped, default ε, fast set, change-filtered.
- **C9.** Spans in the box reach 3464 m. By M1 the stated fit fails from
  1.5 km on main's floor; against 32·u·D every measured figure halves (worst
  1.152 at the diagonal by the PR's measure, true error 0.39).

## Spec deviations

| Deviation | In the PR body? |
|---|---|
| Router charge kept locally behind a marker | reported |
| Sine-quotient row filed instead of fixed | reported |
| profile rows shrunk to the box and three witnesses deleted, with a contract lost outside it (M2) | SILENT (the shrink is described as a re-ranging; the lost contract is not stated) |
| Newly refusing class at ε_min (M3) | SILENT |
| Test ranges cut to ≤ 500 m against a 2 km claim (m3) | SILENT |
| Router sum re-associated (m4) | SILENT (stated as byte for byte) |
| Parent row not updated (m5) | SILENT |

## Style

Questions exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7. Q8 was **not** exercised:
`crates/topo/src/census.rs` is about 24 000 lines and I read the diff's
regions and their callers, not the whole file.

- **S1 (Q1).** `crates/topo/src/census.rs:5751`. `trait Closest` has one
  implementor left once `Stretch` is deleted, yet three functions still take
  `&impl Closest<T>` (5208, 5826, 11623). The trait existed for the pair it
  no longer has. Confidence: sure.
- **S2 (Q1).** `crates/topo/src/census.rs:374`. `Span.at` is now always
  `(0, len)` at every construction I found in the diff's reach; a field that
  holds one shape is carrying what `len` already says. Confidence: likely.
- **S3 (Q3).** `crates/geom-core/src/one_line.rs:180`. The floor row cannot
  fail on the property its name states: it stays green with projections
  taken from the origin of space (mutant 1) and its draws stay far from the
  1.5 km in its name (M1). Confidence: sure.
- **S4 (Q3).** `crates/topo/src/census/pierce_fuzz.rs:302` and
  `pierce_rows.rs:295`, `:422`. Every pierce pose has a positive lever, so
  the rows cannot fail on the sign handling they sit beside (m2).
  Confidence: sure.
- **S5 (Q4).** `work/oneround/site-rounding-charges-owed-a-re-posing.md:47`,
  `:276`. The row cites charges this change deleted as its premise for what
  remains owed. Confidence: sure.
- **S6 (Q5).** `crates/profile/src/seg.rs:2863`, `:3037`. The row docs
  promise a contract "inside the session box" for a crate that says at
  `lib.rs:123` it rejects nothing outside it; the reader is told of a
  boundary nothing holds. Confidence: sure.
- **S7 (Q5).** `crates/geom-brep/src/curve_pair/pose.rs:29`. The module doc
  still speaks of "its accounting" as the shared one-line accounting, which
  no longer exists outside this file. Confidence: likely.
- **S8 (Q6).** The deviation "rows re-ranged to the box" removes main's
  far-range coverage rather than splitting it into an in-box contract row and
  an out-of-box row stating what is now true there; as disclosed it is a
  loss of information, not an improvement. Confidence: likely.
- **S9 (Q2, Q7).** `crates/geom-core/src/one_line.rs` module doc. The prose
  argues the fit under the floor at length; the one row that would carry the
  argument samples a corner of it. I would have had the row draw the box.
  Confidence: sure.

## Rubric

| | Score | Evidence |
|---|---|---|
| Idiom and structure | 4 | A large net deletion that leaves `span_cmp`/`projected_overlap`/`pierce_span` short and readable; leftovers S1, S2. |
| Test quality | 2 | Claimed mutants all die, but the anchor has no census witness (m1), the pierce sign has none (m2), the floor row undersamples (M1), ranges were cut and witnesses deleted (M2, m3). |
| Doc and comment honesty | 2 | "Fits to ~2 km", "no verdict moves", "byte for byte" and "inside the session box" are each contradicted by a run above. |

## What was executed, what was only read

Executed:

- Mutants: 11 planted (1–10, 13), 8 of them on the full topo fast set or its
  33-test subset, 3 on geom-core's `one_line` rows; baseline topo fast set
  5346/5346 (569 skipped).
- Probes, head and base: one-line box family 4 × 100 000; exact-arithmetic
  error study 4 × 40 000; touch-without-key 7 cells × 20 000 on head, 5 on
  base; census overlap oracle 6 cells × 40 000 on head, 1 on base; validate
  gap 20 000 per cell; pierce 5 × 1500; profile exact-contract rows at main's
  ranges (head, seeds 1–4, two ε; base 400 000) and in-box (3 × 600 000).
- Suites: step-import fast set at four ε on head (449 each) and at ε_min on
  base; sweep fast set at ε_min, partial (head 1895 of 3051 run, base 723;
  719 compared).
- md5 of the two kept-charged bodies, base against head; the gate script on a
  tree with unmarked charges; the association replay (100 000).

Only read: the hosted run's logs (C8); `running.rs` and the f64 audit (C7);
the excluded roots, the wheel and the Python stubs (C5); editor-core at any
ε; the pristine head tree as a local build (my local builds carried
default-off scratch switches; the hosted run covers the pristine sha);
`census.rs` outside the diff's regions.
