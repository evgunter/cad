# Fix pass: a cone's and a sphere's parallel leg (PR 10170)

Read `briefs/_common-1222.md` first (branch `embed/w3-briefs`), then the PR's body and comments, then two reviews on the branch `analysis/reviewer-compare/embed-1222`: `analysis/reviewer-compare/embed/PR-10170-R1.md`, which is this unit's, and `PR-10152-R1.md`, whose items on structure wait for you. Read no other file there. Probes: `embed/leg-by-the-cones-parallel-review-c3b667`.

**Your branch is the PR's, `embed/leg-by-the-cones-parallel`**, at `a0bff925da`. You are its only writer. **First merge `embed/leg-by-the-crest` at `0459185084`** (PR 10152 after its fix pass; it holds main). Its last commits touched the same words as yours in `on_surface.rs`, `region.rs`, `ruled_region.rs` and the predicate audit: where both say one thing, take one side. PR 10152 lands on main before you do; merge main once at the end.

**The review found no wrong side at the door, and no body moved.** What it asks is mostly text and rows.

**Take, from this unit's review:**
1. **M1.** "Either surface is sound" holds only while the edge's stand times what the plane leaves stays under the band's top; past that the plane can miss a crossing, and then no meeting carries the reach. State the condition at `LEVEL`, in F59 and wherever the claim is made, with who guarantees it (what tier 3 holds an edge to, and what `placement_band` does where a trim's error is past the band). If the code can ask it for a line, at the door, ask it.
2. **M2.** PR 10152 re-words the README's paragraph on two curves of one surface. Read it as merged: it must be true of a cone's and a sphere's square surface too, with the plane kept near one square to the carrier.
3. **M3.** One small row in the fast set, in `geom-brep`, red when `square` gives the plane with no share.
4. **M4.** Is the doubled share the exact bound at tangency, as the review derives, or an allowance? Write the argument that is right, and a row that is red with the share taken once; or say why none can be.
5. **N1.** The share goes into the window's reach too (`region.rs`, where a root in the band of an edge's end is dropped). A row if a shape shows it.
6. **N2.** Does a tracker row hold the debug assertion in `plane_surface` near an apex? If not, file it.
7. **N3.** Take the cost again as the review did, on a quiet machine: at the door, `f64` and `Interval`, circle, ellipse, spline.
8. **S1**: the "leg's plane" prose, as a class, in every reader. **S3**: a two-variant type for the family. **S4**: a named type for what `square` gives, so that no caller can drop the share without a word. **S5**: weigh. **S6**: a row for a limit, or cut the figure.
9. **S2, one home** for the rows' `Tally` and `enclosed`, now written three times and a half, with the region's sense bit carried.

**Take, from PR 10152's review**: the structural items that it left to you (the third `Read`; `tube` beside `Family`).

**And one mend.** The torus's parallel leg refuses 28 stations of about 23,300 near an equator that main reads, since its hand-over to the plane is early and leaves nothing in the reach. Your unit holds the plane's remainder in the meeting's reach and hands over at 1 in 8. **Do the same for the torus** if it is less code than two policies: `square` then has one. PR 10152 filed the row, with the shapes; it closes with this. If it is not less code, or a wrong side shows, leave it and say why.

**Checks on your final head**: the `ci` profile of `geom-brep`, `topo` and `sweep`; this unit's rows and the crest's at the three eps and both scalars; `recourse_roster` by name; clippy, fmt, every gate with `GATE_BASE` set to the main that you hold, rustdoc on both crates, `work.py lint`. The author's mutants that your change touches, the review's halved share, and yours. If the torus's arm changes, PR 10152's sweep of legs against the closed form again: no wrong side, and the 28 read.

**No review follows, so the orchestrator reads your diff whole.** The PR body is mine: tell me what is untrue in it.

**Report** as `CONE PARALLEL FIXED <head>`: each item, the checks with counts, the mutants, the cost table, the body's errors.
