---
id: self-overlapping-spines-build-and-validate
kind: issue
title: A loft or sweep whose spine revisits itself (a planar arc past a full turn) builds a self-overlapping body and every validation tier says Ok
status: parked
opened: 2026-09-16
refs: [2752, 368]
priority: P0
cost: H
blocked_on: [the-at-rest-gate-certifies-embedding]
---

Found by both of BOOL-6's reviews (PR 2752) and filed by the S-BOOL
orchestrator on sweep ground (`crates/sweep/src/loft.rs`). The
per-slab stacking fold correctly admits every spine whose per-slab
turn stays under π, which includes a unit-radius planar arc curled
9.0 or 13.0 rad over 17 stations — past one and two full turns — where
stations three or more apart come within less than the section's own
width. The body builds; `validate`, `validate_closed` and
`validate_geometric` all return Ok; only `LevelIndex::contains`
notices ("2 level rings claim … the body overlaps itself there"). The
old end-to-end π wall excluded every self-overlapping circular spine
by accident; nothing downstream refuses one now, and the kernel has
never claimed a self-intersection gate. BOOL-6 pins the fact in one
named row (`the suite's self-overlap row`) and says so in its docs
rather than presenting the builds as wins. The question for the owner
is whether a loft/sweep door should refuse a self-overlapping spine
(a per-station clearance decide against the section's extent, or a
tier-3 self-intersection check) or whether self-overlap is a legal
body the certifying door must name. Measured, not acted on;
difficulty M.

## Re-homed at S-BOOL's exit (2026-09-16)

Moved from `work/bool/` to BLEND (the sweep crate and the profile fillet door are BLEND's charter; crates/sweep/src/loft.rs passes to BLEND at this exit) when S-BOOL closed (`docs/S-BOOL-EXIT-WALK.md`); the item's content, id and history are unchanged.

## Weighed (2026-10-06): a loft promises an embedded boundary, certified at its door

Weighed with `two-section-loft-with-an-inverted-top-normal-builds` by
two designers (an Opus and a Fable lane), who were given the problem
and not the options. They took three rounds. Round 1 crossed on the
reversed list, so a second round followed, and they converged. The
blinding is on `analysis/design-fork/carve-2026-10-06`. Nothing here
went to Ev.

- **The contract.** The walls and caps a loft or sweep builds form an
  embedded closed surface (the boundary meets itself only along its own
  edges), and the cross-section at each section's parameter is the
  authored section. That is certified on the BUILT body, not inferred
  from the stations: the skin is the definition (Q8), and no rule on
  the stations bounds the surface between them. Both designers
  exhibited embedded lofts that every closed-form slab test refuses (a
  sharp elbow, and a y-prism with a 60° tilted section). Station proxies
  and "self-overlap is a legal body" are both rejected.
- **The instrument.** It is the clearance engine's body-level half in
  `topo` (`work/clear/SHELL-3.md`), at a certifying scalar, called at
  the loft door. That is D1's door clause, Ev's B at #1737, applied as
  written. It refuses typed, naming the two faces that meet and the
  v-range of the sections between which they meet. Where a plane faces
  back along the stack, the refusal may say so as a diagnosis that
  decides nothing. It has three prerequisites, none built:
  - SHELL-3;
  - `work/clear/window-of-refuses-an-untrimmed-iso-bounded-nurbs-patch.md`;
  - `work/clear/self-intersection-drops-every-vertex-sharing-face-pair-globally.md`.
    The certificate means "embedded" only with this one: without it, a
    triangle-section loft has no examined pair, and every cap is
    excluded against every wall.
- **The f64 lane** certifies by lifting its built body exactly to
  Interval. A loft's structure is chosen at f64 and lifted exactly
  (`loft.rs`, "Scalar posture"). An f64 lane that returns `Ok` where
  the Interval lane refuses is the direction the central commitment
  does not tolerate. The price, one interval subdivision per rebuild,
  is measured before this lands, on the tour's lofts and
  `m8_14_long_turn_sweep`'s helices. If it is prohibitive, the f64 door
  takes SHELL-4's `None` shape and says so. This sits beside Ev's #1737
  ruling for `shell`, so Ev is told when the certificate unit is
  specified.
- **The per-slab stacking fold retires** when the certificate lands. It
  is S-BOOL's Q2 shape: an agent recommendation in #1373, built in
  #2752, with no wording of Ev's on it. Its three arms each get a home:
  - the fold-back goes to the certificate;
  - the sliver goes to the skin's banded coincident-section decide
    (`skin-coincident-section-check-is-an-unbanded-f64-compare`);
  - the reversed list BUILDS: the order sets v and which cap is bottom,
    and inside is derived. `ReversedStacking`'s own text says the
    reversed list "lofts the same solid", and `Node::Loft` says "order
    is data: reversing it reverses the produced surface's
    v-direction".
- **How inside is derived** is the one detail decided at the
  certificate unit, not now. One mechanism reads slab 0's common sign
  and traverses every ring the other way when it is Negative; it works
  at every scalar, with no new mechanism. The other reads the certified
  signed volume and calls `revert` on a negative one. The first builds
  the y-prism inside out: section 0 is the unit square in z = 0 facing
  +z, and section 1 is a half-width-0.5 square centred at (3, 0.5, 0.3)
  with normal (−0.87, 0, 0.5). That body is embedded, but its
  cross-section winds clockwise. The second is sound only once the body
  is certified.
- **Interim, built now** as `carve/fold-reads-the-far-normal`. The fold
  also decides section k+1's normal against slab k's displacement,
  under the same `loft_stacking` band. Every refusal it adds is either
  a fold (by the turning-number argument: rings that wind oppositely
  about the stack must pass through a singular or non-simple ring) or
  an embedded inside-out body, which the fold refuses while it stands.
  It closes the downward top and an interior back-facing section
  (z = 0, 1, 0.5 with normals +z, −z, −z). The docs say plainly that
  embedding is not yet certified. It retires with the fold.

This row stays open as the door-certificate unit, parked on the three
CLEAR prerequisites.

## When the fold retires (from PR 4186's review, 2026-10-06)

Whether two adjacent sections are apart is decided today as the Zero arm
of the fold's centroid-along-the-base-normal margin (`stacking_fold`,
called from `build` in `crates/sweep/src/loft.rs` after `validate_loft`
and before `skin_validated`). It must stay BEFORE the skin, while the
embedding certificate needs the walls and so runs after it. The unit
that retires the fold therefore splits that arm out as its own decide at
the same call site. Otherwise the skin's `NoParameterStep` becomes the
coincidence door again, against its own doc.

