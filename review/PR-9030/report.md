# Review of PR 9030 (`chart-turns`, ONEROUND U13)

Frozen head `de7eb9c6f0fdb6d019c4d98c5558a442fbf33cc2` (checked out and
confirmed with `git rev-parse HEAD`), merge base `f4e31c25f8`. Single
review.

## VERDICT: APPROVE-WITH-FIXES

No MAJOR. I found no body that newly refuses or newly builds. The
class's readings that are left decide soundly: `whole_turn` cannot read
a true whole turn as short, by monotonicity of rounding. The fixes owed
are MINOR. The design row carries candidate answers (C6). The same
question is still read the old way in a sibling reader,
`under_a_turn`, which the PR's sweep could not match. `on_sphere` is
narrower than base and nothing records it. Three of the remaining
checks have no row that can go red, and C7's mutant survives because
the only row added reads in the permissive direction (a row that sees
it is below).

## Findings

### MAJOR

None.

### MINOR

**M1. `crates/topo/src/injective.rs`, `under_a_turn` (l. 9849) and
`span_width` (l. 10723): the PR's class is still read as `hi − lo`, in
the sibling reader with the opposite polarity.** `under_a_turn` reads
`t1.hi() − t0.lo() < TURN`. The PR body itself says `hi − lo` "falls
short of `TURN` at most ends from `2.2` up". So for a closed whole-turn
edge stored as `(t0, t0 + τ)`, `under_a_turn` reads *under a turn*
where `whole_turn` reads *whole*. Measured at `f64`: for `t0` uniform in
`[0, τ)` with `t1 = t0 + TAU`, `fl(t1 − t0) < TAU` in **13.7 %** of
100,000 draws (python, IEEE doubles, the same arithmetic). Its three
readers, `walls_run`, `ruled_run` and `alone_run`, rest on "over less
than a turn a conic meets each point once". A whole-turn `o` admitted
there breaks that premise: both of its ends are the vertex. This is
pre-existing (base reads it identically), but it is the unit's own class
in a reader the PR's sweep could not see, because the sweep matched
slack tokens (`few_ulps`, `EPSILON`, …) and this site has none. S4 gap.
Consequence on a body: not traced. Confidence: **sure** on the
arithmetic, **unsure** on whether a body reaches a whole-turn `o` in
those three readers. BY-INSPECTION.

