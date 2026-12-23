REPORT B: a-loops-direction

## Recommendation (likely)

**A loop's direction is the sign of the area its surface boundary encloses, read for its sign alone and trusted. It is asked only of a loop already known to bound a region, and whether a loop bounds a region is never read from the area: topology and the operation's coincidence records say it, and how thin the region is gets judged by its cell pairs alone.**

One answer for the class. DESIGN already says this of the sibling quantity: "The volume's sign is certified by its enclosure alone, so how thin a result is gets judged by its pairs alone" (`[coincidence.booleans]`). The area is the same case one dimension down, and its means exist: `Margin::sign_of` under `Band::enclosure_sign`.

Reasons, in order of weight:
1. `[intrinsic.epsilon]`: the area is not a distance, so nothing about it is held against ε. What it has is a sign.
2. `[verdicts.closeness]` / `[intrinsic.absolute]`: whether two parts of a loop are one place is a coincidence, "decided once, by a verdict, after which cells are one or apart by topology and nothing re-asks the question from values". A zero-area test re-asks it from values. Cases 2 and 3 are exactly that re-asking.
3. `[simple.conditioned]` and Ev on PR 9892: pose it well, then trust it. The pose is "this loop bounds a region", decided before the sum. On that arm the sign is well-conditioned (measured below), so `f64` reads it as a real number.

## Premise check

- **The brief's question "when does the geometry determine the direction" has two questions folded in.** (a) Does this loop bound a region at all? (b) Given that it does, which way? Today one number answers both, and that is the flaw the issue is evidence of: `Zero` is used as a detector of structure (a tied germ, a glued slit, a degenerate section), and the band as a detector of thinness. (a) is structure plus distances between cells; only (b) is the area's.
- **A sliver's sign is not noise.** Brief case 1 implies the sign of a sliver is arbitrary. Run: a 1 m sliver at coordinates near 700 m reads the true sign of its stored points at widths 1e-10, 1e-12 and 1e-13, and exactly 0 at 1e-14, where the stored points coincide. The sliver's problem is that the body is illegal, not that its direction is unknown.
- **Noise is real only where the true area is exactly zero** (cases 2 and 3), and there structure knows the answer.
- **"Mean width in band" refuses legal bodies only within a factor of about 2 of the band**: a region whose every pair is past K·ε has 2A/P of at least about K·ε/2. The thin real region is the wedge (below), not an arbitrary shape.
- Brief case 3's 23% at 4 corners I did not reproduce (my out-and-back over 2 edges cancels exactly, 0%; 47% at 10 corners). The construction differs; nothing rests on it.

## The design as a final state

One reader in `topo::loop_winding`, public to `sweep`, with two stages:

