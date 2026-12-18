# Review of PR 9012: `spline-control-drift-is-not-charged-and-tracked-is-retired`

Reviewed head: `18c112b21f36093390f390f030382c7f577e857b` (frozen; my checkout
was that sha on arrival, `git rev-parse HEAD` confirmed). Merge base
`1f9a978fd8`. The principle was read on `oneround/ev-no-rounding-bound`
while the probes ran; it has since merged, and the sentence M1 rests on
reads the same in `crates/geom-core/README.md` on `origin/main`. Isolation: no other review of this PR was fetched, read or
glimpsed. I did fetch the lane's own battery branch
(`oneround/spline-drift-battery`) to replay the one body the PR body names;
it is the implementer's data, not a review.

## VERDICT: APPROVE-WITH-FIXES

No wrong definite verdict was found on head by any probe (about 85,000
readings; the 31,000 nearest a band edge or a trim curve judged by a 50- to
60-digit oracle that is not the code). The
unit's central claim holds where I could attack it. Three things want
fixing before or right after merge, each demonstrated: the `Interval`
lane's trim boxes are no longer enclosures (M1), the far-chart rows cannot
go red for a move that rounds (M2), and no row pins the weight guard on the
cells any more (M3). The PR body's "Newly refuses" section is wrong about
its own example and narrower than the class (m1).

## Findings

### MAJOR

**M1. At `Interval`, a member curve leaves its piece's box.**
`crates/topo/src/spline_trim.rs`, `Piece::bbox` (l. 599), `Piece::halves`
(l. 636), `Piece::shifted` (l. 661), `image_pieces::hold` (l. 1268).
DEMONSTRATED. A `Channel` is a bare `(f64, f64)` and all four sites step,
divide and multiply its ends in round-to-nearest `f64`, so at the enclosure
scalar the box is the hull of the nodes "computed as if exact", not an
enclosure. Probe `review_interval_box_probe` (40 rational Bézier images of
degree 2 to 4 at `Interval`, brackets from a point to `1e-6` wide, each
halved along six paths to 52 levels, 1,920 boxes) with exact-rational
members (`oracle_box.py`): **208 of 1,920 boxes have a point of a member
curve outside them**, including images whose brackets are points; worst
escape `7.8e-16` of the coordinate scale, already `6.7e-17` at one level
(the division alone). Base rounded these sides outward through `Interval`'s
own arithmetic (`Rounded::outward_ends`) and pinned it with
`a_pieces_box_sides_round_outward`; both are deleted here as "widening".
The principle the unit is built under says what must account for rounding
is evaluated at `Interval`, whose enclosure is the bound; here the
`Interval` lane accounts for none in the trim. Scale: on a 1e3 m sheet the
escape is at most about `8e-13` m, below `(K-1)ε` at every admitted ε, so I
could not turn it into a wrong side; it is a soundness regression of the
lane, not a wrong verdict. Confidence: sure (measurement), likely
(severity).

    REVIEW_PROBE_OUT=box.txt cargo nextest run -p topo --lib --no-capture \
      -E 'test(/review_interval_box_probe/)' && python3 oracle_box.py box.txt
    boxes 1920, with a member point outside 208
    ('0e+00', '0e+00', 2)  6.676e-17 ...   ('1e-15', '0e+00', 40) 7.810e-16 ...

**M2. The far-chart rows cannot go red for a move that rounds.**
`crates/topo/src/spline_region_rows.rs`,
`a_query_on_a_far_trim_curve_is_given_no_side` (l. 1421),
`a_query_on_a_trim_curve_a_million_out_is_given_no_side` (l. 1468),
fixture `far_sheet` (l. 1334). DEMONSTRATED (surviving mutant). The
fixture's image lies exactly on `v = c`, its domain starts at `c − 1` and
its weights are dyadic, so about the start every far coordinate is exactly
`1`, `h = w` bit for bit, and the query moves to exactly `1`: there is no
rounding for the row to see. I planted, at `bezier_pieces` l. 1335,
`[c.x * w - ou * w, c.y * w - ov * w, w]` (the controls weighted before
they are moved, which is the far-chart cancellation again): all 28
`spline_region::rows` rows stay green. Under the same mutant my own probe
(a rational quadratic that moves in the far channel, non-dyadic placement,
oracle-judged) reads the wrong side for queries more than 14,000ε clear of
the curve: 8 wrong of 672 sampled on the two far charts (6 clear, 2 in
band). On the frozen head the same probe has 0 wrong of 18,144. So the
re-posing is right on head and its rows would not notice it being undone
in the one way a later edit is likely to undo it. Confidence: sure.

    # mutant: bezier_pieces weights before it moves
    cargo nextest run -p topo --lib -E 'test(/spline_region::rows::/)'
         Summary  29 tests run: 29 passed          (28 rows + my recorder)
    python3 oracle_far.py far-weighted-first-sub.txt
    1  1e-12  clear(>Keps)  WRONG-side 6        WRONG cases: 8
    ('Q 2772 1 1 2 ...', '14804.588', 'In', 'Out')

