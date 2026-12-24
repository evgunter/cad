# BAND — the plan

the blend and rim bands: what a roll builds over a rim, and what it may call the result

Opened 2026-09-20 by CARVE's priority-seam cut
(`work/README.md`, Track size). Split 2026-10-26 along its own priority
seam: its P3 tail of conservative refusals and wide meters went to
BANDRULE, BANDREACH and BANDMETER, and three chain-walk and corner rows
to CARVEREST (`work/band/log.md`).

## The slate

The board's load column counts P0, P1 and unbanded rows only (`work/README.md`, Track size), so the P2 to P4 rows here add nothing to it.

| pri | item | cost | title |
|---|---|---|---|
| P2 | `a-concave-fill-and-a-whole-shell-inside-a-bands-region` | H | step 4 of the band-feature rule: whole shells inside the region, and the seal |
| P2 | `a-knife-edge-plane-blend-divides-by-one-plus-the-normals-dot` | M | `plane_plane_blend` divides by `1 + n_a·n_b`, which cancels at a knife-edge wedge |
| P3 | `blend-rim-and-seam-walks-read-a-ring-by-an-unproven-cycle-walk` | E | the rim split and wall seam take a ring's members from an unproven walk |
| P3 | `unclaimed-half-edge-read-as-a-minus-half-in-band` | E | a half-edge its edge does not claim is read as the minus half |
| P3 | `a-blend-of-no-edges-returns-its-input` | E | the fillet and chamfer doors return their input for an empty edge list (`design`) |
| P3 | `swept-operand-merge-repairs-left-in-tests` | E | test repairs of swept operands a run-wall sweep made no-ops |
| P4 | `blend-split-rows-and-must-carry-prose-residue` | E | split-row spellings and must-carry prose copies |
| P4 | `blend-surgery-invariant-ends-in-a-tag` | E | `SurgeryInvariant` calls itself a kernel bug in a typed refusal |
| P4 | `surgery-cites-an-unratified-junction-end-pick-precedent` | E | the bounds-lane reads cite an unratified precedent |
| P4 | `swept-run-walls-style-residue` | E | PR 3736's delta-review style residue |

## Order

Step 4 of `a-concave-fill-and-a-whole-shell-inside-a-bands-region`
first if the track is picked up for its rule: whole shells (a void in
`R`, an island in `F`) and the seal (a through-hole turned blind, a
blind hole turned void) share one carve, `topo::insert_void`'s
bookkeeping, and `docs/DESIGN.md`'s void-insertion convention already
names the blend's seal as a producer. It costs H and gets a concurrent
dual review. The two surgery walk rows
(`blend-rim-and-seam-walks-…`, `unclaimed-half-edge-…`) read the same
rings step 4 carves and ride well beside it. The knife-edge
row is probed for reachability before anything is built. The P4 rows
have no order; take one when a unit touches its file.

## Review posture

Per unit, by the review tiers in `memories/orchestration-model.md`;
the model A/B the opening text inherited is suspended, so there is no
triage question left to answer. Each dispatch names its tier in the
log.

## BANDRULE's slate, merged in 2026-11-02

BANDRULE merged into BAND on 2026-11-02 (`docs/doc-ledger/bandrule-leaves-the-tracker.md`). Its plan follows as it stood, headings one level down; its rows are now in `work/band/`.

what a band refuses that its rule would build, or refuses under the
wrong name

Opened 2026-10-26 by BAND's priority-seam split (`work/README.md`,
Track size). Nothing dispatched.

### The slate

| pri | item | cost | title |
|---|---|---|---|
| P3 | `a-feature-inside-a-region-that-is-no-disk-or-annulus-is-not-carved` | M | a feature wholly inside a straight band's region that is neither a disk nor an annulus refuses `WhollyInside` |
| P3 | `a-cup-on-a-strip-beside-a-band-not-cut-off-at-both-ends-is-not-carved` | M | a cup on a strip beside a band that is not one link cut off at both ends refuses at the screen |
| P3 | `a-cup-leaning-off-the-spine-under-a-fillet-is-charged-its-boxs-diagonal` | M | a leaning cup under a fillet is charged its box's diagonal |
| P3 | `a-ruled-bands-cup-has-no-core-to-read-its-far-faces-in` | M | a cup inside a ruled cut-off's region refuses as a bound |
| P3 | `a-blend-refuses-a-touch-in-its-strip-so-no-real-touch-reaches-its-consumption` | M | a touch inside the strip refuses before any carry |
| P3 | `chamfer-ends-in-a-curved-end-face` | M | a chamfer's straight band refuses a curved end face whose section is exact |
| P3 | `blend-two-geometry-refusals-meet-no-shape` | M | two `UnsupportedGeometry` sites render a shape recourse for a fact it does not address |

### Order

The feature rows are the band-feature rule's remaining shapes
beside BAND's step 4 (whole shells and the seal). Read step 4's
state in `work/band/` before dispatching one, since both extend the
band's carve of what lies inside its region. A feature wholly inside a turn's
overrun is part of `a-turns-overrun-meters-the-whole-cut-off-sliver`
(BANDMETER's slate, below). `chamfer-ends-in-a-curved-end-face`
lands after the run-out row's local planar carve, as its body says.
The rest have no order.

### Review posture

Per unit, by the review tiers in `memories/orchestration-model.md`.
Each dispatch names its tier in the log.

## From BANDMETER (merged 2026-11-20)

the blend surgery's ring, cap and strip meters reading wider than they
need

Opened 2026-10-26 by BAND's priority-seam split (`work/README.md`,
Track size). Nothing dispatched.

