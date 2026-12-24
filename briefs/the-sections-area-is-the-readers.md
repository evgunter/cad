# Unit: the split's section and the sweep's contact cap ask the one reader which way a loop turns

Row (P1): `work/scalar/a-mean-width-or-thickness-is-not-a-distance-margin.md`, "The design for the sites that stand", **unit 3, first half**: the copies of the sum go. Rule: `docs/DESIGN.md` `[topology.operators]`, "Which way a loop turns". The reader: `crates/topo/src/loop_winding/turn.rs`, behind `loop_winding.rs`'s doors (PR 10435; read its body). Common brief: `briefs/implementer-common.md`. Branch `scalar/the-sections-area-is-the-readers` from `origin/main`, once PR 10435 is on it.

**Two sites still divide an area by a perimeter and hold the quotient against ε.**

1. **`Sweep::certify_section_area`** (`crates/topo/src/splitting/join.rs`; `SplitJoinRead::SectionArea`) sums the area of a completed section polygon again, throws the sign away, and refuses a zero (`DegenerateSection`). Asked once, before the polygon's trees are killed.
2. **`contact::loop_turn`** (`crates/sweep/src/blend/open/contact.rs`; `BlendDecision::ContactCapRing`) sums a polygon through places on each edge, and `cap_and_ring` compares three such turns to tell a cap from the ring round a void.

## Before you change either

- **Why is it as it is?** Find the rows and PRs that shaped each site (`git log -S`, `work/`), and say in the PR what each wanted and that it still has it. Known: `work/onehome/split-section-area-spells-the-planar-winding-sum-a-third-time.md`, `work/hone/the-section-areas-perimeter-counts-a-conic-edge-at-its-carriers-greatest-speed.md` (a section 12ε wide that refuses), `work/oneround/the-conic-excess-…` (closed), `work/scalar/a-section-strip-thinner-than-epsilon-ends-the-boolean-as-a-defect.md`.
- **What does the section's question have left to decide?** The finish and the section query read the same loops through `section_loops::loop_sense`, which is the reader already. If every path from here goes through it, this site may owe no reading of its own, and goes. If something is built before that which a loop with no turn would break, say what, and ask the reader here. Answer from the code, and send me two or three lines before you build it (`send_message` to `@parent`); go on with the contact cap meanwhile.

## Then

- **The section.** No quotient. A section that only the mean width refused is now cut. Follow such bodies **to their verdict**, and not only to the end of the split: strips of 1.5, 2.5, 5, 9 and 12ε, straight and with an arc side, split and through all three Booleans, checked at rest and by volume. Say what each did on main and does now. An answer that turns into a kernel defect later is worse than the refusal it had: stop there and tell me.
- **A spiric or spline section edge** refuses today (`RunEdgeCarrierUnsupported`) because this sum has no term for it. The reader has one. Lift the refusal only where you have shown the rest of the lane right for such an edge; else keep it, and say in its words what it now waits for. `work/splice/section-area-skips-a-spiric-or-nurbs-section-edge.md` says why it is there.
- **The contact cap.** `sweep` needs a public door in `topo` for the reader: the narrowest that serves, on a face's loop and a normal, typed as the reader's answer. The sampled polygon goes, and with it `CHAIN_SAMPLES`' use here and the length asked against ε. A turn that is not read refuses with the reader's reason and what helps (`[tolerance.recourse]`), not as geometry the surgery does not build; a pair that does not turn one each way stays a defect.
- **Point loops, trees and undrawn edges** keep the answers that `Body::area_cycle` gives them (PR 10446).
- What is dropped from the record moves the symbolic log and the pins: see the common brief's list.

## Done when

- Neither site divides an area by a length, `SplitJoinRead::SectionArea` is gone or asks something else, and DESIGN's *Not yet* and the module docs name only what is left. The two open rows above are closed if they are answered, by a dated section in each.
- Rows at `f64` and `Interval`, at ε 1e-6, 1e-9 and 1e-12, for the strips above and for a contact cap whose void is a few ε across; each reddens under a mutant that you name.
- Counts from `topo`'s and `sweep`'s suites, by an instrument that is not in the diff: sections and caps read before and after, refused, and any whose answer is another. Each of the last by name.

Coupled lanes: check 6's refusal (`validate.rs`) and the cylinder's chart reader (`chord_join.rs`) run beside you. PR 10446 (point loops) and BAND's contact work (`b211f8feedf`) are recent in your files.

Letter M, single review: a sum goes for a reader that is already on main, and what is owed is that nothing leaned on the refusals.
