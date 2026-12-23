# Fix pass: a spline trim's certified error (PR 10153)

Read `briefs/_common-1222.md` first (branch `embed/w3-briefs`), then the PR's body and comments, then the review: `analysis/reviewer-compare/embed/PR-10153-R1.md` on the branch `analysis/reviewer-compare/embed-1222`. Read no other file there. Its probes: `embed/spline-trim-error-review-e3b2af`.

**Your branch is the PR's, `embed/spline-trim-error`, at `488790f40600774bbc18b21a1119e7ed7a6401e5`.** You are its only writer, but for one slow row that its author still has running. Merge no main unless the PR conflicts with it.

**1. M1 is taken as a MAJOR: a wrong side, on a body that validates.** An edge that the face uses twice is no stop and enters no error, and the door counts parity between its two rows' images. So a cell in the gap between them reads `Outside` at an edge with the face on both sides. That no door mints such a pair of rows today is no defence: the two rows are certified each for itself, and nothing in the tree says that they agree.
- The cell must read `Undecided` there, or `Inside`, and never `Outside`. Main's `Undecided` is right.
- Do not make the edge an ordinary stop without weighing it: a cell on a tube's seam or a strut is decided today, and a stop would lose it.
- One way to look at first is the placement: a gap point lies within the rows' errors of an image, so a door placed at no less than those leaves it undecided. If you take it, argue what the bound must be (one row's error, or both), at the joints as well, and where one row certifies nothing. The choice is yours.
- Ask the same of a **seam**, whose two images lie a period apart, and of a face whose carrier is no spline: does its door read two rows, or the edge in space? Say which, with the function.
- Its row: the review's strut with two rows, at the three gaps; and a seam or strut whose rows agree, whose cells stay decided. Both red under the mutant that reads the errors nowhere.
- Correct `spline_stops.rs`' header, which says why such an edge is no stop (S10).

**2. Take**: T1, T2 and T3 (rows; the review's iso-corner probe is T2's), T4. S2 (the sentence, and first whether check 2's premise holds on the new path: if it does not, that is code). S5 (say what the two closures' readings are, and which way they part). S6, S7. S9: a register for what the code computes with; for the rest, cut the figure or say where it was taken.

**3. Weigh, and say what you did and why**: S1 (one variant with two meanings: two variants, if the match in `placement_band` gets simpler by it), S3 (one dispatch for the certificate and its error), S4 (one spelling of a range taken to the domain), S12. Each is worth doing where the result is less code. N3: is there a body at `Interval` with weights of real width? If a door makes one, it is a finding of its own.

**4. The tracker rows** that the PR carries. The author names three sentences that are untrue: "(m, 2m)" does not say what `m` is; the tour's verdicts and cost are of a build before the station's term; the row's opening describes main before the change. Correct them, and claim 9: 95 cells go from decided to undecided, all where the chart lies 12 to 15 eps off its edges.

**Known, not yours**: PR 9999's row `a_head_ends_where_a_spline_face_does_and_not_at_a_seam` changes one expectation where the two branches meet; whichever lands second mends it.

**Checks on your final head**: the `ci` profile of `geom-brep` and `topo`; the slow rows of the files you edit; your new rows and the unit's at the three eps and both scalars; `sweep`'s `ci` profile; `recourse_roster` and `certified_endpoint_census` by name; clippy, fmt, every gate with `GATE_BASE` set to the commit of main the branch holds, rustdoc on both crates, `work.py lint`. Mutants: the author's six on the final head, the review's five that survived, and yours for M1, in one table.
Then the tour once, against the figures in the body.

**A second reviewer reads your head.** So say in your report how M1 was mended and what you did not take, as claims that a reader can test.

**The PR body is mine.** Tell me what is untrue in it.

**Report** as `SPLINE TRIM ERROR FIXED <head>`: each item, the checks with counts, the mutant table, the body's errors.
