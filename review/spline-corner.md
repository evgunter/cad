# Review: `embedcorner/spline-corner`, PR 11539

**Frozen head reviewed: `8a10c2c1782abbd4563427696ffdc99470911c4e`** (the lane's
`82ae19ff04` with main `2ca535e7ce2` merged). Tier: FULL. Line numbers below are
the frozen head's `crates/topo/src/injective.rs` unless another file is named.

**Verdict: APPROVE-WITH-FIXES.** The fold-back past a curved `O` holds up, both
as I read it and as I ran it. No claim was falsified. One guard is now
load-bearing on the new path, and no row reds it. I give a row that does (MINOR 1).

Counts: **MAJOR 0 · MINOR 3 · NOTE 4**, plus the Style section.

## What I executed

| what | where | result |
|---|---|---|
| `topo` default set on the frozen head | hosted `probe.yml`, run 51950475741 | **7063 passed**, 1113 skipped (the slow set) |
| the 8 new `curved_fold_rows` + my adversarial row, head | local debug, scratch | 9/9 green |
| the PR's mutant table, its env-switch form (scratch only) | local, `curved_fold_rows` | holds as stated (below) |
| `gone` dropped on the fold path alone, all `injective::` lib rows | local, 1038 rows | **1037 green**: only my new row goes red |
| `gone` dropped in every walk, all `injective::` lib rows | local | 4 red: my row, two line-corner rows (`a_curve_that_comes_back_into_the_rectangle_is_not_read_by_the_line`, `a_rulings_far_edge_looping_into_the_cells_part_across_the_line_is_not_read`), `cylinder_notch_rows::a_cylinders_notch_is_held_by_its_two_pieces` |
| the body rows on main `c10d6c7bd07` (claim 9): main plus the test file and its `mod` line only, branch `embedcorner/review-spline-corner-probe-main` | hosted probe, run 51957245953 | **3/3 pass on main**: the five bodies `Embedded` in every pose, the bite `Departure` across an edge, both drafts build, the doors refuse at `Interval` |
| `sweep` slow set filtered to loft/spline/flared/draft | hosted probe 51952209680 | **not run**: it was queued behind the slow slots for more than an hour, so I cancelled it |

Mutant table, re-run (env switches in a scratch copy, never committed). These are the rows that went red:
- no fold-back: the five rows the PR names. **Holds.**
- the `Leaves::Face` test dropped: `a_reflex_square_corner_of_two_splines_is_not_folded_back`. **Holds.**
- "no wall beside" dropped: none. **Holds** (it is the defence the PR calls it).
- `OnShared::Read` dropped: none. **Holds** (it is a defence).
- the fold taken only where `curve_onward` refused `Local`, not `Structural` (my own mutant): `a_next_edge_bowed_back_over_the_curves_columns_folds_back`. So the `Structural`-to-presentation path is pinned.

## Claims

1. **HOLDS** (by inspection, high). The guards are at 22458–22466 (`th.stops`,
   `OnShared::Read`, `beside.is_empty()`, `far`/`one_run` none, `runs_through`).
   The fold is tried only inside `curve_onward`'s `Err` arm (22532–22540). Where it
   gives `None`, the old answer is returned unchanged. One correction on the
   framing is in NOTE 1.
2. **HOLDS** (by inspection, high). The fold mode reads the same first-order
   `η′` enclosure as `leaves_curve` (18086–18092). Past the vertex's column the
   curve has no graph. There the reading is in effect the curve continued with a
   slope in `τ_b/τ_a`, and any such continuation keeps `η` rising from zero. So
   `η > 0` holds on the walk's run from the vertex. That run is **every** piece in
   `R` only because of `gone` (MINOR 1).
3. **HOLDS** (by inspection, high; DEMONSTRATED on the PR's rows). `reach`
   widens on every piece that reads `Positive`, at either order (18103–18115).
   The walk returns `Holds` only when every piece meeting `R` read `Positive`.
   Pieces that miss `R` do not count, and none of `O` that matters is in them.
4. **HOLDS** (by inspection, medium). The part past the clip has no boundary:
   the curve is behind the vertex's column, `O` is behind `reach`, and `clear`
   admits no far end for a curved `O`. My doubt is about how the argument is put
   (NOTE 2).
5. **HOLDS** (by inspection, medium). `on_vertex` (22487) bounds the strip in
   metres by the band, the same bound the straight fold-back's `near` gets. It
   is "no wider" as a bound only: a straight `O` concedes the rounding between
   two readings of one point, while a curved `O` can genuinely bulge past the
   column by up to the band.
6. **HOLDS** (DEMONSTRATED: the reflex, bowed-back, within-band, other-way and
   at-finish rows go red under the matching mutants).
7. **HOLDS** as worded (by inspection, high: the diff touches only `graph_read`
   and `leaves_curve`). See NOTE 1 for what the wording leaves out.
8. **HOLDS** as far as I could check. The body rows pass on the lane's head (the
   PR's run 51934515758, which I read: 3239/3239, the embedded-in-every-pose row
   144 s). Nothing in `topo`'s default set moved (run 51950475741). I did not get
   the `sweep` slow set run for other spline bodies (see the table above).
