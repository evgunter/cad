# PR 8331 — fix list 4 (after the second delta read of 91d8b9a9f27)

The read's verdict is APPROVE-WITH-FIXES, no MAJOR: 300 of 300 cells at ε 1e-12
mesh closed and within δ, the split is order-free on the reviewer's patch,
the join's arms have rows that go red. This list is the last one. Work it
in order; push when an item is whole; read `docs/prompts/implementer-discipline.md`
again if your context has compacted. Report ≤80 lines.

## 1. `join::landing` and `flip`: the ruling, and one bounded measurement first

What is established (your measurement A, the reviewer's control, and the
reviewer's unit probe): on a face whose lane reads folds on its own triangles
and whose apex has a normal, every triangle that would land is read as a
fold first by `validate::folded` (7 of 7 at unit level, and no case lands
that is not a fold), so the fold cure re-lays it before the join sees it.
`split` ran 76 times in the reviewer's 300 cells and `landing` answered
`None` in every one. What can still reach it, by reading and with nothing
built: a face whose apex has no normal (`AnalyticRow::normal_at_singular_points()`
false: a cone's apex, a spindle sheet's), and a face whose lane reads no
fold on its own triangles.

**1a. Measure (bound: 30 minutes of your time, then stop and report what
you have).** Through the public doors only, try to build ONE body that
hands the join a side whose split point is its own triangle's apex on a
face `folded` does not read: the natural candidate is the rod pose moved
to a cone's apex (a section passing within the allowance of the apex, the
analogue of the two chord points 1.49e-11 either side of the ball's axis),
at ε 1e-12 and ε 1e-9. Log whether `landing` answers `Some(apex)`. If the
body refuses before meshing, record the refusal's payload and raising site
(not its text) and stop: do not go looking for a second candidate beyond a
spindle sheet if that is cheap.

**1b. If a public door reaches it:** `landing` and `flip` stay as built,
and that body is their row (a row through the door, beside the unit rows).

**1c. If none does:** the cure goes and the guard stays. A side whose
split point is its triangle's apex is REFUSED, typed, before any cut is
made (read every side first, so the answer cannot turn on the order the
sides come in); `flip` and the landing phase's re-reading are deleted, with
the rows that held them; the stray-vertex and two-apex refusals stay as
they are; `split` is the cuts in order again. The reasons: a cure no door
reaches is a mechanism nothing needs, and this one carries a property
nothing has shown (your own caveat: two landing sides whose flips
interact); without any guard the same input is a silent fin, which a
fail-loud kernel does not leave possible on an input not shown unreachable.
Reuse an existing refusal variant if one says exactly this; mint one only
if none does. The unit rows on `across_the_pole()` become rows of the
refusal (note the reviewer's NOTE: under the merged fold read that patch's
pole-side-only split now refuses `FoldedTriangle`; a row must say which
refusal it holds and go red if the other is returned). File one row on
TESSLANE's slate for the class (P3, M): a split point on its own
triangle's apex refuses where a cure is possible, reached by no body
today; what would re-open it is a body through a public door, and the
cure's first row is that body. Put the 1a measurement in it.

Either way, true the text that describes the old path:
- the closed join item's "the face runs no fold round" is of the earlier
  head; on this head the ε 1e-12 cap runs one fold round and the join is
  handed no side there. Say what is true now (present tense, no history).
- `spline_section_trims.rs`: the rod row's doc says the join splits it
  there (`join::landing`); it is the fold cure now.
- `join.rs`'s own docs and the PR-body paragraphs (Order / Planar faces /
  Since main's fold-read merge) to match whichever of 1b and 1c landed.

## 2. Three mutants no lib row sees (DEMONSTRATED by the reviewer)

- `schedule.rs`, the leaf test: with `!p.count.is_finite()` removed, 0 rows
  go red. `a_half_whose_count_does_not_read…` is named for the half and
  cited for the root; the root that does not read has no row. Add it.
- `chords.rs`, `Side::over`'s unread arm: with the arm asking nothing, 0
  rows go red. The real-image row is not buildable (accepted, your
  `NoGeneralLane{Pose, Azimuth}` measurement stands); hold the arm at unit
  level, on `Side::over` itself.
- `trimmed.rs`, the fold rename's narrowing (`UnresolvedWinding` on the
  curing face only): with the narrowing undone 0 lib rows go red; the
  reviewer did not run `sweep`. Run that one mutant against the `sweep`
  rows that would see it and name the row that goes red; if none does, add
  a lib row. The debris test there is a `matches!` on one variant and one
  face whose reason ("nothing else reaches the arm") lives in a commit
  message only: one line of invariant at the site.

For each: the mutant, the row, red then green.

## 3. Numbers

The reviewer did not re-take the yardstick or census numbers on this head,
and the fold-read merge moved meshes (the rod's coarse cells are 41/82 and
57/110 now). Every number in the PR-body text you hand me must be of the
final head, or say which head it is of. Re-take what the merge could have
moved (the yardstick's five counts, the 1e-7 circle's fold cells, the rod
cells); the census and sweep totals may be quoted from hosted CI on the
final head rather than re-run.

## 4. Not asked

`keeps()` reading the test's own floor (a necessary condition, weaker
than the premise; `premise_holds` is the stronger read) stays as it is.
The three slow rows your B/C run did not read, and mesh at ε 1e-6 and
1e-12, are hosted CI's on the final head.

## Report

The 1a measurement first (body, ε, what `landing` answered or the refusal's
payload and raising site), which of 1b / 1c landed, each mutant's row,
the numbers, the revised PR-body paragraphs in full, rows filed, final
head sha with `gate ok` read from the run record. Then push nothing more.