**M3. No row pins "a weight not shown positive is the poison" on the
cells.** `crates/topo/src/spline_trim.rs`, `Patch::floor` (l. 170) and
`bezier_cells` (l. 450); `crates/geom-brep/src/pcurve_cache/spline_incidence.rs`,
`Net::floor` (l. 590). DEMONSTRATED (surviving mutant). I deleted all three
`structure_positive` checks at once and ran the spline rows of both crates
(`spline_region::rows`, `spline_trim`, `spline_incidence`, `line_patch`,
`composite`, `spline_face`): **161 run, 161 passed**, with `Compiling topo`
and `Compiling geom-brep` in the log. The hull property is the whole
soundness argument of both floors and needs every weight positive; the PR
body says the guard "is still the poison", and nothing holds it. The rows
that touched this arm were
`a_cell_whose_weights_rounding_reaches_it_has_no_floor` (topo) and
`a_cells_cut_has_no_bound_where_a_weights_rounding_reaches_it` (geom-brep),
deleted here as drift pins; the pieces kept theirs
(`a_piece_with_a_weight_not_positive_has_no_box`), the cells did not. This
is D8's "a guarantee that still holds and now has no row". Confidence: sure
that it is unpinned on head; unsure whether base pinned the plain check or
only the rounding variant (I did not plant the mutant on base).

### MINOR

**m1. "Newly refuses" misdescribes its own example and its extent.** PR
body, "Newly refuses" 1 and 2. I replayed the stated body
(`class-body-case16.txt`) through `geom_brep::read_point_incidence`: base
reads `Ok(())` at ε 1e-12 and head refuses `Undecided`,
`pcurve_spline_chart_hull`, margin `1.000960656717053e-12`, exactly as
written. The oracle puts that point at **1.0208ε** from the exact chart:
it is truly outside the zero band, so head's refusal is the right verdict
and base's On was rounding. The body calls it one of "8 truly inside the
band (at 0.99ε)": its "truly" is the nominal step along an `f64` normal
from an `f64` foot, not the distance. On my battery the class is almost
entirely of that kind (below, D5), and it is not confined to ε 1e-12: it
appears at 1e-11 and once at 1e-10. The substance (within the chart
evaluation's rounding of the edge; none at 1e-9) stands. Confidence: sure.

**m2. A red at ε 1e-12 that no row holds, on base and head alike.**
`geom-brep pair_section::spline_implicit::node_rows::a_node_is_listed_and_carried_to_at_every_scale`
panics at `node_rows.rs:985`: "the 78° node at 100: refuses its chain at
1e-12 ... `ssi_tube_transversality_straddle`", enclosure
`[-348.35, 260.30]`. Same panic and same enclosure on the merge base
(`CAD_TOLERANCE_EPS=1e-12`, run on both). It is in the slow set, so the
hosted run skipped it; `grep -r` finds its name in no file under `work/`.
Not this unit's, reported because nothing holds it. Confidence: sure.

**m3. The arc-rim row's contract is loosened fifty per cent for a rounding
of `8e-17`.** `crates/geom-brep/tests/onpair_plane_nurbs.rs`,
`an_arc_rim_off_its_wall_refuses_with_both_causes`: `read <= off` became
`read < 1.5 * off`. The body's reason is sound (the uncharged hull floor
reads `1.00000008e-9` for a rim `1e-9` off), but the new bound would pass a
floor 49% too high. A reported `Off` margin above the true distance is now
a thing the door does; the row should say by how little. Confidence: sure.

