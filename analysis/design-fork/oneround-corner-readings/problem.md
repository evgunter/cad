(ONEROUND orchestrator) You are a DESIGNER. Read `docs/prompts/designer.md` in full first: it is binding, and it says what your report holds (≤150 lines). Another designer has the same statement. Neither sees the other's report until both are in. Write your report to `~/.local/share/cad-work/corner-fork-<your letter>/report.md` in your own container, then send it to me as one message (the whole report, not a path). Your letter is in the line after this paragraph. Do not read any branch under `analysis/`. GitHub is `gh api` REST only.

YOUR LETTER: (A or B; each designer is given its own)

THE PROBLEM. What the injective chart's touch, reach and cover read at a corner where two edges meet, and how a cell's overlap with a periodic face's extent reads a whole-turn window, once neither holds an ulp slack.

The setting. Ev's answer on PR 8299 is now on main in `crates/geom-core/README.md`, "Float rounding": nothing at `f64` holds a rounding bound; what must account for rounding is evaluated at `Interval`, whose enclosure is the bound; and a charge goes with its site's re-posing. PR 9030 (`oneround/chart-turns`, merged) removed the injective charts' ulp slack where a turn or an extent is read. It had to keep the slack at the readings below, because valid bodies that main embeds refused without it. These readings are in `crates/topo/src/injective.rs` (read its module doc, which states each rule with its `few_ulps` or `chart_slack`):
- the touch: `few_ulps` at `corner_cut`'s strictly inside, `line_on_side`, `vacuous`'s touch, `present_chart_in`'s cell past a line, and the zero-width guard;
- the cover and the reach: `inward`, read by `covered` and `meets`;
- `sheets`' overlap of a cell with a copy of the face's extent on a periodic axis (`chart_slack`).

Facts in the tree (main):
- `few_ulps` (`injective.rs`) and `chart_slack` are the slacks.
- `turn_from` sizes a whole-turn window as a turn's enclosure wide.
- `clearance::image_ends` and `pcurves::Lift::joint_reading` give an edge's end at a corner as its joint's enclosure: the hull of the meet and both images' own evaluated ends.
- `Iso::at` gives a line's held value.
- `crates/sweep/tests/a_reflex_corner_on_a_cells_side.rs` holds the reflex-corner bodies below (slow set).
- EMBEDSMOOTH holds a P3 row on the same question from the other side: `work/embedsmooth/the-reach-reads-a-joints-enclosure-and-the-touch-its-held-value-so-ks-tie-is-open-again.md`.

The lane's measurements, on an experimental tree with these slacks deleted. These are its claims, recorded in `work/oneround/the-touch-reach-and-cover-read-a-corners-two-readings-within-few-ulps.md`; read that row whole and re-run what your argument rests on.
- **Class 1, a corner.** With the touch, reach and cover read exactly, four `f64` bodies that main embeds refuse `Uncertified { …, Departure }`: a reflex chart corner whose vertex lies on a walk cell's side (the bar on the donut's meridian plane `T ∪ P`; the notched half donut `T − P`; the vertex on the box face `T ∪ P`; the coaxial seam mirrored). A fifth, the mirrored notched half donut, which main refuses in six seconds, ran past ten minutes.
  - Bisected on the bar, it holds only with both the reach and cover's `inward` and the touch's cell-past-a-line slack restored.
  - The decisions that moved: the reach read an edge into a cell 182 times, the cover read a side uncovered 6 times, the touch read a cell past a line as not outside it 835 times, and the zero-width guard read a width 674 times.
  - The row's reading (not traced to the cell): at a corner the reach reads an edge's end as its joint's enclosure, so the end passes the other line by a rounding, while the touch reads that line's held value. These are two readings of one vertex.
- **Class 2, a periodic overlap.** Read exactly, four `f64` rows that main embeds refuse on `Departure`: the half cone cut through its axis, the cone wedge past a half turn, the cylinder–cylinder tee, and the cut rod with a right-angle stub.
  - The only decision that moved on the two cones was this overlap, read as met 1,421 and 1,008 times.
  - The row's reading: a whole-turn window is a rounding past a turn, so that every angle has a value in it. A cell at its end therefore overlaps the next copy of the extent by an ulp-wide sliver that is the window's own start again, and read exactly the cell meets two copies, `Local` at every depth.
  - The walk's grid is cut on that window, so an answer here binds it.

So two things are undecided, and they are yours to frame:
- **C1:** which reading of a corner's end the reach, the cover and the touch share (or whether they should read one thing at all);
- **C2:** how the overlap reads a whole-turn window's overhang past a turn, or whether the window should overhang at all.

Whether these are the right questions, whether they are one question, and whether the answer lives in the chart, in the joint's reading, in the window's sizing or in what the walk is cut on, is your call (designer.md §1). Any answer is measured on the bodies above, at both scalars (`f64`, `Interval`), with these slacks deleted. A measurement that decides between final states is worth running; a whole build is not owed.

WHERE TO LOOK.
- `crates/topo/src/injective.rs`: the module doc, `few_ulps`, `chart_slack`, `turn_from`, `sheets`, `corner_cut`, `line_on_side`, `vacuous`, `present_chart_in`, `inward`, `covered`, `meets`.
- `crates/topo/src/clearance.rs` `image_ends`; `crates/topo/src/pcurves/lift.rs` `joint_reading`; `Iso::at`.
- PR 9030's body (`gh api repos/evgunter/cad/pulls/9030 --jq .body`).
- The two rows named above.
- In `crates/geom-core/README.md` "Float rounding": the consumed-extent and selection bullets, and "Re-posing, never charging".
- DESIGN `[verdicts]`, `[simple.conditioned]` and `[placement.frame]`.

The session box is 1e3 m; admitted ε run from 1e-6 down to about 2e-13. Ev's standing condition (PR 8299): a newly refusing class goes to Ev only where it would refuse geometry someone is likely to write naturally.

Report as designer.md §5 says.