9. **HOLDS** (DEMONSTRATED, run 51957245953). On main `c10d6c7bd07`, without
   the fold-back, all three body rows pass as they are written: five bodies
   `Embedded` in five poses, the bite `Departure` across an edge, both drafts
   building. So the row's table was stale, and none of those verdicts waited on
   this change.

## Findings

### MINOR 1 — on the fold path, `gone` is the only guard against `O` coming back into `R`, and no row reds it (DEMONSTRATED)

`leaves_curve_as` in fold mode does not ask the column advance (18103–18116).
Before this PR, a curved `O` read by `leaves_curve` was kept from re-entering
`R` twice: by the advance (one strict sign over the run) and by
`walk_from_vertex`'s `gone` (21667–21673). On the fold path only `gone` remains.

- **Unsound without it.** Take a degree-1 next edge on [`SQUARE`]'s corner that
  leaves `R` to the left, goes round below the vertex outside `R`, and comes
  back into `R` at `u ≈ 1.005…1.02`, `v ≈ 0.01`. That is behind the vertex's
  column, on the curve's far side, and it moves onto the face's side the whole
  time it is in `R`. It then leaves again and goes on to `(0, 0)` without
  crossing anything. With `gone` dropped on the fold path, the corner is
  presented: `R = (0.98, 1.02) × (0, 0.02)`, the curve alone, the face on its
  `u < g(v)` side. But the face holds points such as `(1.01, 0.012)` in the cell
  on the far side. On head the corner refuses (`Err(Local(None))`). With
  `gone` dropped and the fold off, it refuses too (the advance catches it).
- **No existing row reds it.** With `gone` dropped on the fold path alone, all
  1037 existing `injective::` lib rows stay green.