**m4. `Patch::extent` drops a NaN, and `carrier_walk` tests its result
for NaN.** `crates/topo/src/spline_trim.rs`, `Patch::extent` (l. 195, std
`f64::min`/`max` fold); `crates/topo/src/spline_region.rs`, `carrier_walk`
(`extent.is_nan()`, l. 308). The sibling of the hole D9 fixed in
`Piece::bbox`, in the same file, unswept. Probe `review_nan_cell_probe`: a
cell with one NaN coordinate has floor `NaN` (`Real::min` propagates, so
the floor is safe) and extent `1.4142135623730951`, so the leaf guard can
never fire and a poisoned cell is quartered to the depth cap. It costs
work, not a verdict (the floor refuses every time). Pre-existing; the PR
establishes the invariant and protects one fold. Confidence: sure on the
behaviour, likely that it is harmless.

**m5. The figures of record were not taken on the frozen head.** PR body,
"What moved, counted": "Base `7e37b47ce7` ... against head `7d606a9e3f`".
The frozen head is three commits later (a merge of main, `line_patch`'s
alias, the arc-rim row, the rosters), and the base named is not the merge
base the brief gives (`1f9a978fd8`). The code that decides did not change
after `7d606a9e3f` as far as I read the three commits, so the table is
probably still true; it is not a measurement of what merges. Confidence:
likely (read only).

### NOTE

**n1. `with_charge` has three callers, not four.** PR body and brief say
`vertex_section`, `implicit`, `pose`, `circle_sphere_rows`. On the frozen
head `grep -rn with_charge crates` finds `vertex_section.rs`, `pose.rs` and
`circle_sphere_rows.rs`; nothing in an `implicit`. Confidence: sure.

**n2. Two slow rows did not finish locally, on base or head.**
`topo::all a_bending_carrier_on_a_spline_wall_takes_the_general_lane::a_stated_wrong_general_row_keeps_its_term_at_{f64,interval}`
ran past 600 s on head and past 480 s on base before I stopped them
(debug, 4 cores, under load); `.config/nextest.toml` l. 659 records 0.26 /
0.35 s. Equal on both sides, so not this diff; I could not get a verdict
from them. Confidence: sure they are slow here, unsure why.

**n3. Points of the chart refuse at the least admitted ε.** At ε 2.5e-13,
6 of 360 points taken by the chart's own `ders` (offset 0) read
`Undecided` on head; on the 900 m rational sheet the carrier walk leaves
46 of 64 on-carrier points unsettled. This is the evaluation's rounding
(`u·1e3 ≈ 1.1e-13` per coordinate) against a band of 2.5e-13, on base as
on head; an availability fact at the floor of admission, not a wrong
verdict. Confidence: sure.

**n4. The far chart is sound and mostly unavailable to a point read in
space.** On `[999, 1001]` over 1e3 m a chart coordinate's spacing is
5.7e-11 m, so `carrier_walk`'s centres (absolute `f64`) are that far
apart and a point of the face finds no foot within ε 1e-12 unless it is
the image of a representable chart point. Every verdict that is given is
right (the walk only ever reads representable chart points, and the trim
reads them exactly about the start); most are refusals. The body's
"re-posed" is true of `Trim::place` and should not be read as "a far chart
now answers". Confidence: likely (reasoned, plus the probe's refusal
counts on the in-box sheets; not measured on a far-domain body end to end).

