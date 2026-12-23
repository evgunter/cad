# Designer brief: what decides which way a loop runs, while an operation is still building

Read `docs/prompts/designer.md` in full first; it binds you. This brief states a problem and not its answers. Work read-only: do not push or comment anywhere. The tree is `/home/user/cad`, main is `origin/main` (fetch first). You may build and run code in your own checkout where that would decide something.

## What happened

A boolean, a split, a face merge and a fillet each ask which way a loop, or a run of a loop, goes round its face: which side of it is material, or which of two halves is the new face's outer boundary. They read it off the signed area. They hold `2A/P`, the region's mean width, against ε: definitely positive, definitely negative, zero, or in band and refused.

DESIGN `[intrinsic.epsilon]` and `[tolerance.margins]` say that a mean width is not a distance at which a point is or is not within ε, and that it decides nothing against ε (Ev, 2026-10-16: it "is not checking 'things are right to within distance eps'"). The code is to stop deciding by it: `work/scalar/a-mean-width-or-thickness-is-not-a-distance-margin.md`.

Take it away, and three things that it did, by accident or on purpose, need an answer:

1. **A sliver.** A loop whose two sides run within ε of each other all the way reads in band or zero today, and the operation refuses. The sign of its computed area is still some sign, and nothing later in the operation objects. The boolean's own door runs tier 3 over its result but not the census (`work/reachhold/boolean-door-runs-the-census-over-its-result.md`).
2. **A run that goes out on one edge and back on another in the same place.** `ring_run_ccw` in `crates/topo/src/boolean/join.rs` takes a zero to mean that the run encloses nothing, and only then asks a tied germ (`tie_winding`) or a glued slit (`glued_slit_roles`) for the order. In a sample of 20,000 random segments, each split at one place on the way out and at another on the way back, the computed area at `f64` was nonzero for 82%, half of them positive.
3. **A run that goes out and back over the same edge.** Topology knows this one. Of random walks that retrace their own points, 23% of those with 4 corners, and 67% of those with 10, still sum to a nonzero area at `f64`.

A real region can be thin, too: a mean width in the band does not mean that no point of the loop is far from the rest of it, and today such a region is refused.

## The question

While an operation is building, when does the geometry determine which way a loop goes round its face, and what does the kernel ask to find out? What does it do when the geometry does not?

One answer for the class, or the reason why there are several. The sites that read it in an operation: `ring_run_ccw`, `splitting::section_loops::loop_sense`, `chord_join::loop_holds_outer`, `merge_faces::merged_outline_ring`, `boolean::fate::ring_winding`, `sweep`'s `contact::loop_turn` (`fillet3_contact_cap_ring`), and `splitting::join::certify_section_area`, which asks whether there is an area at all. Tier 3's check 6 (`validate`, and `spline_trim::chart_side`) reads the same winding on a finished body.

## Evidence and ground

- `crates/topo/src/loop_winding.rs`, its module docs: what the sum reads, and the argument that it makes for the mean width.
- DESIGN: `[intrinsic]` as a whole, `[verdicts.closeness]`, `[tolerance.margins]`, `[tolerance.recourse]`, `[topology.census]`, `[topology.tiers]`, `[scalars]`. `crates/geom-core/README.md`, "Float rounding", with `[simple.conditioned]`.
- Ev on PR 9892, 2026-12-23: "it's definitely not preferable to drag interval arithmetic into f64, rather than making it well-posed and then trusting it."
- Where the runs of case 2 come from: the ring lane, and what a germ's tie and a slit's glue already record about them. Say what the operation knows by then without measuring anything.
- What each refusal costs: a thin body that a person drew, turned away. What each wrong answer costs: a face and its remainder swapped.
- A cost bound: these are asked once for each loop that an operation joins, on loops of a few edges to a few hundred.

An implementer is building the sites where a question about a distance has already refused a sliver before the sign is read (a profile's segment clearances, a chart region's crossing rows, measurements of a finished body). They are out of scope, unless your answer changes what they should ask.

## What the orchestrator needs back

The report that `docs/prompts/designer.md` section 5 asks for, sent to me with `send_message`, and also:

- your answer at each of the sites above, with what each does with an undetermined loop;
- a pose for each of cases 1 to 3, and one for a thin real region, with what your answer reads there. Run them if you can;
- which ratified text changes, in the words you would put there, and what Ev has to decide, as against what already follows.

Do not look for other work on this question: other branches of this row may hold somebody's proposal. Name no model in the report. Then stop: I may come back with another round.
