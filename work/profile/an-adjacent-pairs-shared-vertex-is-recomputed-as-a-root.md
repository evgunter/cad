---
id: an-adjacent-pairs-shared-vertex-is-recomputed-as-a-root
kind: issue
title: validation's pair pass recomputes an adjacent pair's shared vertex as a root of the carriers' intersection, then asks which root it got: six numeric decisions on a parameter bulge stand on that choice
status: parked
opened: 2026-09-26
priority: P1
cost: M
refs: [the-apothems-sign-is-a-value-read]
blocked_on: [profile-validation-reads-its-pairs-through-the-plane-instance]
---


## What

`Profile::validate`'s pair pass (`crates/profile/src/validate.rs`,
`judge_pair`) runs `seg::pair_contacts` on every segment pair, adjacent
pairs included.
- It builds `shared`, the pair's legal shared vertices, and does not
  pass it to `pair_contacts`.
- It only discounts afterwards a Touch that `contact_at_shared_vertex`
  finds within the band of a shared vertex.

So for an adjacent pair, `pair_contacts` solves the carriers'
intersection from scratch:
- For a line and an arc, `seg::line_arc` spells the two candidates
  `tc ∓ sqrt(r² − h²)`, with `tc` the foot of the centre's perpendicular
  on the line. It asks `line_span` and `arc_span` at each.
- `arc_arc`'s secant arm is the same shape, across the radical line.

One of the two candidates IS the shared vertex, and which one it is
depends on a sign. On R2's D-tab, where the lines adjacent to the arc are
perpendicular to its chord, that sign is the apothem's,
`sign(1 − b²)·σ`. To prove "this candidate is the shared vertex", the
symbolic tier must show `|apothem| = ±apothem`. So on a parameter bulge
these decisions land `numeric`:
- on the `0.5` parameter control, `line_span`, `arc_span` and
  `contact_at_shared_vertex`, two each;
- on the `0.4` parameter D-tab, `line_span`, two, which are frozen on
  `fl(0.4)`'s coefficient ring.

The early forms are in `crates/editor-core/tests/m10_bulge_renders.txt`
(on `props/sign-hull`). The attribution is
`work/decide/the-apothems-sign-is-a-value-read.md`.

## The fix

`pair_contacts` takes the pair's shared vertices.
- **The shared vertex is a contact by construction:** an endpoint of both
  segments, so a Touch at a shared vertex. Nothing is asked about it.
- **The other intersection is spelled from it, with no square root:**
  - line/circle: `2·foot − v`, from the sum of the quadratic's roots;
  - two circles: `v` reflected across the line through the centres.
- **Unchanged:**
  - the carrier predicates still decide tangent against secant, and a
    tangent adjacent joint has no second candidate;
  - `line_span` and `arc_span` are asked at the second candidate only;
  - non-adjacent pairs.

## What to measure first

- **What stops being asked:**
  - the six on the `0.5` parameter control;
  - the same joints' decisions on both `0.4` D-tabs, including the
    literal D-tab's six frozen on `fl(0.4)`'s ring;
  - the boss's two `sign_gated` `line_span`;
  - the bracket's fillet-joint `line_span` and
    `contact_at_shared_vertex`.
- **Whether `contact_at_shared_vertex` keeps a caller.** A Touch at a
  definite-secant pair's second candidate may always be far from the
  shared vertex. `SHARED_CLAUSE_ONLY`'s roster row holds it either way.
- **The second candidate's value bits,** which move. Re-baseline what
  moves.
- **Whether it moves the adjacent `line × arc` instances of
  `arc-arc-shallow-corner-legs-escalate-arc-span`** (P0): the same pair
  pass at a near-tangent joint. The arc × arc witness there is
  NON-adjacent (segments 0 and 2), which this fix does not touch.

## Re-homed at PATHS's close (2026-10-21)

Moved from `work/paths/` to PROFILE (`work/profile/`) when PATHS closed. PATHS's live rows went to four programs opened at this close and cut along the priority seam; PROFILE holds the goal (`docs/doc-ledger/paths-leaves-the-tracker.md`). The item's id, content and history are unchanged.

