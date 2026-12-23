RE-READ 2 of PR 10104, section 1's change alone, frozen head 7eabfa5dc3e against the main merged in it, 581ee821d.

VERDICT: MERGEABLE, as far as this change goes. My MAJOR 1 is closed, and I found nothing that main builds and this head refuses. No new MAJOR or MINOR; four NOTEs. The rest of the PR's evidence (the author's long runs, the body) is yours, and I did not look at it.

Your form is better than the one I proposed. The lobes row shows the difference, and it is red under mine.

One row pushed to scalar/review-folded-run, on top of 7eabfa5dc, no trailer: `a_walls_run_past_a_vertex_of_its_ruling_folds_back_by_the_record` (for claim 3). Green on the head at three ε. fmt is clean; I did not run clippy on it.

## New, all NOTE

**1. The corners are not always read in the run's order. DEMONSTRATED, sure.** `corners_on_chord`'s doc says "read in the run's order". `folds_back` leaves pairs out with `swap_remove`, which moves the last leg into the gap. A planted run with a triangle inside a pair that is left out gives a triangle corner ahead of its place: x = 1.8, 2.2, 1.8, 1.8, 2.0, 2.0, 2.2, 1.8, 2.6, 2.6. It can only move which refusal is given. `Vec::remove` makes the sentence true; or drop the sentence.

**2. Which refusal is given hangs on the end the run is read from. DEMONSTRATED, sure.** Planted: corners at +5, +15, −30 and +20 ε, area Zero. One way it is `Escalated` (the 5 ε corner), the other way `JoinDesync` (the 20 ε corner). Both refuse, so no body depends on it. Reading every corner, with a definite "off" winning over an in-band one, would remove both this and note 1.

**3. The wall's reading had no row. DEMONSTRATED, sure.** Refusing a wall's corners outright left all 20 rows of `folded_run_rows` green. The pushed row is red under that, and under "measured from the whole ruling", at three ε.

**4. Two edge cases of a run that ends where it began. DEMONSTRATED on planted runs, sure; never seen from a public door.**
- Every edge cancels, so there are no corners: the run now folds back and takes the tie, where before it refused. Nothing is enclosed, so the answer is sound, but no text or row says it.
- Straight edges are left and the chord has no length: `Line::chord` has no direction there, so the distance is poison and it reads `Escalated` rather than "off". It refuses, with a diagnosis that says nothing.

## The claims

1. **Holds.** Seeds 5333 and 5564: all twelve ops answer as main does (36.1775, 36.425). My public row and the three slit-and-tie rows are green at three ε. Fresh seeds, default ε, 7,176 lines compared with main:
   - the author's four families, 1,699 lines: 9 drum ops newly build, the rest identical;
   - four near and kinked families of my own, 5,477 lines: 6 move from `Escalated` on main (5 build, 1 refuses `LineWedges`), the rest identical.
   - At 1e-6 and 1e-12, 880 lines of the kinked family: identical.
   - No op that main builds was refused or changed.
2. **Holds.** Two lobes refuse from 1.05 ε up to 25 ε and fold back at 0.95 ε and below. A corner past the chord's end refuses, on a plane and on a wall. A curved edge left over is never asked. Each has a row that reddens under its mutant.
3. **I found no case where it is wrong.** The edges left on a wall are rulings, so the run stands on the ruling between its ends to ε, and the segment is that ruling. A corner past either end refuses. A chord that then leaves the ruling is refused at the chord (my sweep at ea9289ea5: about 1,540 planes at each ε). Planted only: no public scene of mine reaches it.
4. **Not falsified in public scenes; true of planted ones.**
   - One corner between 1.05 and 1.95 ε off still reads area Zero (the mean width is half the height), so main's code would hand it to the tie, and this head escalates. Refusing in band is right by the kernel's own rule.
   - I looked for it from outside: three wedges, each moved on its own by up to 0.9 ε, tilted or not. 19 runs in those families reached the new question, with wedges up to 0.95 ε off the line, and all gave main's answer. The scenes that would put a corner beyond ε were refused earlier, on both trees.
   - Against ea9289ea5: that head refused every Zero that no record explained, so by reading nothing that it built can be lost here.
   - On the end it is read from: see note 2.
5. **Holds, by reading.** `corners_on_chord` has one caller, inside the `Sign::Zero` arm. `folds_back` measures nothing.
6. **Holds.** Under "every Zero goes to the record", five rows are red, the two lobes, the two arcs and the corner past the end among them. With the width question taken out, two are red: `a_run_past_a_vertex_of_its_chords_line_…` and `a_run_with_a_corner_in_band_…`. Also red: a curved edge read by its ends, the whole line for the segment, and an off corner passed over. One mutant stays green: asking the corners that stand at the chord's own recorded places too. It changes nothing unless a chain of records puts a place more than ε from the chord's end.

Not run: `sweep`, `topo`'s full sets, the gates, and the change to `slit_tip_on`, which is outside this brief.

## Before a merge
Nothing here must land first. I would take note 1's one-word fix and the wall row; notes 2 and 4 can follow or be declined.
