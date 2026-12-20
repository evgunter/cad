# Build, part 2: the moving corner's means, settled

This extends `briefs/build-moving-corner.md` (@ 203625eb2ae), which stays binding where this does not change it. Keep what you have built: the S1 core (provenance on the separator and on the presented corner, the along-part zero by construction, and the rows).

The fork has converged: three designers accepted after six rounds. The record is on `analysis/design-fork/embed-moving-corner`, in `analysis/design-fork/moving-corner/`; read `draw.md` and the three `*-report-r6.md` files. The S measure (`embed/moving-corner-scope-measure` @ c0ecaaeb46) found:
- S1 alone certifies none of the asks;
- the round hole needs S2 or S3;
- the slot needs S3;
- the notch needs S2 ∪ S3.

## Step 0: measure first (about 30 min, before building 2 and 3)

Instrument asks 11 and 17, the slot and the notch, with the anchored spelling below switched on. On each ask's certifying path, count:
- **one-fact reads**: the corner's spelling is the separator's anchor, so one existing check bounds the offset;
- **two-fact reads**: the spelling is not the anchor, so two recorded residuals are needed. Designer A expects one case: under a shared edge the piece is presented from the edge's end, but its off-edge `Zero::Point` piece is sent by `parted_at_its_vertex` to a vertex-alone plane, whose anchor is the stored vertex. That read is check 5 plus the edge's end residual.

At ask 11's gate, also log how each residual check is decided. The values are: an identity or normal-form zero, a value read, or a pass at the band only.

Report the counts before going on. If no two-fact read is on any ask's certifying path, build items 1–2 only; otherwise build 1–3 as one unit.

## 1. The anchored spelling, chosen once per piece from the near-set

`px`/`py` are presented once, before the separators (`first_order`), so choose the origin there from the near-set:
- **a corner edge E is in `near.edges`**: `two_edges` takes the frame's origin from E's carrier end (S2). The along-part is zero by construction, as built. The rest is check 5's residual on E.
- **only the vertex is shared** (the vertex-alone plane, `planes_through`'s `([], [])` arm): present the corner at the stored vertex `P_F(v)` (S3). The offset is check 3's residual: planar point incidence, `validate.rs` ≈8970.

This is one existing check per read, with no new verdict data. A piece is never presented more than one way.

## 2. The hold argument at `P_F(v)`, written out and pinned

At `P_F(v)` both rims of the frame are chords from v to each edge's far end. Each edge's own chart line meets its chord exactly at the far end and misses it at v by at most that edge's end residual. The frame is orthonormal, so carry its rounding slack as before.

So the face's part of the cell can lie past each rim by a wedge no wider than that rim's edge's end residual, largest at v and tapering to zero at the far end. Today's frame at e1's end already concedes the same kind of sliver on its second rim, unstated. That is row `the-two-edge-frame-concedes-an-unstated-sliver-past-its-second-rim` (filed by PR 9663).
- State the per-rim concession at the site, and cite that row.
- Say where the sliver's crossing is conceded. Do not compose it as a band pass with check 3; that is two passes. If you can show (a) the departure's first-order sign holds past a stated distance from v, state it. Otherwise the sliver is (b) a recorded value inside the one distance, read through item 3.
- Pin it with a row: a poke past a rim **at the vertex end**, within the residual, is held. A residual-wide poke **at mid-rim** is not held.

## 3. The fallback: compose recorded values by decision kind (only if step 0 says so)

Where item 1 leaves a read unsettled, bound the offset by the sum of the recorded residuals of the carriers the corner is spelled from:
- check 5 on the presenting edge;
- the carriers' end residuals (D4 ¶2, the edge certificate's `carrier_endpoint_start`/`carrier_endpoint_end` in `geom-brep/src/certify.rs`);
- check 3 under the vertex-alone plane;
- the frame slack.

Each term carries how it was decided:
- an identity counts **0**;
- a value read counts its enclosure's **upper end**;
- a pass at the band counts **the band**.

Decide the sum at the read's level. Two band passes therefore never decide; that falls out of the arithmetic, and the doc says so, so that no one later adds an exemption for passes. Tier 3's verdict records, per (edge, plane) and per (edge, end), the decided bound and its kind, readable from `Facts`. No new decision is made at tier 3.

The value read stays as the first attempt and settles wherever it can. The composed bound is read only where the value leaves the read unsettled (E12: "may settle a read, never leave one unsettled"). Every f64 verdict stays as it is.

## Text

Reword the order-zero "Today's means" sentence of `[topology.tiers]` with the code; the principle before it stays word for word. Name the anchored spelling, then check 5 or check 3. Name the fallback only if it is built. Quote the sentence before and after.

**Do not touch "decided within ε" against "at the band".** That is row `order-zero-is-decided-within-eps-in-the-principle-and-at-the-band-in-its-means`, Ev's question. Decide at the band, as today's means do, and say in the report which level each new decision uses.

## Rows, added to part 1's

- **(f)** S2: a corner whose shared edge is e2 in today's `find` order, so the frame now starts from E. Must hold, and its mutant must be red: the origin left at e1.
- **(g)** S3: the per-rim sliver rows in item 2.
- **(h)** If item 3 is built:
  - a read settled only by the composed bound;
  - a must-refuse read whose sum holds two band passes;
  - mutants: a pass counted as 0, and the identity kind ignored.
- **Must hold:** asks 11 and 17, the slot and the notch, at `Sym<Interval>`. Report verdict, splits and time for each, against main.

Measures and gates are as in part 1. Report step 0 first, then the build, by send_message, and end your turn.
