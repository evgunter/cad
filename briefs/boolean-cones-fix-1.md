# PR 9597 (the Boolean's cones): fix pass 1

From the ONEROUND orchestrator, 2026-12-19 at about 05:20Z. Both reviews were read on the frozen head `c09532049e`. Read both in full, appendices included: their mutant switches and kill rows are there. This list is the adjudicated union.
- Review 1: `oneround/review-boolean-cones-ee349138` @ `e2c8bb8e2a`, `review/PR-9597/report.md`.
- Review 2: `oneround/review-boolean-cones-b370f8bb` @ `af9a93557f`, `review/PR-9597/report.md`, with `review/PR-9597/instrument.patch`.

In the body, cite this fix list, not either review's branch.

Neither review found a reach that is wrong against the consumed-extent bullet. What blocks the PR is that nothing pins it, and a class that moves.

## Ruled MAJOR

**1. The core is pinned by nothing** (both, demonstrated).
- `Dir::of_bound`'s Conic and Bisector arms can go back to the base's lever (`Exact(extent)`, `Exact(arm)`), or be read from above alone, and the topo gate suite stays green.
- The site mutants survive as well:
  - `cone_classes`' queried edge, and `recl`'s flanker, at the base's lever;
  - `recl`'s line from above alone;
  - `line_fans`' opposite ray carried to another bound's extent;
  - a corner divider at `next`'s reach alone, or collapsed to one bound;
  - an apex divider handed a reach.
- Review 1: 11 of 16 survive. Review 2: 9 of 13.
- The rows pin the records on `BoundSupport`, never what the cone is handed, and every fixture sets reach = `Exact(extent)`.

Do:
- Lift both reviews' kill rows. Review 1's kill F, F2, J, A and B; review 2's kills the Conic mutants.
- Add rows so every surviving mutant goes red, or show it equivalent with the reason. This needs fixtures whose reach is NOT the extent: a curved bound read from below and from above, at each of the four sites and in the walk.
- The M2/M3 rows' bounded half too (review 2 MINOR 6).
- Re-plant both reviews' mutants and give the table: each mutant, the row that kills it, at the three ε.

**2. A class moves, and the body says none does** (both, demonstrated by hand-stated sectors).
- A curved partner bound whose extent (20) exceeds its reach from the vertex (about [10.05, 11], the lengths the PR's own departure row measures on the oblique rim), with a 100 m edge t rad off it, at ε 1e-9:
  - for t from 6e-10 to 9.5e-10, base reads Out (or On) and head refuses in band (`link_wedge`);
  - for t from 6e-11 to 8.5e-11, base refuses and head reads On.
- Both reviewers judge the head's reading to be the one the bullet asks for.
- Ruled accepted, with no question to Ev: an edge within 1e-9 rad of a curved bound's tangent is not geometry someone writes naturally (Ev on PR 8299).

Do:
- Find a body through the public Boolean that reaches the class, or show none of the obvious ones does (an oblique cone rim against a box edge, a cylinder's rim against a plate). Say which.
- Pin the class at the door both ways, with the reviewers' fixture.
- In the body: the class in both directions, with counts at the three ε, and for each newly decided answer how you know it is right.
- Make the base-against-head differential able to see a move: run it over fixtures with reach ≠ extent. Report its result.

## Ruled MINOR

3. **The red `gate ok`** (review 2 MAJOR 2, review 1 MINOR 1). It is main's red, `offer_rows::every_withdrawn_tolerance_stays_withdrawn`, filed in green. It is selected because the PR edits `offer_rows.rs`, and it is red on the merge base. Not this PR's.
   - Post one comment on the PR naming it, with the issue file, as the convention asks.
   - Fix the body's slow-set regex, which cannot match `boolean::refusal_routes::offer_rows`, and state what the slow set ran.
4. **The apex's `None` and its second source** (review 1 MINOR 2, review 2 MINOR 4).
   - `Divider.reach` is `None` both for an apex ruling and for a cut with no far side (`star::walk::cut_reach`), under the same invariant string. Give them distinct readings or strings.
   - The apex refusal and the five new `ClassificationInvariant` arms have no row. For each, add a row that reaches it, or show it unreachable (review 2: `vtxfac` diverts apex partners to `nappe_classes`, and `recl` refuses by `BoolSector::plane` first) with a debug assertion naming why.
5. **"Always at or past half a turn" overstates** (review 1 MINOR 3; review 2 NOTE 7 is the doc's "past half a turn", where it is 135°).
   - A straight-rung corner just under half a turn gets a divider inside its wedge. Say whether that is right. If it is, correct the sentence and the doc; if it is not, fix it and add a row.
   - The filed open point names `link::corner_fan` only; extend it if the case belongs there.
6. **The cut's far side is re-derived in `cut_reach` rather than minted by `Dir::drawn`** (review 1, SILENT), **and `line_fans`' Across line is read at its own reach rather than minted by the wedge** (review 1 MINOR 4, unsure). For each, either mint it through the one constructor, or state the deviation in the body with the reason and show the two agree.
7. **The two-cubes row gives every partner face arm 1e-6** (review 2 MINOR 5), so it passes whichever lever is read. Make it discriminate: it must go red under least-of-cone and under the base's lever, each alone.

## NOTE, file or state

8. A curved query edge's given sides are still read at its extent (review 2 NOTE 8, part B). If this is out of the unit's scope, file a row (`work.py new … --kind issue --program oneround`) and cite it; if in scope, fix it.
9. The tie claim is untested (review 2 NOTE 9). Add a row.

## Style

Take both reviews' style findings where you agree. Where you don't, give one line each in the body.

## Then

- One push to `oneround/boolean-cones`.
- Update the body: one line per item; the mutant table; the moved class.
- Run locally: topo's gate suite at the three ε, the slow rows of the edited files (by a regex that matches them), sweep's rows that reach these readers, the gates, and clippy with CI's flags.
- Send me at most 40 lines: the sha, item 1's mutant table counts, item 2's class and whether a public body reaches it, and the checks. Both reviewers then make a delta read.