## The interim's known cost (from PR 4188's review, 2026-10-06)

The far-normal check the designers agreed as the interim
(`LoftError::FarSectionNotForward`) is CONSERVATIVE. The turning-number
argument holds for rings projected along the stack, not for the 3-D
rings, which can turn edge-on to it and stay simple. So it refuses some
embedded, correctly oriented bodies. Two rows in
`crates/sweep/tests/bool6_per_slab_stacking.rs` pin them, and each
should BUILD once this unit's certificate retires the fold:
`an_embedded_hood_with_a_downturned_top_is_refused_by_the_far_decide`
(volume +227.5 at the old base) and
`an_embedded_oblique_arc_sweep_is_refused_by_the_far_decide`. The old
near check has the same hole on the mirror side.

## A closed spine is the exact case (CONTACTHOLD, 2026-10-12)

Measured by CONTACTHOLD's
`zero-to-distinct-cells-on-one-point-doors-audit` with a scratch test,
not committed. `sweep_body` of a 0.5 square along a closed path (a
degree-3 interpolation of 33 points on a radius-3 circle in z = 0, its
last point set to its first) at 9 stations builds. `sweep_places` puts
the last station on the first, and `stacking_fold` reads only adjacent
slabs, so the end cap lies on the start cap. Tiers 1 and 2 pass, and
`validate_pseudomanifold` with no records refuses two
`UnrecordedContact { EdgeEdgeCross }`, at (3, 0, ±0.25), margin 0. So a
document refuses it at rest, loudly, but the door decided nothing: no
Zero is read about the closure, and the refusal names two edges rather
than the path. The certificate this row parks on would refuse it at
the door. A closed spine whose ends should join into a ring (a full
revolve's analogue) is a separate request.

## Measured (2026-10-31): the certificate cannot gate a door yet

Phase 1 of `carve/embedding-certificate` asked CLEAR's body-level
injectivity sweep (`StrictlyPositive`, every face against every face)
about today's loft and sweep bodies. The scratch and logs are on that
branch, and that branch is not for merging.

- **Too weak.** It certifies 5 of the tour's 16 loft and sweep bodies.
  `twisted_loft`, `twisted_tube`, two lily leaves and the projectbox
  spring refuse on Departure. `s_duct`, `lily_leaf_a`, the sepals and
  the Klein loop run out of their pair budget.
- **Too dear.** Where it holds, it costs 0.1–9 s against builds of
  1–20 ms. A refusal costs 25–190 s.
- **The f64 and Interval lanes agree on every body.** The windows
  already lift every carrier to Interval, so the f64 lane needs no lift
  of its own.
- **Where it answers, it answers right.** With the `refines` fix
  (below) it finds the 9 rad and 13 rad self-overlaps as Violated,
  naming the wall and the section ranges. It also finds the closed
  spine, CARVETAIL's opposite-turning joints and the interior
  back-facing section as Violated, and it holds the two embedded rows
  the far-normal interim over-refuses (the hood and the oblique arc
  sweep). It does not catch a near-coincident slab, even at a step of
  1e-15, so the fold's Zero arm stays before the skin as its own
  decide.
- **The y-prism is not embedded.** Its wall 0 is bilinear over a
  concave quad in y = 0, and it folds. So the 2026-10-06 argument
  against deriving inside from slab 0's sign does not stand: that
  mechanism is the recommended one. It works at every scalar, and the
  Interval signed volume refuses NURBS faces today.

The causes are in CLEAR's engine, filed there by the lane at P1/P2 and
raised to P0 here, because this row waits on them (`work/README.md`, *a
blocker inherits the band*):

- `clearance-refines-reads-only-the-lower-halves` (E);
- `injectivity-monotone-arm-reads-a-sliver-knot-span-it-cannot-bound` (M);
- `injectivity-departure-refuses-at-depth-on-loft-cap-corners-and-twisted-seams` (H);
- `injectivity-price-on-tour-lofts-exceeds-the-pair-budget` (H).

The proposed door shape stands for when they land:

- **The call.** One helper called after `assemble` on both halves of
  `LoftBuild`.
- **The refusals.** A verified Violated becomes
  `LoftError::SelfIntersecting`, naming the faces by role and the
  section range each meets in. An engine refusal becomes
  `EmbeddingUncertified`, which never reads Ok.
- **The fold's arms.** The Zero arm stays before the skin. Fold-back
  goes to the certificate. The reversed list builds, inside derived
  from slab 0's sign.

The f64 door's price is told to Ev when it is specced. Parked.

## Evidence: bodies the loft door leaves to the certificate (2026-11-02, PR 6141)

PR 6141's stacking door refuses only contact it verified between a
slab's two sections (`LoftError::SectionsTouch`). An arc pair the
curve-pair reader cannot settle decides nothing there, as on main.
Two families build on main and on the PR, and only the certificate
can refuse them:

- **A stadium turned about its own arc's tangent.** The stadium on
  the lines y = ±0.5 for |x| ≤ 1, with semicircles out to x = ±1.5, is
  turned 0.2, 0.4 or 0.7 rad about the y-parallel axis through
  (1.5, 0, 0), which is the right arc's tangent at its tip. Both
  sections hold that point of the arc's interior, so the boundary
  touches itself tangentially there. The reader reads it as unsettled
  (`MeetFault` with no escalation). This held for 2, 3 and 4 sections
  at every v-degree: 15 grid cases.
- **Tilted discs whose caps cross while their rims stay apart.** The
  unit circle, and a copy turned θ about the y-axis and then lifted h
  along z. At (h, θ) = (0.5, 0.9), the two caps share a run of 1.54 along
  the line where the section planes meet, while the rims stay 0.118
  apart. The body's caps cross. At (0.1, 0.2), (0.1, 0.5) and (0.1, 0.9)
  the caps share runs of 1.73 to 1.98. The door reads rims only, so no
  verdict can come from it.

- 2026-11-03 — moved from CARVE to LATHE by `git mv` when CARVE closed, id and body unchanged (CARVE had no dispatchable row left, and LATHE holds the loft and sweep path these two rows wait to gate; Ev, in chat).

## What tier 3 refuses since 2026-12-22

Tier 3's self-meeting arm (check 9, `crates/topo/src/loop_crossing.rs`)
refuses a planar face whose boundary crosses itself. A path sweep whose
legs meet keeps its flat side walls in one plane and one face, so it
refuses there (`sweep`
`a_profile_swept_along_a_chain_is_one_body::a_chain_whose_legs_meet_refuses_at_its_finish`,
once pinned red to this row). A spine that revisits itself with no
planar face crossing (the lofts above) still builds and validates, and
waits on the gate this row is blocked on.

## Evidence: two regions swept along a path that comes back (2026-12-26, PR 10225)

A path sweep builds a solid for each region of its profile, and carries the
plane rigidly along each leg. So the regions stay apart at each station, and
between two legs nothing keeps them apart. Two discs swept along a line of
10, a turn of 270° about x = 5 and a line of 12 build two solids that run
through each other and through themselves. Tier 3 says `Ok`, the volume
counts the overlap twice (62.3), and an intersection of the body with a block
refuses. One disc on that path builds through itself in the same way.
Rectangles on it refuse, one region or two, by check 9 above. Found by PR
10225's review (`regions_probe cross`, on
`newverbs/review-regions-qkzvtw-probes`).