**n5. The owning programs are told only by a row this PR closed itself.**
`work/green/main-red-geom-core-and-geom-brep-recourse-rosters-at-7e37b47ce7.md`
is filed and closed in this PR; `origin/main` at `bcd5634043` still has
`sym.rs: sign_within: band` and no `WALL_FRAME` carrier, so main stays red
on those two until this merges. Both edits are right for the rosters, not
only green: `sign_within` is read in `sym/scalar.rs` and the `INDIRECT`
entry names the site, and `WALL_FRAME` is a `const &str` handed to a funnel
at `carrier_distance.rs:211, 236`, which is what `NameCarrier::Const`
declares. geom-brep's `NameCarrier::Const("WEIGHT")` stays, rightly:
`composite/walk.rs:89` still has one (the body's "WEIGHT (spline_incidence)
... go with the doors" reads as if the carrier went). Confidence: sure.

**n6. SCALAR's row is not made wrong.**
`work/scalar/the-pcurve-door-is-two-functions-and-a-dual-holds-no-proposal.md`
l. 77 lists `Carry` among the `pub(crate)` items of `spline_incidence.rs`
that `line_patch` and `composite/walk` read. `Carry` is gone; `Cell`,
`Cut`, `Control`, `Fraction` and `refined` are still `pub(crate)`, still
read by those two files, still at `SpanLocate` and `Decide`. The row's
argument (the file is not one algorithm with private types, so listing it
whole asks `Certifies` of those readers too) stands with one name struck.
Confidence: sure (read).

## Per claim

- **(a) far chart re-posed about the start.** Stands (executed): 18,144
  oracle-judged readings, 9 domains (far, a million out, `[0, 1e6]`,
  `[1, 1e6]`, straddling zero, negative, `[-1e6, 3]`, a quarter-unit domain
  at 1e3), both directions, curves reaching 0.999 of the domain's END, 0
  wrong sides, every query truly within ε of the curve reads `Near`. A
  start that is not representable: stands (read only): the start is a knot
  held at `T`; at `Interval` the fitted images move by its bracket and the
  query by its value channel, which the bracket holds.
- **(b) what moved.** Stands in kind, not re-taken on the lane's battery.
  On mine (below) the proportions are of the body's order; every
  answer-to-refusal move is incidence `On → Undecided`; none in the region
  probe (head only).
- **(c) the two roster edits.** Stand (executed and read): both rows pass
  on head; see n5.
- **(d) hosted run green.** Stands (read from the run record): see D12.
- **(e) SCALAR's row.** Stands (read): n6.
- **D1 every cut a convex blend.** Stands (read, one site executed).
  Insertion ratios are quotients of ordered differences; `restricted`
  cuts only where the window falls short. Executed: 36,000 windows one to
  three representable steps wide on far cells (`review_restriction_fraction_probe`),
  0 empty or inverted rects, 0 NaN. Not falsified: I reasoned that a
  window one step wide can make the second fraction 0 and found the knot
  constructor then refuses (reads `Near`), but did not reach it.
- **D2 a convex blend at `f64` is good enough.** Stands (executed):
  55,800 incidence readings (120 patches, degree 2 to 5 each way, weights
  to 4.5 decades, 1 to 1000 m, knot domains at 0 and 1e3, ε 2.5e-13 to
  1e-9) and 9,000 carrier-walk readings. No `Off`/`OffCarrier` below
  9.9065ε true distance (ε 2.5e-13) or 9.9965ε (ε 1e-12); no `On`/`In`
  above 2.13ε (ε 2.5e-13), 1.30ε (ε 1e-12), 1.04ε (ε 1e-11), 0.99ε
  (ε 1e-9). Every miss of an edge is under 5e-13 m. The 55,800 are judged
  by their nominal offset, and the 1,845 at an edge or moved by the oracle.
- **D3 the far chart.** Stands (executed) as (a); mutant
  `spline-trim-unmoved` re-planted: both far rows red, 16 of 16. Pieces
  sharing an end and the ring rule's shifts: read only. Nothing outside
  `spline_trim.rs` reads a piece's nodes (grep). But see M2.
- **D4 the pieces' enclosures.** FALSIFIED at `Interval` (M1). The `f64`
  half stands (read): a run's ends and its joints are joined by
  `close_gap`'s segment, so no reader decides a side on the difference
  between an evaluation and a cut end. Wide and near-zero weight brackets:
  no escape seen (the box is far wider there).
- **D5 the newly refusing class.** Falsified as stated, stands in
  substance (m1). Figures below.
- **D6 toward an answer.** Stands (executed): every `Off` on head is at
  true distance ≥ 9.9065ε; `In` at nominal 1.01ε is the evaluation's
  rounding (true distance ≤ 1.30ε at ε 1e-12, 3e-13 m). `point_in_solid`'s
  ten: not re-taken.
- **D7 `geom_core::running`.** Stands (read and grep): nothing added (the
  only `+` lines are three doc lines), nothing moved in, every deleted
  name grep-absent from `crates`, `scripts`, `.config`, `.github`. One
  job is now done by hand: `Tracked::at_middle` + `outward_ends` became
  bare-pair arithmetic at four sites, without the outward rounding (M1).
- **D8 rows.** Mixed. Drift-size and charge rows pinned only the deleted
  mechanism (read). `a_point_on_a_far_rational_sheet_is_not_read_off_its_carrier`
  is past the box (1.8e5 across, read on base); in the box the guarantee
  holds (executed: 960 readings, sheets 1 to 2000 m, ε 2.5e-13 to 1e-9, no
  `OffCarrier`) and has no row. The weight guard: falsified (M3). The
  outward-rounded box side: falsified (M1). Bit-identity and enclosure
  rows can go red: `spline-trim-step-reordered` and
  `spline-trim-node-middle` re-planted, each red by its one row.
- **D9 the NaN fold.** Stands for `bbox` (read); the sibling sweep finds
  `Patch::extent` (m4). 103 `fold(.., f64::min/max)` sites in the three
  crates' sources; I read the ones in the touched files only.
- **D10 gates and rosters.** Stands (executed):
  `bash scripts/gates/bare-rounding-allowlist.sh` passes at 676 sites, 227
  in production; the tsv sums to prod 227, test 449; the five dropped
  files have zero hits. Slow-set names: stands (hosted step 18 green).
- **D11 the sweep.** Stands (executed, shallow): my own sweep over the 81
  files of topo, geom-brep and geom that cut or subdivide, for
  `next_up|next_down|widen|inflat|padded|drift`, finds no drift charge
  under another name in spline-cut code. Blind to a charge spelled as a
  literal factor.
- **D12 the run.** Stands (read from the run record; local runs below).

### D5 and (b): figures (head against base, my battery, common prefix 69 patches, 31,640 readings)

| ε | readings | moved | `Undecided → Off` | `On → Undecided` | of those, truly inside the zero band | deepest |
|---|---|---|---|---|---|---|
| 2.5e-13 | 6,344 | 1,884 | 1,513 | 371 | 4 | 0.898ε, 0.9 ulp(\|q\|) inside |
| 1e-12 | 6,324 | 1,625 | 1,229 | 396 | 3 | 0.980ε, 0.7 ulp inside |
| 1e-11 | 6,324 | 622 | 464 | 158 | 2 | 0.9996ε, 0.1 ulp inside |
| 1e-10 | 6,324 | 56 | 55 | 1 | 0 | |
| 1e-9 | 6,324 | 0 | 0 | 0 | | |

"Truly" is the oracle's distance from the `f64` query to the exact chart.
None of the truly-inside ones lies at `|q| < 50` m, and none is more than
one unit in the last place of its largest coordinate inside the edge. No reading
goes `Off → Undecided`. The base side was stopped at 69 of 120 patches for time (it ran under
heavier load, so its pace says nothing); head ran all 120.

### D12: the hosted run on the frozen head

Run 48894638333. `gate ok` success, `closure tests` success. `test
(kernel)`, step by step: build `-p geom-brep -p geom-core -p topo -p
test-utils -p gate-features` (no downstream crate: `sweep`, `editor-core`
and the rest did not build or run); default ε, profile `ci`: 8,888 run,
8,888 passed, 1,573 skipped (833 by the slow-set filter); ε 1e-6 and 1e-12
(`package(geom-brep) | package(topo) | geom-core running:: | recourse_roster::`):
7,477 each, all passed; "the slow set did not run" (skipped step);
doc-tests ran for the five packages, all ok; "the slow set names only
tests that exist": success. The separate slow-set job ran 48 tests (the
ones the diff adds or edits), all passed. No red in it. What it did not
run and I did:

- Default ε, slow set included, `test(/spline|trim|incidence|running|recourse|roster/)`
  over topo, geom-brep, geom-core: 916 run, 914 passed, 2 unfinished (n2).
- ε 1e-12, slow set included, `test(/spline|trim|incidence/)` over topo and
  geom-brep: 673 run, 672 passed, one red, m2, red on base.

## Spec deviations

- The trim held about the domain's START, not the middle the ruling
  named: reported in the PR body.
- `Piece::halves` calls the kernel's step and does not re-spell it:
  reported in the body; the unit's row still says "re-spells" (SILENT in
  the row, harmless).
- "Floors only rise, so the census reads no new refusal" (the row): the
  new refusals are reported in the body.
- The `Interval` lane's box sides no longer round outward: SILENT. The
  body lists `outward_ends` and `a_pieces_box_sides_round_outward` among
  widenings and drift pins, and does not say an enclosure stopped being
  one.
- The weight guard on the cells left with no row: SILENT.
- The arc-rim row's bound moved from `<= off` to `< 1.5 off`: reported,
  described as "within half of it".

## Style

Questions exercised: Q1 (prose sweep and a data sweep over the touched
files), Q2 (the pattern, over the touched files: no hit), Q3 (three lane
mutants re-planted, two of my own), Q4 (who cited the retired names; the
sibling folds), Q5 (module docs of `spline_trim` and `spline_incidence`
against their contents), Q6 (each disclosed deviation; the measured
claims), Q7, Q8 (`spline_trim.rs` and `spline_incidence.rs` read end to
end). Not exercised: Q2's blame of comment against code.