**M2. `crates/topo/src/injective.rs`, `on_sphere` (l. 5770): exact
enclosure of zero turns down stored latitude circles that base read on
the sphere.** I stored circles as a revolve stores them, with centre
`(0, 0, R sin θ)`, radius `R cos θ` at `f64`, R ∈ {1, 2.5, 7, 100, 1e-3},
199 latitudes each, plus a sphere about `(300, −17.3, 42)`. Head holds
**1115 of 1194**; base holds **1166 of 1194**, so 51 circles (4.3 %)
are newly refused. The cause: `√(|c−C|² + ρ²) − R` for stored floats is
a real number of order an ulp of `R`, generally nonzero, and its
`Interval` enclosure excludes zero about half the time once the stored
values are not exactly on the sphere. Base's `few_ulps(R²)` admitted
them. A refused row makes `posed_extent` give `None` ("places by the
cell alone"), so the cost is precision, not soundness. My two batteries
(126 bodies, below) show identical verdicts *and* receipts base against
head, so no verdict moved. But C4's "decide as base did on valid bodies"
does not hold at the unit level, and neither the PR body nor a row
records the narrowing. Confidence: **sure** (measured), **likely** that
it is verdict-neutral in practice. DEMONSTRATED (probe
`probe_on_sphere_latitude_circles`, below; output `PROBE on_sphere held
1115 of 1194` on head, `1166 of 1194` on base).

**M3. `work/oneround/the-touch-reach-and-cover-read-a-corners-two-readings-within-few-ulps.md`:
the filed design row states candidate answers.** Under "The sheet's
overlap on a periodic axis", the "What is needed" paragraph says: "the
window's overhang past a turn read as its start, not as a second copy,
or the window cut at its turn". Those are two candidate answers to the
design fork. The first section also leans: "the datum that joins them is
the meet … A re-posing that reads a corner's end as the meet alone". The
brief (C6) asks for facts the tree shows and no candidate. The row also
carries measurements of a tree that is not this one ("Read exactly, four
`f64` rows … refused"). They are facts about an experiment, fine as
evidence, but nothing marks them as such beside the tree's own facts.
Confidence: **sure**. BY-INSPECTION.

**M4. C7: the mutant survives because the only row added for
`whole_turn` is monotone in the permissive direction.**
`a_span_a_turn_on_from_its_stored_end_is_a_whole_turn` asserts only
`whole_turn(...) == true`, so any added slack keeps it green. I planted
two mutants shaped differently from the implementer's:
`lo + TURN <= hi.next_up() || …` and `… || lo.next_down() <= hi − TURN`.
**Both survive the implementer's row and both are red on the row
below.** So the rows could not see the reading; this one can. (What it
pins is precision, not soundness: reading a short span as whole is
conservative at every reader, see N1.) DEMONSTRATED:

```rust
// in crates/topo/src/injective.rs, any #[cfg(test)] module with `use super::*;`
/// **An extent an ulp short of a turn from its stored end is known,
/// not wrapping**: `[x, fl(x + τ)⁻]` at ends where the backward
/// reading does not round onto `x`. Red where `whole_turn` grants an
/// ulp of slack in either direction.
#[test]
fn an_extent_an_ulp_short_of_a_turn_is_known_not_wrapping() {
    let band = Band::linear(geom_core::Tol::witness()).unwrap();
    assert!(!whole_turn(0.0, TURN.next_down()));
    assert!(!whole_turn(-TURN.next_down(), 0.0));
    for x in [0.0, 0.5, -0.3, 1.0, -2.0] {
        let hi = (x + TURN).next_down();
        if x <= hi - TURN { continue; }
        let b = Boundary { extent: Some([(x, hi), (0.0, 1.0)]), ..Boundary::default() };
        // `cylinder()` as in `presentation_rows`
        let got = face_extent(&cylinder(), &b, band);
        assert!(matches!(got, Ok(Extent::Known(_))), "[{x}, {hi}] is known, not wrapping");
    }
}
```

Output, head: `ok`. With either mutant: `an_extent_an_ulp_short_of_a_turn_is_known_not_wrapping ... FAILED`,
`a_span_a_turn_on_from_its_stored_end_is_a_whole_turn ... ok`.
Confidence: **sure**.

**M5. Rows that cannot go red for three of the checks the diff keeps or
adds (S3).** These are my mutants; each survives the named set:
- `posed_extent`'s within-row meet (`if j > 0 && prev.is_some_and(|p| !meets(p, lon))`),
  disabled outright: **all 33 `posed_rows` pass**. Since the PR moved the
  cross-joint reading onto the body's key, this within-row meet is what
  remains of the lift's continuity check, and nothing pins it.
- `iso_bounded_domain`'s new `if !rows.closes_in_chart() { return false; }`,
  disabled: **all 86 `clearance::` unit rows pass**. It may be redundant
  with the winding quotient below it; if so it can go, and if not it
  wants a row.
- `continues`' `far(e) == far(o) &&` (the closing-vertex disjunct),
  replaced by `true`: **58 rows matching `conic|continues|under_a_turn`
  pass**. Its effect is confined to totals straddling a turn by under
  an enclosure's width, which on a valid body means two vertices a
  rounding apart. It is likely unobservable on bodies, and therefore
  unpinned.

For contrast, `on_sphere`'s gap check removed outright *is* red
(`a_face_with_a_row_off_its_sphere_is_granted_no_extent`). That row
offsets by `1e-9`, though, so base's `few_ulps` slack restored would
survive it (M2). Confidence: **sure** on the survivals.

### NOTE

**N1. `injective::whole_turn` is asymmetric, and soundly so (C1).**
`fl` is monotone and `TURN < 2π`. So if `hi − lo ≥ 2π` as reals, then
`lo + TURN < hi`, hence `fl(lo + TURN) ≤ hi`: no true whole turn reads
short, whatever the ends' provenance (stored, or `extent_of`'s and
`present_curved`'s evaluated hulls, which are outward). The converse
fails: a span short of `2π` reads whole by up to about an ulp of its
ends. I measured, worst case over 200,000 draws per scale, a span
`2.2e-14` short reading whole at `|x| ≈ 1000`, `7.4e-15` at 100, and
`1.1e-15` at 10. It comes mostly through the backward disjunct's
rounding. On head, 1572 of 20,000 spans `[x, fl(x+τ)⁻]` for
`x ∈ [−1000, 1000)` read whole; on base all 20,000 do. Every reader I
traced takes "whole" as the conservative branch: `wraps` gives no sheet,
`present_curved`/`present_wall`/the `rb` closure refuse `Local`, and the
closed-edge readers only grant on it with stored spans. So C1 stands.
Confidence: **sure** (proof plus probe).

**N2. Closed spans written in degrees read short on head, never on
base.** `whole_turn(radians(d), radians(d + 360))` is false for 13 of
the 360 integer starts `d ∈ [0, 360)` (54 with `d·π/180`), and true for
all of them on base. I found no kernel path that stores such a span:
STEP's self-loops store `t0 + turn.length()`
(`crates/step-import/src/geometry.rs`, `endpoint_params`), and centred
or two-half spans held in 100,000 draws. Recorded as the class
someone could write, if a door ever takes a user's parameters.
Confidence: **likely** harmless today.

**N3. `posed_extent`'s joint concession is unbounded, where base's was
`chart_slack`.** Across a joint the next row's first piece is moved
by `k = round((mid(prev) − mid(lon))/TURN)` and never compared.
Each row's end sits within an edge's tolerance of the vertex, so the
two pieces' longitudes differ by about `tol / d`, `d` the vertex's
distance from the pose's axis. `k` can be chosen a turn wrong only if
that exceeds half a turn, and by then a piece's box will usually hold
the axis and refuse first. I could not build it. Confidence:
**unsure**. BY-INSPECTION.

**N4. `clearance::iso_bounded_domain` no longer reads a row's own exit
at a cut.** Each image now runs from its joint to the next row's
(`joint_point((i + 1) % n)`), so a gap at a cut between two images on
one line is closed by construction, where base compared the two ends
within `few_ulps`. The doc says so and charges it to the joint
concession. The stored joint elements were decided at the mint, so this
re-check was redundant on a valid store. Confidence: **likely** fine.

**N5. Hosted run (S5).** CI run 48924692639 is green throughout, with
the slow set at 123/123. In it,
`a_cone_cut_a_millionth_past_a_graze_runs_out_of_pairs_and_a_hundred_thousandth_is_embedded`
**passed in 1737.984 s** (job 150472668988). Closure run 48924692707 is
red on one row, `pncad::all the_north_star_audit_has_a_row_for_every_tour_stop`,
which is main's red (fixed on main by 42fc0310e3f, per the brief).
I did not reproduce it on `origin/main`. Confidence: **sure** on the
reading.

## Per claim

- **C1** stands (executed): a true whole turn cannot read short (N1's
  proof). A short span reads whole only in the conservative direction,
  by about an ulp of its ends (probe, N1).
- **C2** stands (read only, plus algebra): where `so.0 = se.1` exactly,
  `so.1 − se.0 = (so.1 − so.0) + (se.1 − se.0)`, the width sum with the
  shared term cancelled. That holds whatever the carriers' parameter
  origins, including the restated arcs `continues_reads_a_restated_arcs_direction_off_its_own_statement`
  uses. Distinct far ends a rounding apart with a total straddling a turn
  read *not continuing*, the conservative side. I built no such pair; it
  would need two vertices within the band.
- **C3** stands (read only): copies and lines now go through one door
  (`wrap_by`), and the k = 0 copy is the extent itself. The joint
  concession admits what N3 says; nothing I built moved.
- **C4** partly falsified (executed): `separation::image` (`Interval`
  fold, uncertified ⇒ poison, `f64::min`'s NaN skip covered by the
  `certified` flag) and the clearance closure stand. `on_sphere` does
  **not** decide as base did: 51 of 1194 stored latitude circles newly
  refused (M2). It is well conditioned; it is just exact.
- **C5** stands (executed): 72 revolved sphere zones (six latitude
  pairs, centres 0 / 101.3 / −7.77, R 1 / 2.5, frames 0 and 2) and 54
  ball ∩ plate and ball ∖ plate bodies (three ball/plate sizes, three
  tilted pole axes, three spins). Base and head give the same verdict on
  all 126, every one `Holds`, with byte-identical `CellReceipt`s. The eight `a_reflex_corner_on_a_cells_side` rows pass on head (8/8). The
  slow cone row passes hosted (N5).

- **C6** partly falsified: the charged sites are exactly the PR's list
  (production `few_ulps` readers: `corner_cut` l. 3447, `inward` l. 3488,
  `vacuous` l. 4629/4631, `line_on_side` l. 4928, `present_chart_in`
  l. 5263 and its zero-width guard l. 5419, and `chart_slack` at `sheets`
  l. 4477 alone). The gate's `injective.rs prod 1` is `few_ulps`'s one
  `f64::EPSILON`; `separation.rs` has none left, so dropping its row is
  right; and the lint job is green. The design row carries candidate
  answers (M3).
- **C7**: the mutant changes no row because the added row reads in the
  permissive direction only (M4). A row that sees it is given above, red
  on both mutants.

## Spec deviations

- `chart_slack` at `sheets`' periodic overlap kept, and the touch, reach
  and cover kept: **reported**, filed P1 design.
- `on_sphere`'s narrowing below base (M2): **SILENT**. The body says the
  meter saw no decision differ at `on_sphere`, which is true of its
  battery and of mine at the verdict level, but not at the reading.
- `posed_extent`'s cross-joint read removed: **reported** (the joint
  concession).
- `iso_bounded_domain` no longer reading a row's own exit at a cut:
  **reported** in the doc, and in the body as "every joint is read once".

## Style

Questions exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7. I did not exercise Q8
over a whole file: I read `separation.rs`' `image` and module header,
the `posed_extent` / `on_sphere` / `continues` / `face_extent` /
`whole_turn` neighbourhoods of `injective.rs`, and `Lift::joint_point`
/ `closes_in_chart` / `read_with` in `pcurves/lift.rs`, not
`injective.rs` (56,193 lines) end to end.

- **Q1, `injective.rs:5736`**: `posed_extent` still decides "spans a
  turn" as `hull[0].1 − hull[0].0 >= TURN`, the difference form the PR
  retired from `whole_turn` as falling short. It is sound by the same
  monotonicity (N1), but it is a second spelling of one question, and
  now a third with `under_a_turn` (M1). Likely one of a class; I would
  look at every `- lo` compared against `TURN`/`TAU` in `cover.rs`
  (`l. 1710`, `l. 2643`) next. **likely**
- **Q1, `injective.rs` `continues`, `same`**: a local
  `a.lo() == b.lo() && a.hi() == b.hi()` closure, beside `one_value`
  (l. 18329) and `equals_exactly`, which already say "one stored value".
  A third spelling of bitwise interval identity. **likely**
- **Q1, `injective.rs` `on_sphere`, `zero`**: a local "encloses zero and
  certifies" closure; I would expect the crate to have one. Not grepped
  exhaustively. **unsure**
- **Q2, `injective.rs` `chart_slack` doc and the module doc's sheet
  bullet**: the justification for the remaining slack ("a whole-turn
  window is a turn's enclosure wide, so a cell at its end holds a sliver
  of the next copy that is the window's start again") is longer than the
  function and appears three times (module doc, `chart_slack`,
  `sheets`). It reconciles two readings of one value, `turn_from`'s
  window and the copy, which is Q2's "rule wants one home" shape.
  **likely**
- **Q2, `injective.rs` `posed_extent` comment at the joint**: "their
  meeting is the body's (the joint concession), not read here" asserts
  an invariant nothing on this path enforces (N3). **likely**
- **Q3, `injective.rs` `a_span_a_turn_on_from_its_stored_end_is_a_whole_turn`**:
  monotone in the permissive direction (M4). **sure**
- **Q3, `injective.rs` `a_cell_touching_a_line_misses_the_copy_of_an_extent_ending_on_it`**:
  its negative half uses a `1e-12` reach, which is far past
  `chart_slack`, so it cannot see the slack shrink or grow by ulps; only
  the positive half sees the copy/line identity. **likely**
- **Q4, `under_a_turn` / `span_width`**: a sibling reader of the
  invariant the PR establishes, left unswept (M1). **sure**
- **Q4, `crates/sweep/tests/self_intersection_proves_injectivity.rs:9363`**:
  the re-worded doc on `cones_far_from_the_origin_hold_across_their_apexes`
  now says "Red … where the extent is not moved to the apex". I did not
  check that a mutant of that kind turns it red. **unsure**
- **Q5, the module doc's "Every point dropped lies within a few ulps, in
  the chart, of a line the face's boundary is placed on"**: since
  `posed_extent` dropped its cross-joint slack and `whole_turn` its
  `few_ulps`, I checked that the seven places still number seven (sheet,
  touch, cover, reach, joint, join, vertex). They do. Nothing false
  found. **likely**
- **Q6, `rims_on_or_inside_every_loops_hull_do_not_refuse` and
  `a_line_moved_a_turn_on_agrees_with_an_extent_ending_on_it`**: each now
  asserts a refusal where the base row asserted acceptance (a hull an ulp
  inside both rims; an extent two ulps short of the turn-placed line).
  Both reversals are argued (the hull holds the rims' own rows), and my
  batteries did not reach either. But they newly refuse at the unit
  level, and the body lists them as "re-stated" rather than as behaviour
  reversed. **likely**
- **Q6, `iso_bounded_domain`**: the new `closes_in_chart` guard is
  unpinned (M5). Either it is redundant with the winding quotient or it
  wants a row. **unsure** which.
- **Q7, `sheets`' copies `(wrap_by(at(lo), k).lo(), wrap_by(at(hi), k).hi())`**:
  each end is moved by its own enclosure, so a copy is wider than the
  extent by up to two enclosure widths. That is the intended direction,
  but I would have moved the extent as one interval and kept the
  outward ends; same values, one computation, and it reads as what the
  doc says. **unsure**
- **Q7, `turn_from` via `wrap_by(at(lo), 1.0).hi()`**: correct (the
  outward upper bound of `lo + τ`'s enclosure covers `lo + 2π`), and
  narrower than base's `(lo + TURN_CEILING).next_up()` by an ulp or so.
  This narrowing is what the `chart_slack` overlap now absorbs, so the
  slack's justification depends on this exact window width. **likely**

## Rubric

- **Idiom and structure: 4.** One door (`wrap_by`) for every move by
  turns. Copies and lines share it, and `TURN_CEILING`'s hand-rolled
  rounding is gone. It loses a point for the third spelling of the turn
  question (`under_a_turn`, `posed_extent`'s width).
- **Test quality: 2.** The rows the PR re-stated are honest, but the one
  row added for the headline reading cannot see slack (M4), and three
  kept checks have no row that goes red (M5).
- **Doc and comment honesty: 4.** The docs track the code, and the
  "Census corrections" are candid. It loses a point for the design row's
  candidate answers (M3) and for not mentioning `on_sphere`'s narrowing
  (M2).

## What I executed, and what I only read

Executed (own target dirs: head `…/rv/th`, base worktree at `f4e31c25`
with `…/rv/tb`; a `Compiling topo` / `Compiling sweep` line was seen for
each):
- Probes in `topo` (head and base): `probe_on_sphere_latitude_circles`
  (1194 circles: head 1115, base 1166 on the sphere) and
  `probe_whole_turn_ulp_short` (20,000 spans: head 1572 read whole,
  base 20,000).
- Python arithmetic: degree-written closed spans (N2), `under_a_turn`'s
  short reading (M1; 100,000 draws, 13.7 %), the worst short-read-whole
  spans per scale (N1; 800,000 draws), and STEP-shaped and centred spans
  (200,000 draws, none short).
- Batteries in `sweep` (head and base, same binary layout): 72 sphere
  zones and 54 ball/plate bodies, 126 in all: identical verdicts and
  receipts, all `Holds`. The code:

```rust
// appended to crates/sweep/tests/self_intersection_proves_injectivity.rs
#[test]
fn review_battery_sphere_zones() {
    let at = |x: f64, y: f64| Point2::new(x, y);
    for &(t1, t2) in &[(-0.7, 0.4), (-1.2, -0.3), (0.2, 1.1), (-0.35, 0.9), (0.5, 1.4), (-1.0, 1.3)] {
        for &c in &[0.0, 101.3, -7.77] {
            for &r in &[1.0, 2.5] {
                for k in [0usize, 2] {
                    let centre = at(0.0, c);
                    let v1 = at(r * f64::cos(t1), c + r * f64::sin(t1));
                    let v2 = at(r * f64::cos(t2), c + r * f64::sin(t2));
                    let verts = vec![(v1, bulge(v1, v2, centre)), (v2, 0.0), (at(0.0, v2.y), 0.0), (at(0.0, v1.y), 0.0)];
                    let body = revolved_on(turned_plane(k), verts);
                    let report = injective(&body, None, BUDGET);
                    println!("[RVB] t=({t1},{t2}) c={c} r={r} k={k}: {} {:?}", class(&report.verdict), report.receipt);
                }
            }
        }
    }
}
// and review_battery_ball_through_a_plate: the `ball_toward` of
// a_closed_cut_leaves_each_ball_one_face.rs, r/t/cz in
// {(0.4,0.5,0.25),(0.4,0.5,0.13),(0.7,0.3,0.41)}, axes (1,0,0), (1,1,1),
// (0.3,0.8,0.52), spins 0/45/135, ops plate∩ball and ball∖plate, each
// result body through `injective(&body, None, BUDGET)`.
```

- Mutants, 7: `whole_turn` +1 ulp forward and +1 ulp backward
  (survive the PR's row, red on mine); `on_sphere` gap check removed
  (red); `posed_extent` within-row meet off (survives 33); `continues`
  closing-key disjunct forced (survives 58); `iso_bounded_domain`
  `closes_in_chart` off (survives 86). All reverted, and the production
  diff against the frozen head was confirmed empty afterwards.
- Hosted run read job by job (N5).
- The eight `a_reflex_corner_on_a_cells_side` rows on head: **8 of 8 pass** (281 s).

Read only: `continues`' algebra (C2); `sheets`/`posed_extent`/`turn_from`
(C3); `separation::image` (C4); the gate script's counting rule and the
TSV row (C6); the filed design row and the tracker edits' prose (not
each edited row in full).