- **The docs now say the opposite.** `leaves_curve`'s doc (17975–17982:
  "the advance and the walk's `gone` each keep it from coming back … each is
  the other's defence") and `walk_from_vertex`'s doc (21616–21626: "`gone` is
  defence beside that, as `leaves_curve`'s column advance is"). Both now
  describe only the non-fold reading. This is Q4's hidden-defect case, not a
  stale sentence: what was meant to hold is a second guard.
- **Tracker.** `work/embedchart/a-corner-curves-return-into-r-is-guarded-twice-and-reached-by-no-row.md`
  (P3) is premised on "guarded twice". Its "To close" asks for exactly this
  fixture: an edge that leaves `R`, turns and comes back in below the curve,
  as a spline image. The PR neither cites nor updates it.

The row, green on head and red with the fold path's `gone` dropped. It goes in
`curved_fold_rows.rs` and uses that file's `SQUARE`, `spline_corner` and `read`:

```rust
fn spiral_next_edge() -> Rim {
    let ctrl = [
        (0.0, 0.0), (0.9, 0.0), (0.9, -0.15), (1.15, -0.15), (1.15, 0.025),
        (1.001, 0.025), (1.005, 0.01), (1.1, 0.01), (1.1, -0.1), (0.95, -0.1),
        (0.95, 0.0), (1.0, 0.0),
    ];
    let n = ctrl.len();
    let mut knots = vec![0.0, 0.0];
    for i in 1..n - 1 {
        knots.push(i as f64 / (n - 1) as f64);
    }
    knots.extend([1.0, 1.0]);
    let net = geom::NurbsCurve3::new(
        geom_core::spline::KnotVector::clamped(knots, 1).expect("knots"),
        ctrl.iter().map(|&(x, y)| Point3::new(x, y, 0.0)).collect(),
        vec![1.0; n],
    )
    .expect("the curve");
    let carrier = Curve3::Nurbs(std::sync::Arc::new(net)).fixture_at(geom_core::lift::Embed);
    Rim {
        stated: None,
        key: edge(20),
        arc: Some(RunEdge::new(carrier, (iv0(0.0), iv0(1.0)))),
        ends: [vertex(3), vertex(1)],
        uses: vec![Use { plus: true, image: None, iso: None, curve: None }],
        ..Rim::bare()
    }
}

#[test]
fn a_next_edge_returning_into_r_on_the_curves_far_side_is_not_folded_back() {
    let b = spline_corner(&SQUARE, spiral_next_edge(), Vec::new());
    let got = read(&b);
    assert!(got.is_err(), "the corner is not presented: {got:?}");
}
```

**The class.** Any reader that drops the advance and keeps the walk has the
same single guard. Look at `leaves_line` too: dropping `gone` in every walk
reds its two line-corner rows, so it is already single-guarded there and
pinned. The notch arm (`a_cylinders_notch_is_held_by_its_two_pieces` goes red)
reads `leaves_curve`'s `Reflex` with the advance asked, so `gone` turns out to
be load-bearing there too. That contradicts the embedchart row's 2026-12-03
"both dropped, green" for at least one row today. It is worth a re-measure
when that row is worked.

### MINOR 2 — the bite's refusal is filed on a P3 row, below the band its own text and the README give it (BY-INSPECTION)

The bite (the loft `subtract` a box) refuses `Departure` at rest in every pose.
The lane filed it as the witness on
`work/embedsmooth/a-reflex-corner-of-a-face-with-no-implicit-carrier-has-no-reading.md`
and left `priority: P3`. Three things say that is too low:

- that row's own Population line says "P2 until a body is found that reaches
  it", and it dropped to P3 only for having "no witness";
- the README's Priority section says "a blocker does inherit the band of what
  waits on it";
- a box subtracted from a loft is a normal verb on normal geometry, refused
  (P0 by the bands).

Leaving another program's band alone is reasonable restraint. But then the
orchestrator needs to be told that this row now carries a P0 body. The PR body
says only "priority left to EMBEDSMOOTH".

### MINOR 3 — the body rows cannot go red on this change, though their name and doc say they pin it (DEMONSTRATED: they pass on main, run 51957245953)

The module doc of `crates/sweep/tests/a_square_cornered_loft_is_read_at_its_corners.rs`
(lines 1–11) says the corners "are read by the fold-back past a curved edge".
The suite is named after the row. The PR says the five bodies were `Embedded`
on main and that "none of these moves under the mutants". So about 170 s of
slow-set rows pin main's verdicts and nothing of this change. Removing the
fold-back leaves them green.

As a regression net for these bodies that is fine. As evidence that "the
corners are read", it is not. Either the doc stops claiming the mechanism, or
a row asks what reads the corner. Q3: an assertion that does not get harder as
the thing gets worse.

The bite's arm match accepts `SharedCell::Edge(_)`, any edge (line 247). The
PR itself reports that the turned poses refuse at another wall pair, so a
refusal that moves is not seen either.

### NOTE 1 — correction to claims 1 and 7: the arm also changes on cells main presented on the other axis (BY-INSPECTION, likely)

`present_curved_as` tries `U` then `V` and returns on the first axis that reads
(14337, 14487). A cell where `curve_onward` refused over the first axis but the
second axis presented it on main is now presented by the fold-back over the
first axis. So the fold-back replaces some presentations that main made; it does
not only add new ones. A `Structural` answer from `curve_onward` used to say "no
smaller cell changes this". It now becomes a presentation (this one is
disclosed, and pinned by the bowed-back row). Neither should be unsound if the
fold is sound, but "everywhere else the arm chosen is main's" is not quite true.
I did not search for a body that reaches it.

### NOTE 2 — claim 4's argument leans on "beside the vertex", which does not reach a clip strictly past the vertex's column (BY-INSPECTION, unsure)

Where `reach` is past the vertex's column (the within-band row), the part past
the clip is at least `reach − vc` from `V`. So "beside the vertex it lies
outside the face's sector" does not apply as written. The conclusion still
holds by another route. `O` is strictly on the face's side of the curve
continued, wherever it is in `R`. So the curve's far side in `R` is free of `O`.
It reaches the part past the clip along `R`'s far side, and next to the curve
it is outside the face. The doc at 22001–22013 and the PR's soundness
paragraph would be better stated that way.

### NOTE 3 — the class mend the implementer brief asked to be argued is not argued (BY-INSPECTION, likely)

The brief asked the lane to pick among three mends: a straight spline read as
its line, a spline carried past its end, or a corner reading that takes the
decided angle. It asked the lane to "argue [the one that stops the class]".
The PR builds the third one and argues that it is sound. It does not say why
the third stops the class, or what it leaves. The straight vertex between two
halves of one straight net
(`work/embedgate/a-planar-corner-of-two-straight-nets-is-presented-at-no-depth.md`)
is the row's own sibling. It is a straight angle, so the fold-back cannot reach
it, and the PR does not say so.

### NOTE 4 — the narrowings are disclosed as defences but none is scheduled (BY-INSPECTION, likely)

The fold refuses on a chart with a periodic axis, at a vertex where both edges
or neither is shared, where the corner is read from both ends, and for two
edges that are one run. The PR calls these "narrow the arm to where it was
argued" and says "no row reaches the other cases". There is no row under
`work/` for the same square spline corner on a cylinder's chart or at
`OnShared::Both`/`Alone` (Q6). They may well be unreachable today. If so, that
belongs in a sentence at the guard, not only in the PR body.

