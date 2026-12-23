# Review of PR 9842 — `oneround/spline-tube-check` into `oneround/ev-definite-sign`

Frozen head `ef6b94220bdbd9145caf2e820db8162085769580`, diffed against the
merge base `1b154ccd05a6c45f7f451d98bb5fa63a251e9e53` (7 files, +295/−10).
Nothing later than the frozen head was read. The PR had no comments or
review threads when read.

## VERDICT

**APPROVE-WITH-FIXES.**

The change is two rows, a slow-set line, doc text and two work items; no
executable line of `src/` changes (checked by filtering the diff). The two
rows are sound and each fails for its own reason. One claim the PR writes
into a doc comment and its body, that `ContactContrary` is unreachable for
an `Intersection` through `EdgeCurve::certify`, is false and is
demonstrated false below (M1). The spline row is weaker than the body
says: three of the brief's named mutants survive it (m1).

## Findings

### MAJOR

**M1. `ContactContrary` is reachable for an `Intersection` through
`EdgeCurve::certify`; the doc and the body say it is not.**
`crates/geom-brep/src/certify.rs`, doc of unit test
`a_contrary_contact_refuses_the_certificate` (:12316–12323), and the PR
body's account of why that row "reads `edge_contact` alone".
DEMONSTRATED. Two planes crossing along x at a small angle θ, with a
carrier line that lies in plane 1 and runs square to the crossing line,
certify-refuse with `ContactContrary { crossing: false }` at `f64` and at
`Interval`, for (θ, length) ∈ {(1e-6, 1e-3), (1e-7, 1e-2), (1e-5, 1e-4),
(1e-3, 1e-6)} and reach 1 and 100. The same line run along x certifies.
With `edge_contact` switched to return `Ok` the square line certifies
`Ok` at both scalars, so the Contrary arm is the only thing refusing it
(a closed-form carrier gets no limb 3). The doc's argument compares the
contact reader's `(N₊×N₋)·C′` with the samples' `|N₁×N₂|`; those are
different quantities, and here the samples' sine (θ, levered) is definite
while the reader's triple product is zero over the whole edge. No row
pins this refusal at the certificate. Confidence: sure.

Witness (lifts into a row as written):

```rust
let p1 = Surface::Plane {
    frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
};
let p2 = Surface::Plane {
    frame: geom::Frame::new(
        Point3::origin(),
        Vec3::new(0.0, -theta.sin(), theta.cos()),
        Vec3::unit_x(),
    ),
};
// in p1, square to the crossing line (the x axis)
let line = Curve3::line(Point3::origin(), geom::stated_direction(Vec3::unit_y()));
// EdgeCurve::certify, kind Intersection, span (-len/2, len/2), witness at the
// middle, reach fixture_lever(1.0), theta = 1e-6, len = 1e-3:
//   Err(ContactContrary { crossing: false })   at f64 and at Interval
// the same with Vec3::unit_x() as the line's direction: Ok(())
```

Command: `cargo nextest run -p geom-brep --test all --ignore-default-filter
-E 'test(/zz_probe_9842::p_contrary/)'` on a probe module holding the
above (not committed); output per case
`theta=1e-6 len=1e-3 reach=1: f64 Err(ContactContrary { crossing: false }) interval Err(ContactContrary { crossing: false })`,
and under the `edge_contact → Ok` mutant `f64 Ok(()) interval Ok(())`.

### MINOR

**m1. The spline row survives three of the named mutants.**
`tests/an_intersections_crossing_between_samples_is_read_over_its_span.rs`,
`a_spline_edge_through_a_turn_between_its_samples_refuses_on_its_tube`.
Planted in `ssi/certify.rs` and run against the two new rows: the tube's
Zero read as clear — SURVIVED; each window's bound taken at its centre
only — SURVIVED; one box of the chain left unread — SURVIVED; the first
straddling box dropped — SURVIVED. Cause, from a trace of the ladder: at
the narrowest rung three of the eight windows straddle though one holds
the turn (enclosures are read over chart cells, about 10× loose), and
the wall's turn sits exactly on the dyadic chart line u = 0.5, where the
centre-only mutant still straddles by rounding (lo ≈ −1.9e-14). The
mutants are caught elsewhere (96 `ssi::certify`/`edge_nurbs` unit rows:
zero-as-clear 3 red, centre-only 3 red, skipped box 2 red), so this is a
weak row, not an unguarded path. Confidence: sure.

**m2. `on_the_tube` accepts refusals the row is not about.** Same file,
`on_the_tube` (:149–159). It matches any
`Escalated { check: TransversalityTube, .. }` without reading the
predicate, so an invalid margin or an in-band clearance at the tube
would pass as "the straddle"; and its `TubeStraddles` arm is exercised by
neither lane (both lanes return the escalation with predicate
`ssi_tube_transversality_straddle` at both scalars).
`ssi::certify::tube_enclosure_undecided` exists to pin the cause.
Confidence: sure.