1. **Reduce to the surface boundary** (tier 3's own term; `surface_boundary::surface_cycles` does it for a face): every edge the cycle or run walks both ways is dropped, by key. Null scaffolds stay as zero-length chords. Nothing left: the answer is the variant `EnclosesNothing`, with no sum taken.
2. **Sign of the area of what is left**, `Margin::sign_of`, decided under `Band::enclosure_sign`: `Ccw` or `Cw`. An interval enclosure that holds zero is `Indeterminate` and unwinds to the subdivision driver; the refinement ladder keeps refining to a sign and loses its `zero_settles` switch. There is no `Zero` verdict: an exact `f64` zero on a loop that structure says bounds a region is the operation's own contradiction (cells it holds apart that coincide), ended as today's `Zero` without a record is.

A site whose operation holds **distinct edges recorded as one place** (only the boolean's ring lane does: a tied germ pair, a slit's edges and their glued copies) asks its record **before** the reader, not after a `Zero`. If the run, with null scaffolds and both-ways edges dropped, is the chord's recorded partner, it encloses nothing and the record gives the order.

What it makes true: no site holds an area against ε; `Zero` and "in band" stop existing for direction, so no caller can branch on them; thinness has one judge, the census number per cell pair (`[topology.census]`), with that pair's lever and recourse. What it leaves possible that should not be: an unrecorded sliver passes the site and is refused only by the result's pair reading, which the boolean door does not run yet (see "To act on it"). Reversible: yes, the reader is one function and a distance check could be put before it later.

## Each site

| Site | Reads | Undetermined loop |
|---|---|---|
| `boolean::join::ring_run_ccw` (planar) | record first: tie gives `tie.ccw`, glued slit gives the better-capture arc (`best_arc`); else the reader on run + closing curve | `EnclosesNothing` with no record, or exact zero: `JoinDesync`, as now. `Escalated(RingWinding)` only from an interval straddle |
| same, wall / quadric / carried closings | same inversion (record first); `chart_island_winding`'s `2·R·A_chart/P` becomes the chart area's sign alone; the path readings are not areas and stay | as above |
| `splitting::section_loops::loop_sense` | the reader | `EnclosesNothing`: `SenseFault::Undecided(None)`, the lone-vertex arm |
| `chord_join::loop_holds_outer` (plane arm) | the reader on both loops, compared | a one-site conic that encloses nothing: `SectionInvariant`, as now |
| `merge_faces::merged_outline_ring` | the reader per loop; the one `Ccw` loop is the outline | `EnclosesNothing` counts with `Empty` (not an outline); the "no positive and a zero" refusal goes, leaving `AllNegative` |
| `boolean::fate::ring_winding` (`circular`) | the reader on the one closed edge (its own 8-point sum deleted; a closed conic's bulge is its axis against the normal) | cannot arise for a whole closed curve |
| `sweep` `contact::loop_turn` | the reader, through `topo` (its sampled sum and its length-against-ε pose deleted) | `EnclosesNothing`: `unbuilt_geometry`, as its zero is now |
| `splitting::join::certify_section_area` | deleted as an area test. `section_kind` already tells `Slit` from `Area` by topology; what remains is the reader's direction on the below loop, a wrong one being the lane's invariant | none: "is there an area" is the splitter's vertex and edge ON verdicts |
| tier 3 check 6, `spline_trim::chart_side` | the reader; only a definite wrong sign refuses, as now | exempt, as `Empty` is now |

## Poses (run at `f64`, Python reproducing `winding_sum`'s line arm; ε = 1e-9, K = 10)

| Pose | Today | This answer |
|---|---|---|
| 1. Sliver 1 m × 1e-10, rotated, near (731, −413) | `Zero`, refused | sign `+` (true); the two long edges are 1e-10 apart with no record, which is the pair reading's refusal (a Zero no record backs) |
| 2. Out on one edge, back on another, split at different places (20,000 random) | area nonzero 82%, positive 41%; `Zero` only by luck of the band | with a tie or slit record: order from the record, no sum. With none: a noise sign, and the pair is an unrecorded coincidence, the operation's defect |
| 3. Out and back over the same edges | nonzero 47% at 10 corners | surface boundary empty: `EnclosesNothing`, no sum |
| Thin real region: triangle, base 12ε, legs 1 m and 1 km (its pair number is 12ε, definite) | 2A/P = 6ε, in band, refused | sign `+`, accepted |

Conditioning of the trusted arm: over 20,000 thin triangles with base K·ε, legs 1e-7 m to 2 km, anywhere in the box, the least ratio of |2A| to the `f64` error was 2.7e4, and no sign was wrong; a 400-edge strip 2 km long and K·ε wide gave 2.5e4. That is the admission rule's headroom: the error is about u·D·P and a region with every pair past K·ε has 2A of at least about K·ε·P/4.

## Alternatives and why each lost

- **Meter the direction as a true distance**: a witness point farther than K·ε from the loop with nonzero winding number (the region's inradius). It is pointwise and honest, and it is the strongest rival. Lost because it is a second judge of thinness beside the pairs, and they disagree in the band (the 12ε wedge is legal by its pair and has inradius 6ε); proving its `Zero` side needs a medial-axis search; `[one-way]`, `[simple]`. If Ev wants slivers refused inside the operation, the right form is the gate's pair reading called early on the loop's own edges, not this.
- **Turning number** (corner turns plus edge turning, ±2π): quantized, but needs the side at every tangent corner (a lune between tangent arcs), which mid-operation loops do not carry, and a per-carrier tangent turning. Same conditioning at a thin wedge as the area. `[simple.uniform]`.
- **Hold the area against a rounding bound, or re-derive at intervals in `f64`**: charges rounding (`[simple.conditioned]`, PR 9892), and still answers cases 2 and 3 wrongly (a certified zero refuses where the record knows the order).
- **Read it off the section's construction** (a chord directed n_F × n_G has the other solid on its left): gives which side is material, not which of the two cycles is the bounded one; wrong for a bore.
- **Leave 2A/P**: ruled out by `[intrinsic.epsilon]`.

## Ratified text

New, in `[topology.tiers]` beside "One region per face" (the words I would put):

> **A loop's direction is the sign of the area its surface boundary encloses, certified by its enclosure alone**, so how thin a region is gets judged by its pairs alone ([coincidence.booleans]). A loop whose surface boundary is empty, or whose edges a coincidence record pairs off, encloses nothing and has no direction; whoever needs an order there reads the record that says so. Today's means is `Margin::sign_of`.

And one clause added to `[intrinsic.epsilon]`: "Such a quantity gives only its sign, and only where something else has shown that it does not vanish."

`[tolerance.margins]` (i)'s *Not yet* shrinks as sites convert; that follows. The module docs' "Dimension" section in `loop_winding.rs` (the argument for the mean width) is code documentation and goes with the change.

**Ev decides**: (1) the new sentence, that is, that inside an operation as at rest, thinness is the pairs' question and never the direction reader's; (2) with it, that these sites stop refusing an unrecorded sliver. **Already follows** from ratified text: dropping 2A/P, the sign-alone door, trusting `f64`, and structure answering cases 2 and 3.

## To act on it: gaps, unchecked claims, defects off the question

- **Sequencing, not ranking**: the boolean door does not run the pair reading (`work/reachhold/boolean-door-runs-the-census-over-its-result.md`, parked). Until it does, a sliver these sites refuse today would ship. Before deleting the band, count the `Zero` and in-band outcomes of `bool_ring_run_winding`, `bool_fate_ring`, `split_section_area` and the cap-ring decision over the corpus: each is a coincidence some verdict upstream did not decide, and wants its own row. I did not run this.
- **Unsure**: that the records identify every area-free ring run. `tie_winding` knows that the chord leaves along a tied germ, not that the run is the other germ's chord; today the `Zero` supplies that. The joiner would record which minted chord serves which germ (and which edges are a slit's glued copies), so the test is a lookup.
- **Likely, not proved**: the bound 2A ≳ K·ε·P/4 for every legal region with curved edges; measured for polygons only.
- **Unchecked**: provenance of the volume sentence and of `[intrinsic.epsilon]` (the checkout is shallow, every file reads as added at a graft); I took the tracker row's account of PR 5119 and Ev's 2026-10-16 words.
- **Defects found** (not filed, I am read-only; they belong in `work/scalar/`): `glued_slit_roles` and `pinch_ray_refusal` branch on an error's message text (`JoinDesync { what } == DEGENERATE_RING_WINDING`); `fate::ring_winding`, `sweep`'s `loop_turn` and `certify_section_area` are three more copies of the sum that `loop_winding`'s docs call its one home, the first two over sampled polygons; `fate::ring_winding` builds its margin with `Margin::of(area / len)`, a raw door on a mean width.
- Scratch script: /tmp/claude-0/s/792664200948/scratchpad/poses.py (in my container only).