## Evidence: two sections whose start points are far out of step (2026-12-23)

Found by BOXFINISH's lane while it measured the contact reader's unread
pieces. The loft is two sections one unit apart, at `v_degree = 1` and `f64`,
through a document:

- **A circle** of radius 1, as two half arcs from (1, 0): to (−1, 0) through
  (0, 1), and back.
- **`major`**: the chord from (−0.5, −0.866) to (0.5, −0.866), then the 300°
  arc of the same circle back to its start.

So the upper half arc is lofted to the chord, and the lower half arc to the
300° arc: the walls change sides on the way up.

**Measured.** `a_loft_refusal_asks_for_what_the_loop_can_take::the_sentence_over_a_matrix_of_outlines`
(`crates/editor-core/tests/`) prints `BUILDS` for all six cases, and passes on
it: the circle written as `circle`, `split2` or `semis`, each lofted to
`major` and from it. The test does not claim that the bodies are embedded.
(The file left the tree; `git show f89a44d0aeb:crates/editor-core/tests/<it>.rs`
has it.)

**Calculated, by a script outside the kernel** that mimics the arcs'
parameters and does not read the built surfaces: at height `t` from the
circle to `major`, the cross-section crosses itself at t = 0.4, 0.5, 0.6 and
0.7 and not at the other tenths. Its area falls from 3.14 to 0.31 at t = 0.5,
and is 3.05 at the top.