## The line × line arm takes the shared ends (2026-11-20)

`pair_contacts` now carries an adjacent pair's shared ends as
`seg::SharedEnds` (which end of each is the stored vertex), and
`line_line` reads neither side nor span there; its contact is
`CKind::SharedVertex`, which `judge_pair` discounts unread. This row's
fix extends the same value to `line_arc` and `arc_arc`. Their
`end_touches` also reads the shared end against the other segment
(`touches` → `line_span` / `arc_span`), the same re-reading.

## Raise to P1 (2026-11-21, PR 7264's review)

PR 7264 left the curved arms reading the shared vertex. That leaves two
recognisers in one pass, and a user-facing audit can now see it:
- `line_line` takes the shared vertex by construction (`seg::SharedEnds`,
  `CKind::SharedVertex`), its collinear arm included;
- `line_arc`, `arc_arc` and `end_touches` still read it, and
  `judge_pair` still discounts their Touches through
  `contact_at_shared_vertex`.

`editor-core`'s `m4_pr6_eps_diff` golden now reports a `chord_side`
Zero → Positive shift that no reading made. The fixture's straight
branch no longer reads its shared vertices, while its arc branch's
line × arc pairs still read theirs as Zero sides, and the residual
pairing matches the difference. The golden's comment names this row as
the one whose fix removes the shift.

This lane did not take the curved arms. Their second candidate is a root
of the carriers' intersection, so recognising the shared end there is
this row's own restructure (the second candidate spelled from the
vertex, the bit moves measured), not a contained change. **The
orchestrator is asked to raise this row to P1**: it is the remaining
half of one recogniser.

## Merged from `a-widened-shared-vertex-escalates-the-pair-pass` (2026-12-24, tracker clean-up)

*A widened profile vertex escalates the pair pass on its own adjacency*

The profile validator's pair pass decides, for two adjacent segments, the side of their shared endpoint (`crates/profile/src/seg.rs:1129-1152`, `line_line` → `chord_side`). The margin `perp_dot(û, q − a)` is exactly zero at f64, since `q` is an endpoint of the other segment. At `Interval`, when that vertex reads a widened parameter, the arithmetic loses the dependency between `q` and the segment through it. The enclosure is then about ±2.15× the box's half-width around zero, and the pass escalates as soon as that exceeds the 1e-9 zero band. Measured at boxes of ±1e-9, ±1e-6, ±0.01 and ±0.25: every one escalates, on a square and on a triangle alike.

Before INTENT stage 3 D this was not reached: a widened parameter moved a profile's datum frame, and the profile's own coordinates stayed exact. In D (D10) a profile is 2-D and reads its parameters itself, so any profile vertex a toleranced variable drives fails lane validation at `Interval`. `eval9_nominal_in_the_key::over_a_box_of_no_width` scales its box by 2⁻³¹ to stay under the band. The profile crate is unchanged from main.

**Done when** the pair pass takes a shared endpoint's side by adjacency (`Sign::Zero` by construction, not decided), or reads the margin with the dependency kept. A square whose corner a ±0.01 box widens then validates at `Interval`, and eval9's scaling comes out.