1. **Q1. A third enclosure vocabulary.** `spline_trim.rs:549` `Channel =
   (f64, f64)`, with hand-written interval arithmetic at `bbox` (616),
   `halves` (646), `shifted` (662) and `image_pieces::hold` (1271). The
   kernel has `Interval` (directed rounding) and `structure_bracket`; this
   is a bare pair with neither a type nor a rounding rule, and it is where
   M1 lives. The door it replaced (`Tracked::at_middle`) at least had one
   home. Other places I would look: `chain_parity`'s `gap` on `(f64, f64)`
   extents. Confidence: likely.
2. **Q1. The cell walk is still written twice, and this PR edited both
   copies by hand.** `spline_trim.rs` (`Patch::split`, `restricted`,
   `bezier_cells`, `refined`, `refined_by_plans`) against
   `spline_incidence.rs` (`Cell::split_at`, `restricted`, `Cut::of`,
   `refined`, `refined_by_scan`). The row exists
   (`work/splice/the-spline-chart-cell-walk-is-written-twice.md`) and the
   body says so; the parallel edit is fresh evidence that the copies move
   together, and M3's unpinned guard exists in both. Confidence: sure.
3. **Q5/Q2. Charge prose left behind.** `spline_region_rows.rs:1253`
   `// ---- the f64 cut's charge ----` and `tight_band`'s doc ("the
   charge's rows read here ... each fixture sized so its rounding passes
   this band's escalation"); `spline_incidence.rs:894` "the `f64` bound
   follows the arithmetic"; `spline_incidence/rows.rs:504` "value-only and
   tracked"; the unit row's "re-spells". The commit `e99074774b` ("spline
   docs: no rounding bound is read") missed these. Class: I would grep
   `charge|bound follows|tracked` across the two crates' rows. Confidence:
   sure.
4. **Q5. "Certified" in the incidence module's first paragraph.**
   `spline_incidence.rs:5`: "`Off` only on a certified LOWER bound". At
   `f64` the floor is now the hull gap computed as if exact, and `Off` is
   read at 9.9965ε (measured). The *Conditioning* section says so
   honestly; the header still promises more. Confidence: likely.
5. **Q5. "so the box holds every curve the enclosure stands for".**
   `spline_trim.rs:56-58`. False by a few units in the last place (M1).
   Confidence: sure.
