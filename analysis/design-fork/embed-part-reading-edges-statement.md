A new design fork for you, on the reading you recommended and Ev ratified on PR 8452 (merged to main as dcb9d49fdc). Read `docs/prompts/designer.md` again in full first; it binds this report as it did the last. The rules are the same: the options are yours to find; you will not see the other designer's report until both are in; your report has a `## For Ev` section (forwarded as written, unsigned, standalone, decision first, every term defined) and a `## For the orchestrator` section; 150 lines at most in total. Do not build anything.

## The problem

`[topology.tiers]` on `origin/main` now says: beside what two faces share, each part of either face's boundary that does not meet what they share is asked its least distance to the other face as trimmed, read on the part's own pieces, bounded from below over that face's surface less what is decided outside its trim and from above by points decided on the face; more than the band clears it, and a reading inside the band refuses, naming the part, the face and the gap. A face with no such part is asked the distance to the other face of its point farthest from what they share. No length gates a cell's certificate.

That reading has now been prototyped and measured, and an implementer is building it. Two things came out that the text does not decide, and a body main certifies today sits on the wrong side of the first.

**1. Near the other face's trim.** The text says "more than the band clears it". Measured on the prototype (certified ends at `Interval`):
- A part over the other face's surface CONTINUED past its trim, between 10ε and 20ε outside the face's edge, never clears: the bound from below sticks at exactly (gap − 10ε). The tree's placement (`cell_region_lifted`) decides a cell outside the trim only once the cell's ball clears the trim by the band, so cells within 10ε of the trim stay undecided at every depth and are kept. At 0.5 and 1 band the part is refused by name in one pair (correctly); at 3 and 5 bands it clears.
- The asks' implementer built a body in that window which **main certifies today** (`Embedded`, whole body and pair): a flap 1.5 bands wide whose far edge is 1.5 bands past the plate's edge, at a sine of 1e-3. The reading as built refuses it, by budget.
- Above the window the cost runs as (part length) / (gap − 10ε) cells: a 0.8 m part 3.5 µm outside the other face's edge clears in 1.78M pairs, 6.7 s (release); beside a curved trim (a cylinder's elliptic edge) a 1 cm part at 2 bands takes 488k pairs, 16.6 s, at 100 bands 0.9 s; a 1 cm part at 3 bands outside a straight edge hits a 5M-pair cap.
- On the tour's bodies none of this is reached: all 817 flagged pairs, 19 849 boundary parts, clear; median 2 pairs a part, at most 118; the least true distance is 0.0169 m.
What should the question promise for a part near the other face's edge, and what is this evidence of in the code?

**2. An edge that meets what the two faces share.** The text asks only parts that do NOT meet what is shared. An edge that leaves a shared vertex (a neighbour edge) meets it, so it is not asked. If such an edge clears the band and then returns to within the band of the other face without touching it, nothing names it: the walk's certificate proves only that cells do not cross. Today main's lever may refuse such a body by accident of its run; the unit after the asks takes the lever out (`work/embed/no-run-gates-a-cells-certificate-and-tier-3-keeps-none-for-the-question.md`), and then it would be certified. Measured, synthetically (no body with such an edge has been built: the plane-faced fixture builder makes no curved edge): the rest of such an edge past where it first clears the band, asked as a part, refuses at about half a band. The text has no rule for cutting a part that meets what is shared, or for asking its rest. What, if anything, should the question ask of an edge that meets what the two faces share, and what is this evidence of?

**Also check two sentences the implementer could not build as written**, and say whether its reading is the design or a retreat from it:
- "A face with no such part is asked the distance to the other face of its point farthest from what they share": the farthest point is a maximisation it cannot find exactly, and a non-farthest witness in the band would refuse a face whose farthest point clears. It builds: the face is cleared by ONE point certified more than the band from the other face, searched toward the far side; the refusal says no such point was found.
- "which between flat faces is its run ... times the sine": that is the distance to the other face's PLANE, a bound from below on the distance to the face, equal to it only where the foot lands in the face. It reads it as a bound from below that only clears.

## Where to look

- `docs/DESIGN.md` `[topology.tiers]`, `[topology.census]`, `[tolerance.epsilon]`, `[tolerance.measure]` on `origin/main`.
- The prototype: `origin/embed/near-locus-probe` at `50b54a5ac9`, `clearance::part_distance_probe` (test support) and the tour example `near_locus_m5`; the placement it stands on: `crates/topo/src/cell_region.rs` (`cell_region_lifted`), `lift_boundary`, `clearance::separation`, `RegionMemo::ask`, `census::face_holds`.
- The asks' lane: `origin/embed/near-run` (PR 8408; its fixtures under `crates/topo/src/near_run_bodies/`; its brief `briefs/brief-part-distance.md` on `origin/embed/w3-briefs`).
- The measurements and the fringe flap: `work/embed/log.md` on `origin/embed/tracker`, the entry "the boundary-part reading measured on a prototype (M5)"; the lever-removal unit's row, same branch.
- The walk's own distance arm reads through the same placement (`clearance.rs`, cells decided outside dropped).

A further measurement is running on the prototype (how the window and the cost depend on how cells are split and placed); I forward it when it lands. If a measurement would decide between your options, name it in your orchestrator section and I will get it.

Evidence you should not take from me without checking: everything above is the lanes' reports as I received them; the 15 nm flap's reading on main was run by the asks' lane, the window and costs by the probe lane, and I have re-run none of it.