### The slate

| pri | item | cost | title |
|---|---|---|---|
| P2 | `the-support-meter-reads-an-ellipse-spiric-or-spline-piece-across-and-along-a-window-separately` | H | the support meters have no windowed reading of an ellipse, spiric or NURBS piece |
| P3 | `a-requested-ruled-ring-edge-refuses-at-the-ring-meter` | M | a ruled band's requested edge in a planar support's ring refuses at the ring meter |
| P3 | `blend-support-ring-meters-read-two-ways` | M | the support ring meters read a ring wholly inside the strip as a crossing |
| P3 | `planar-strip-meter-encloses-the-strip-in-its-bounding-rectangle` | M | the planar strip meter reads the strip's bounding rectangle |
| P3 | `cap-sliver-meter-reads-a-curved-edge-term-by-term` | M | the cap meter reads a circle or ellipse edge one enclosure face at a time |
| P3 | `a-chord-ends-triangle-could-read-a-cycle-outside` | E | a chord end's exact triangle could certify a cycle wholly outside |
| P3 | `a-cap-slivers-rim-arcs-whole-circle-arms-have-no-cap-row` | M | the cap sliver's rim arcs' whole-circle arms have no cap row |
| P3 | `ruled-cap-meter-reads-a-co-requested-open-link-at-its-stored-place` | M | the ruled cap meter reads a co-requested open link at its stored place |
| P3 | `a-turns-overrun-meters-the-whole-cut-off-sliver` | H | a turn overrun is metered as the far band's whole cut-off sliver, so it refuses features it clears and a short near edge, and never carves a feature wholly inside it |

### Order

`ruled-cap-meter-reads-a-co-requested-open-link-at-its-stored-place`
is the one row that could be a missed refusal rather than an
over-refusal (found by reading, not measured), so it is measured
first. The rest pair up by meter:

- **Ring arm (a).** `a-requested-ruled-ring-edge-refuses-at-the-ring-meter`
  widens what arm (a) reads, and so does the ring half of
  `the-support-meter-reads-an-ellipse-spiric-or-spline-piece-across-and-along-a-window-separately`,
  whose other half is the support boundary's edges; `blend-support-ring-meters-read-two-ways`
  gives the arms the three-way reading the reach and the cap meter
  already have.
- **The cap sliver.** `cap-sliver-meter-reads-a-curved-edge-term-by-term`,
  `a-chord-ends-triangle-could-read-a-cycle-outside` and
  `a-cap-slivers-rim-arcs-whole-circle-arms-have-no-cap-row` all read
  `CapSliver` in `end_face.rs`.
- **The overrun.** `a-turns-overrun-meters-the-whole-cut-off-sliver`
  is one H row for `turn_plan`'s sliver: features it clears, a short
  near edge, and a feature wholly inside the overrun all want the same
  exact reading.

`planar-strip-meter-encloses-the-strip-in-its-bounding-rectangle` is
independent.

### Review posture

Per unit, by the review tiers in `memories/orchestration-model.md`.
Each dispatch names its tier in the log.

## From BANDREACH (merged 2026-11-20)

predicate 2 reading wider than it needs: the blend's reach meter and
its support screen

Opened 2026-10-26 by BAND's priority-seam split (`work/README.md`,
Track size). The P0 is closed (PR 6779).

### The slate

**18.5 budget points** of dispatchable work against a ceiling of 30.

| pri | item | cost | title |
|---|---|---|---|
| P3 | `blend-reach-meters-a-nurbs-face-on-its-box-alone` | M | the reach has no surface distance for a NURBS face, so a loft wall whose box meets a band refuses |
| P3 | `blend-reach-takes-an-open-arc-link-over-the-whole-turn` | M | an open arc link's reach is taken over the whole turn |
| P3 | `blend-reach-refuses-a-bore-clear-of-a-ruled-cut-offs-sliver` | M | the reach refuses D-rod bores that stay clear of the sliver the cut-off removes |
| P3 | `the-cross-chain-excuse-misses-an-oblique-cell-past-a-windows-end` | M | the cross-chain excuse misses an oblique cell past a link's window end |
| P3 | `blend-reach-never-meters-the-bands-of-one-chain-against-each-other` | M | the reach never meters two bands of one chain, or of two chains that meet, against each other |
| P3 | `the-strip-screen-reads-a-supports-vertices-not-its-edges` | M | `reach::screened` reads a support's vertices alone |
| P3 | `the-support-screen-refuses-a-feature-across-the-edges-line` | M | the support screen refuses a feature across a requested edge's line, where the band never reaches |
| P3 | `support-screen-skips-adjacent-boundary-features-wherever-they-approach` | E | the support screen skips adjacent boundary features wherever they approach |

### Order

Three rows say the meter may excuse what it never reads, and they
come first, each measure-first:
`blend-reach-never-meters-the-bands-of-one-chain-against-each-other`
(no door reaches it while every chain is straight),
`the-strip-screen-reads-a-supports-vertices-not-its-edges` (a curved
edge can dip into the strip between samples), and
`support-screen-skips-adjacent-boundary-features-wherever-they-approach`
(a curved neighbour that comes back). The two screen rows read one
premise and may share a unit with
`the-support-screen-refuses-a-feature-across-the-edges-line`. The
reach's over-refusals (NURBS box, whole turn, ruled cut-off bore,
oblique cell) are independent. The NURBS row wants the boolean's
certified NURBS-box machinery.

### Review posture

Per unit, by the review tiers in `memories/orchestration-model.md`.
Each dispatch names its tier in the log.