**m3. The filed issue places the k = −½ ruling at the wrong parameter.**
`work/splice/a-two-chart-tube-refuses-a-clean-span-where-its-wall-crosses-elsewhere-on-the-chart.md`
:22, "For `k = −½` the flat ruling is at `t = ⅔`". It is at chart
u = ⅔, which is carrier t = 0.7: at k = −0.5 the spans ending at 0.7
refuse with a tube straddle in both lanes. The rest of the issue's
table reproduces (k ∈ {−1, −0.5, −0.01, 0} refuse a clean span with
`TubeNotOneArc { rungs: 20, .. }` in 3–5 s while plane × wall certifies;
k ∈ {0.01, 0.1, 0.5} certify). Confidence: sure.

**m4. The NURBS × NURBS half has no control on the same wall.** Same row.
Because of the filed issue the two-chart lane refuses every clean span
of the k = −1 wall, so its control is on another wall and the through-turn
case is told from a clean one only by the refusal's kind, which m2 shows
is matched loosely. Confidence: likely.

**m5. The leaning-cylinder witness is not recorded where the body says
it was handed.** The body and the closed lever item say the witness was
handed to
`work/embedsmooth/an-unread-edge-is-left-unmarked-not-refused-at-rest.md`;
that file is untouched by the PR and does not hold it. The witness
itself reproduces (below, C7). Confidence: sure.

**m6. "`map_isometry` is the one caller" of `carried` is wrong.**
PR body; the sentence also stands in `certify.rs` :4409 (not this PR's
line). `topo::session_box::placed_edge` (:411) calls it too, for a
transient read. Confidence: sure.

### NOTE

**n1.** A closed-form carrier on an analytic pair has no limb 3 at all
(`edge_nurbs::analytic_edge_limbs`), so `edge_contact` is its only
reading over the span. The PR's doc now says so correctly; M1 is one
consequence. Confidence: sure.

**n2.** Hosted CI had not run when last read: of the head's check runs
only `change filter` and `merge ref` had completed with success;
`lint`, `test (kernel)`, `slow set`, `mesh budget meter` were queued and
`closure tests` in progress. Nothing hosted is evidence either way.