`seg::line_line` now takes an adjacent pair's shared ends
(`seg::SharedEnds`, from `validate::judge_pair` by index): the shared
vertex's sides are Zero and its contact is `CKind::SharedVertex`, none
decided (the pen-rectangle row's PR). A square whose corner a ±0.01 or
±0.1 box widens validates at plain `Interval`
(`crates/profile/tests/a_boxed_rectangle_validates.rs`). Not done here:
eval9's box scaling, which also keeps its boxes exact by bits; and the
line × arc and arc × arc arms, which do not take the shared ends
(`an-adjacent-pairs-shared-vertex-is-recomputed-as-a-root`).

**2026-12-24, tracker clean-up.** Raised from P2 to P1, as PR 7264's review asked above: `line_line` takes the shared vertex by construction and `line_arc` and `arc_arc` still recompute it, which is two recognisers of one fact. The box half of the merged row closes with the same change; `eval9`'s box scaling stays, since it also keeps its boxes exact by bits.

**Parked (2026-12-24, tracker clean-up)** on OVOID's `profile-validation-reads-its-pairs-through-the-plane-instance` (P0). It deletes `pair_contacts`, `line_arc`, `arc_arc` and `contact_at_shared_vertex`, which this fix would rewrite, and it says it closes this row. Open it again if that unit is dropped.

## Three documents that wait on it (2026-12-25, BOXFINISH)

A 3 m square, its corner `(3, 3)` an arc typed by a bulge, extruded 1 m, one
length moving by ± 1e-3 m; ε 1e-9, with the 1024-bit ring of PR 11227 (8dea99871d).
Each builds at `f64` at the box's ends and middle and certifies in one leaf at
± 1e-6 m.

| bulge | ends of the arc | open at ± 1e-3 |
|---|---|---|
| -tan(π/8) | `(3, 2-s)`, `(2-s, 3)` | `Gate::ArcSpan`, ± 2.0e-5 m |
| -tan(π/8) | `(3+s, 2)`, `(2, 3)` | `Gate::LineSpan`, two |
| 0.3 | `(3+s, 2)`, `(2, 3)` | `Gate::LineSpan`, two |

The arc typed by its centre waits on it too, once its radius is signed
(`work/boxfinish/a-radius-typed-with-a-tolerance-refuses-its-arc-over-a-millimetre.md`):
`Gate::ArcSpan`, ± 1.3e-5 m.

## Half of the rounded shapes that a person types to 0.01 mm wait on it (2026-12-27, ONEROUND)

Main at ε = 1e-9. 20,000 rounded rectangles and 20,000 slots at each rounding:
radii 0.5 mm to 100 mm (log-uniform, to 0.1 µm), sides up to 300 mm longer than
the corners need, turned by a random angle, every point rounded. Each is drawn as
a path and validated. **The share that the pair pass refuses:**

| the arcs are given by | rounded rectangle, 0.01 mm | 0.001 mm | slot, 0.01 mm | 0.001 mm |
|---|---|---|---|---|
| a bulge | 50% | 0.1% | 25% | 0 |
| a bulge to 4 decimals | 52% | 0.1% | not drawn | not drawn |
| three points | 86% | 14% | 55% | 0.2% |
| centre and ends | 2% | under 0.1% | 2% | under 0.1% |
| the tangent arc (`tangent`, `arc_to(End)`) | 64% | 1.7% | 39% | under 0.1% |
| `fillet` on the rounded corners | 0 | 0 | not drawn | not drawn |

Centre and ends come so low because nine in ten are refused earlier
([`a-centre-typed-in-rounded-decimals-contradicts-its-arcs-ends`](a-centre-typed-in-rounded-decimals-contradicts-its-arcs-ends.md)).
Along the axes, a rounded rectangle whose arcs are given by three points is refused
here 51% of the time at 0.01 mm and 9% at 0.001 mm.

**The refusal's words:**

> between loop 0 segment 0 and loop 0 segment 1, whether a line and a circle
> cross, touch or miss is undecided: margin 1.0325052982734784e-9 lies inside the
> ambiguity band (1e-9, 1e-8). Recourse: move the geometry, or, if this size is
> intended, tighten the tolerance below 1.032e-10 m — near-tangency: a path's
> "fillet corner" (`fillet`) computes and constructs an exact tangency (a
> constructed tangency is verified)

**What decides it is the depth of the lobe between the two curves**, `r·θ²/2` at a
joint `θ` off smooth. Of about 318,000 profiles that the path door built, one with
such a lobe between ε and 10ε at some joint was refused every time, and one with
none was accepted, but for 3. Points good to 5 µm put it there at radii of about
1 mm to 12 mm. The two share the corner exactly, and their other crossing lies
microns past it, where either answer is definite.