6. **Q3. The far rows' premise excludes the failing mode** (M2), and the
   same fixture is copied a third time, by hand, into
   `a_query_on_a_wide_interval_trim_image_is_given_no_side` (l. 1561-1582
   repeat `far_sheet`'s chart and image literals). Confidence: sure.
7. **Q3. `a_halving_is_the_kernels_cut_at_the_half_bit_for_bit` holds the
   halving to the kernel's step only at `f64` point channels.** At
   `Interval` the two ends are stepped separately by the `f64` step, which
   is not `Interval::homogeneous_step` (the corner hull); nothing compares
   them. Probably right by design; no row says which. Confidence: unsure.
8. **Q4. `Patch::extent` and the dead `extent.is_nan()`** (m4). Also
   `bezier_cells`' centre fold (`lo[k].min(middle(x))`, l. 416) and
   `spline_incidence::shadow_box` (l. 829) drop a NaN control point when
   they place the origin; the net then carries the NaN and the floor
   refuses, so I think it is harmless. Confidence: unsure.
9. **Q6. The in-box far rational sheet has no row.** The deletion is
   disclosed with its reason (past the box); what replaces it is a battery
   on a side branch. A re-statement inside the box passes today (my probe)
   and would be the guard. Disclosed, unscheduled. Confidence: sure.
10. **Q6. Claims resting on measurements with no guard in the tree.** The
    body's "What moved" table, "62 of 64 on base", "each decision's count
    moves by under 5%", and the doc comment's `5.7e-11` m
    (`spline_region_rows.rs:1415`). The battery lives on
    `oneround/spline-drift-battery` under `analysis/`, no register re-takes
    it, and m5 says the table was not taken on what merges. Confidence:
    likely.
11. **Q7. `held_about` is a production function that exists for a test
    mutant**, called at three production sites (`from_pieces` 925,
    `image_pieces` 1246, `bezier_pieces` 1330) that must all agree, plus
    the row's own fixture (`far_trim`). And `Trim::from_pieces(pieces,
    domain, origin, ..)` takes pieces already cut about an origin and the
    origin again; nothing ties the two, so a caller can hand pieces about
    one point and name another. A type that owns the origin and mints the
    pieces would hold it. Confidence: likely.
12. **Q7. `TrimChart` holds the start twice**, `start: [T; 2]` and
    `origin: [f64; 2]` (its value channels), and `image_pieces` derives
    the second from the first again. Confidence: sure (small).
13. **Q7. The arc-rim row's `1.5 *`** (m3): a round number chosen to make
    the row pass. Confidence: sure.
14. **Q1 (data). Two depth/visit pairs for one walk**, `CELL_DEPTH` 48 /
    `CELL_VISITS` 1<<13 (topo) and 96 / 1<<12 (geom-brep), disclosed at
    `spline_incidence.rs:105`. Pre-existing, same row as item 2.
    Confidence: sure.
15. **Q8. `spline_trim.rs` end to end.** The module doc's "The trim, in
    the chart" is one 27-line paragraph that states eight rules; the
    *Conditioning* section added here is clear and is the best prose in
    the file. `Trim::read_window`'s window goes relative, then absolute
    (for the cells), then relative again in three adjacent statements; it
    is right, and it is the place the next far-chart bug will be written.
    Confidence: unsure (taste).
16. **Does the fix mint the defect it closes?** Partly. The unit retires
    a hand-carried rounding bound and, at `Interval`, replaces it with
    hand-carried bracket ends (item 1): an error term by another name,
    minus its rounding. Confidence: likely.

## Rubric

- **Idiom and structure: 4.** The deletion is clean and large (3,330
  lines), `Cut`/`Cell`/`Patch` lose a type parameter and a `PhantomData`,
  `blend` is the kernel's one step. Held back by the bare-pair `Channel`
  and `held_about`'s three call sites.
- **Test quality: 2.** The three lane mutants each go red by one row, and
  the bit-identity row is a good one. But the far rows cannot see a
  rounding move (M2), the weight guard on the cells is unpinned (M3), the
  outward box side lost its row with its code (M1), and the in-box
  replacement for the deleted far-sheet row was not written.
- **Doc and comment honesty: 3.** The *Conditioning* sections and the PR
  body's per-site account are careful and mostly true. Against that: "the
  box holds every curve", "certified LOWER bound", the stale charge prose,
  and a "Newly refuses" example that is truly outside the band it is said
  to be inside.

## What I executed, and what I only read

Executed (own target dirs outside the worktree, `Compiling <crate>` seen
for each build; base in a second worktree of `1f9a978fd8`):

- Head rows, default ε, slow set included: 916 run, 914 passed, 2 stopped
  by me past 600 s (n2; same rows past 480 s on base).
- Head rows at `CAD_TOLERANCE_EPS=1e-12`, slow set included, 673 selected:
  672 passed (16 slow), 1 failed (m2, red on the merge base with the same
  panic). The two rows of n2 were left out of this run.
- Lane mutants re-planted (3): `spline-trim-unmoved` (2 rows red, 16/16),
  `spline-trim-step-reordered` (1 row red), `spline-trim-node-middle` (1
  row red, 64/64).
- My mutants (2): controls weighted before they are moved (survives 28
  rows; 8 wrong sides by the oracle); weight checks deleted in both crates
  (survives 161 rows).
- Probes, sources under `review/PR-9012/probes/`:
  - `zz_review_incidence_probe.rs` (public door, base and head): 55,800
    readings on head, 31,640 common with base; oracle `oracle.py`
    (mpmath, 50 digits, Newton on the exact patch) over 919 edge readings
    and 926 moved readings.
  - `topo_zz_review_probe.rs`: far chart 18,144 readings (oracle
    `oracle_far.py`, all of them); interval boxes 1,920 (oracle
    `oracle_box.py`, exact rationals); carrier walk at offsets 9,000
    (oracle, all); in-box far sheet 960; restriction windows 36,000; NaN
    cell 1.
  - `zz_review_replay.rs`: the lane's stated body on base and head, 6
    readings each, and its oracle distance.
- `scripts/gates/bare-rounding-allowlist.sh`; `git merge-tree` of head
  with `origin/main` (clean).
- The hosted run's record and both job logs, read step by step.

One caution on my own method: a first ε 1e-12 run was spoiled when my
mutant builds replaced the test binary under it; I discarded it and re-ran
on a clean build with nothing else touching the target.

Only read: `Trim`'s ring rule and periodic copies; `close_gap` and shared
ends; the `Interval` path of `image_pieces`; `running.rs`'s diff; the
deleted rows' bodies (on base); the three commits after `7d606a9e3f`; the
`point_in_solid` family of (b); `line_patch` and `composite::walk`.

## Rows the fix pass can lift

For M2, a row with no oracle: the same sheet and image posed at
`[c − 1, c + 1]` and at `[−1, 1]` must read every query alike, the image's
far coordinates spread over the domain and its weights not dyadic. Not run
by me; the fixture is `review_far_chart_probe`'s.

```rust
#[test]
fn a_far_trim_reads_as_the_same_trim_at_zero() {
    use super::bezier_pieces;
    let fr = [0.55, 0.97, 0.62, 0.999];
    let weights = vec![0.3, 31.7, 0.07, 68.9];
    let read = |c: f64| -> Vec<String> {
        let (v0, v1) = (c - 1.0, c + 1.0);
        let chart = /* the flat 1e3 sheet on u in [0, 1], v in [v0, v1] */;
        let image = geom::NurbsCurve2::new(
            KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.5, 1.0, 1.0, 1.0], 2).unwrap(),
            (0..4).map(|i| Point2::new(0.2 + 0.2 * i as f64, v0 + 2.0 * fr[i])).collect(),
            weights.clone(),
        ).unwrap();
        let domain = super::Rect { u: (0.0, 1.0), v: (v0, v1) };
        let origin = [0.0, v0];
        let trim = /* the run closed through v0 + 0.25, as far_trim does */;
        let cells = bezier_cells(&chart).unwrap();
        (0..64).map(|k| {
            // offsets that are the same numbers about either start
            let (u, dv) = (0.25 + 0.5 * (k as f64 + 0.5) / 64.0, 2.0 * (k as f64 + 0.5) / 64.0);
            format!("{:?}", trim.place(&cells, super::Rect::point(u, v0 + dv), tight_band()))
        }).collect()
    };
    assert_eq!(read(0.0), read(1e3));
    assert_eq!(read(0.0), read(1e6));
}
```

For M3, on the cells of each crate (shown for topo):

```rust
#[test]
fn a_cell_with_a_weight_not_shown_positive_has_no_floor() {
    let chart = twisted(1.0).map_scalar(lift);
    let mut cells = bezier_cells(&chart).unwrap();
    let q = Point3::new(lift(0.5), lift(0.5), lift(9.0));
    assert!(matches!(decide(SPLINE_REGION_CARRIER, cells[0].floor(q), tight_band()), Ok(Sign::Positive)));
    cells[0].net[1][3] = geom_core::Interval::from_bounds(-1e-3, 1.0);
    assert!(decide(SPLINE_REGION_CARRIER, cells[0].floor(q), tight_band()).is_err());
    // and a chart whose weight bracket reaches zero has no cells
}
```

For M1, the row base had, re-stated on a bracket: a member point of an
`Interval` image must lie in the box of every half down to 52 levels
(`review_interval_box_probe` with the member evaluated at `Interval`
instead of by `oracle_box.py`).

For D8, the in-box far sheet: `review_in_box_far_rational_sheet_probe`
with `assert!(!matches!(reading, Reading::OffCarrier))`.