This is not the mechanism of
`loft-between-opposite-turning-joints-reverses-a-seam-between-stations`: each
joint is smooth on the circle and turns 30° the convex way on `major`, so no
joint turns opposite ways. Both bodies cross themselves between the stations.

Main's contact reader leaves pieces of these seams unread, where the wall's
normal all but vanishes. BOXFINISH's row
`an-undecided-contact-piece-is-logged-as-a-decided-touch-so-an-unread-crease-passes-in-silence`
puts that on the log, and the bodies still build.

## Evidence: corner walls meet it more often (2026-12-24, PR 10577)

LOFTMATCH's walls that come to a corner (`crates/sweep/README.md`, "A wall
that comes to a corner") let a loft join sections of different counts by
triangles, and its struts can run ahead on one section before the other.
The loft then crosses itself with both sections convex.

- **Witness.** The triangle (-4, -3), (4, -3), (0, 4) at z = 0 to the
  triangle (-3, -2), (3, -2), (1, 3) at z = 3, v-degree 1, the struts
  through vertices 0, 1, 2, 2, 0, 0 below and 0, 0, 0, 1, 1, 2 above, in
  that order. It builds, reports a volume of 22 and meshes. Half way up,
  the polygon of the struts' points crosses itself.
- **How often.** Of 80 random lofts of triangles alone, 35 cross. 12 of
  those refused `StrutTwice`, and 23 built (PR 10577's reviewer).
- **Why these more than others.** A crossed loft of four-sided walls often
  has a seam that its two walls twist about, and refuses `MixedDihedral`.
  A triangle has no twist, so that refusal never fires.

Two square holes that change places on the way up build too, with no
corner wall. `crates/sweep/tests/a_corner_walls_slices_stay_simple.rs`
(`a_loft_whose_walls_cross_builds_and_says_nothing`) pins both, so it goes
red when the certificate lands, and should then ask for the refusal.