**n3.** Local fast set: one red row outside the diff besides the roster row,
`curve_pair::pose::window::oracle::each_window_reading_holds_on_a_dense_distance`,
a fuzz row on a drawn seed (`CAD_FUZZ_SEED=0x208ab4352b7956aa
CAD_FUZZ_EFFORT=1`, "ε 1e-12: 1 readings contradicted … draw 33 f64:
Recedes"). The PR changes no executable line, so it is not this PR's;
it is worth a file of its own. Confidence: sure it is not the PR's.

**n4.** The three door probes the table names as unchecked (different
geometry under a remapped key; mirror on a spline chart; a non-rigid
`carried`) were read, not executed.

## Per claim

- **C1** (the table is complete; the unchecked doors) — stands (read
  only). `EdgeCurve` is built only in `holding()` and one unit test, its
  fields and `NurbsLane`'s are private, `topo`'s doors go through
  `policy_lane`; `attach` remaps keys after certifying against the new
  charts; `revert`'s mirror is the identity on an `Intersection`. m6.
- **C2** (each tube covers the whole span) — stands (read; one trace
  executed showing 8 windows covering the whole t-span at every rung).
- **C3** (each new row fails for its own reason) — stands (executed) for
  three mutants: `edge_contact → Ok` kills the Villarceau row; a
  straddle read as clear and the ladder cut to its first rung each kill
  the spline row. Falsified for the three mutants of m1.
- **C4** (`on_the_tube` accepts no other refusal) — falsified in the
  small: m2.
- **C5** (the two-chart control and the filed issue, P3) — stands
  (executed); m3 is an error in the issue's text. P3 is fair: a refusal
  of a clean span, never a wrong certificate.
- **C6** (`ContactContrary` unreachable) — **falsified** (executed): M1.
- **C7** (the leaning-cylinder witness and its doors) — the witness
  stands (executed): plane z = 0 × unit cylinder leaning γ, the anchored
  ellipse over (−1e-4, 1.5e-4) certifies at γ ∈ {1e-10, 1e-8, 1e-6,
  1e-4, 1e-2}, `f64` and `Interval`. No door found that mints it:
  `topo::union` both orders and `topo::subtract` of a slab with the
  leaning cylinder, three wall arrangements, γ from 1e-4 to 1e-10 (about
  45 attempts) all escalate in the Boolean's coincidence and side
  readings; γ = 1e-2 builds honestly transverse edges. Not tried: split,
  a revolved or extruded leaning wall, STEP import. No MAJOR found here.
- **C8** (docs say what the code does) — stands (read) apart from M1 and
  the style items.
- **C9** (nothing accepted or refused changes; no f64 rounding bound) —
  stands (executed): the `src/` diff filtered to non-comment lines is
  empty; `scripts/work.py lint` passes.
- **C10** (the run) — local: stands (executed), counts below. Hosted:
  not run (n2). `recourse_roster::every_decided_name_is_read` is red here as on
  main; the one other red row is n3.

## Spec deviations

- `ContactContrary` "unreachable" — stated in the body, and false (M1).
- The witness "handed to" the embedsmooth item — stated, not done (m5).
- NURBS × NURBS control on a different wall — reported in the body, with
  the issue filed.
- The spline row's slow-set time is recorded as 3.8 s; measured here
  3.0–4.2 s across the three tolerances. Consistent.
- SILENT: none found.

## Style

Questions exercised from `docs/prompts/reviewer-style-lane.md`: Q1
(duplication), Q2 (names), Q4 (comments and docs against the code), Q5
(time-bound wording), Q7 (tests read as specifications). Q3, Q6, Q8 had
nothing to bite on in a diff with no executable `src/` line.

- s1 (sure, Q4) `crates/geom-brep/src/certify.rs:928–929` — "one in
  band, as a crease or touch is that leaves the band only short of an
  end" does not parse on a first read.
- s2 (sure, Q5) `certify.rs:931` "its refusal is ratified and waits" and
  `:3013` "refuses nothing yet" are status in a doc comment; they go
  stale the day the refusal lands.
- s3 (sure, Q4) `certify.rs:12316–12323` — the reachability argument;
  see M1.
- s4 (likely, Q1) the new test file's `certify` helper (:28) is the
  eleventh `fn certify` among `crates/geom-brep/tests/*.rs`, and
  `bilinear` (:114) the fifth; each suite carries its own.
- s5 (likely, Q7) the spline row's doc (:161 on) says the turn is "at
  `t = 0.5`" and the span `[0.42, 0.61]`; it does not say the turn was
  put on a chart cell line, which is what m1 turns on.
- s6 (unsure, Q2) `on_the_tube` names where the refusal came from, not
  what it was; `refuses_on_a_tube_straddle` would match what the row's
  title promises once m2 is met.
- s7 (sure, Q4) the filed issue's `t = ⅔` (m3).
- s8 (unsure, Q5) `.config/nextest.toml:1687` records a single timing
  ("3.8 s") where the body reports a range.
- s9 (likely, Q7) the Villarceau row asserts one span through the touch;
  a sweep here shows the refusal holds from width 0.83 down to 2.3e-7,
  at the second touch, and with the operands swapped. One more span at
  the second touch would cost nothing.

## Rubric

- **Idiom and structure: 4.** Two rows in one small file, helpers local
  and short; the usual per-suite duplication (s4).
- **Test quality: 3.** The Villarceau row is tight and dies to its
  mutant; the spline row dies to the gross mutants and survives the
  three subtle ones (m1), with a loose matcher (m2) and no same-wall
  control on one lane (m4).
- **Doc and comment honesty: 2.** One false reachability argument
  written into a doc and the body (M1), a wrong parameter in the filed
  issue (m3), a hand-off stated and not made (m5), one wrong "one
  caller" (m6). The rest of the reworded text matches the code.
- **Executed against read: 4.** See the counts.

## What was executed

All in a target dir outside the worktree, `Compiling geom-brep`
confirmed before each run that followed an edit.

- The two new rows at ε 1e-9 (default), `CAD_TOLERANCE_EPS=1e-6` and
  `1e-12`: 6 runs, 6 passed.
- The slow rows the table names: 4 run, 4 passed
  (`analytic_rung3_certificate::a_carrier_through_a_crossing_of_two_branches_refuses_on_the_tube`,
  `node_rows::an_edge_through_or_short_of_a_node_is_no_nodes_at_rest`,
  `spline_pair_arc_rim::a_rim_ending_on_both_charts_sides_refuses_by_them`,
  `m5_pr7_ssi::the_uncertified_door_refines_until_limbs_1_and_2_pass`
  at 153 s).
- `geom-brep` fast set on the pristine head: two runs, because the first was cut off by a machine restart at 2871 of 3851. Lib unit tests (first run, complete): 2488 run, 2487 passed, 1 failed (n3). Integration binary `all` (second run, complete, 2396 s): 1363 run, 1362 passed, 1 failed, `recourse_roster::every_decided_name_is_read`, the row the brief names as red on main.
- Mutants: 7 planted (env-switched, one build), 3 killed by the new
  rows, 4 survived them; the 4 survivors re-run against 96 unit rows,
  each caught there (3, 3, 2 red; the fourth is a variant of the third).
- Probes (not committed): Villarceau span sweep (about 20 spans, both
  touches, both operand orders); spline sweeps on k = −1, −0.8, −1.3 in
  both lanes; the C5 table over 7 values of k; the M1 witness over 4
  (θ, length) pairs × 2 reaches × 2 scalars, with and without
  `edge_contact`; the leaning-cylinder witness at 5 leans × 2 scalars;
  about 45 Boolean door attempts in `sweep`.
- `python3 scripts/work.py lint`: passes.
- Hosted CI: read by REST three times; never ran to a result.

Read only: C1's door table and the three unchecked-door tests, C2's
coverage argument beyond the one trace, C8's doc sweep.