## Style

Questions exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7, Q8. The two that matter most
are marked ★.

- ★ **Q1, two fold-backs, two spellings** (22338–22375 and 22452–22515, likely).
  The straight fold-back and the curved one each compute `vc`, check that it is
  in `(a0, a1)`, clip by `onward` and call `to_vertex(.., GraphRun::Alone)`.
  They have already drifted. The straight one checks `within` on the hull and
  does not clamp. The curved one checks only the vertex's column and clamps with
  `.min(a1)`/`.max(a0)`. Their guards are spelled apart too: `th.stops &&
  on != Run && beside.is_empty() && Face` against `th.stops && on == Read &&
  beside.is_empty() && far none && one_run none && runs_through`. One clip
  helper fed a "reach" would leave one rule. Look for the same pair in
  `horn_graph` and the lens arm.
- ★ **Q4, stale premises the PR leaves behind** (sure). These are MINOR 1's two
  docs (17975–17982, 21616–21626) and the embedchart row. Also 22407–22410
  ("past a curve with no form past the vertex … which are read on only as one
  run"), which is now false: such an edge is read as one run or folded back.
  And 22060–22066 ("A curve that stops at the vertex folds back at the other
  edge's own column there … the cell is widened to that edge's end too") is
  true only of the straight fold-back; the curved one is not widened and clamps
  instead.
- **Q7, one corner walked twice per cell** (22423 and 22468, likely).
  `leaves_curve` walks `O` (advance asked), and a few lines on `fold_back`
  walks it again in fold mode, so each cell reads two verdicts on one corner.
  One walk that returns both (the advance's sign and the reach) would do.
- **Q7, `fold: Option<bool>` switches the closure's meaning** (18022, 18103,
  likely). `None` means "ask the advance". `Some(up)` means "skip the advance
  and track a reach this way". An `Option<bool>` that selects a mode and a
  direction at once reads like a knob; an enum would name it. Every caller of
  the plain mode drops the `reach` it gets (`.map(|(l, _)| l)`, 18003).
- **Q7, a decision read and thrown away** (18082, likely). In fold mode, `on =
  column_advance(..)` still runs a `decide` at `InjectiveRead::Column` for every
  piece, and its answer is never used. If anything counts decisions by row (the
  levers and margins), it counts reads that decide nothing.
- **Q3, the reflex row asserts only `is_err()`** (curved_fold_rows.rs 221,
  unsure). It passes for any refusal. `beyond_the_band` pins
  `Err(Local(None))`, and the reflex one could pin its exit too.
- **Q3, the body rows** (MINOR 3, sure).
- **Q2, the soundness argument is longer than the code and repeated three
  times** (22001–22013, 22452–22457, the PR body; unsure). The closure's comment
  and the doc bullet say the same thing in different words. The doc's
  "within the band of the vertex's ([`on_vertex`])" has lost its noun.
- **Q6, deviations** (NOTE 3 and NOTE 4, likely). The dropped cell widening
  for a curved `O` ("made no difference here and is dropped") is the one
  deviation whose replacement, the clamp, is in the code.
- **Q8, `leaves_curve_as` carries ten arguments and its own
  `allow(too_many_arguments)` beside `leaves_curve`'s** (17986, 18013, unsure).
  The two now differ only in `fold`, so the thin wrapper could go.
- **Q5, `on_vertex`'s caller list links `[graph]` for the fold-back** (16043–16046, sure). The fold lives in `graph_read`; the doc is the one map of `on_vertex`'s callers.
- **Q5** (otherwise none found): the module docs of `curved_fold_rows.rs` and of the
  sweep file match what they hold, apart from the mechanism claim in MINOR 3.

## Correction to the dispatcher's claims

- Claims 1 and 7: see NOTE 1.
- Claim 8's "the 'no wall beside' guard a defence that no row reds" is
  confirmed. Add: the walk's `gone` on the fold path is load-bearing, and no
  row reds it (MINOR 1).

## Time

- Build slot: about 3 min waiting for the first build. About 30 min waiting
  for the first mutant battery, which I then moved to the express lane.
- Building: 6 min 47 s for the cold debug `topo` lib, from a seeded but
  path-mismatched target. 1 min 54 s for the incremental rebuild.
- Test runs: 5 min 50 s and 5 min 30 s for the two `injective::` mutant runs.
- CI waits: run 51950475741 queued about 20 min and ran 8 min. The slow-set
  probes queued for over an hour behind the shared slow slots. I cancelled both:
  the filtered `sweep` slow set was not run, and claim 9's rows were dispatched
  again on the fast slots (run 51957245953: about 7 min queued, 7 min running).
