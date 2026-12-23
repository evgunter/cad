# Fix pass: the cone's door (PR 10050)

Read `briefs/_common-1222.md` first (branch `embed/w3-briefs`), then the PR's body and comments, then the review: `analysis/reviewer-compare/embed/PR-10050-R1.md` on the branch `analysis/reviewer-compare/embed-1222`. Read no other file there. **Branch:** `embed/cone-door-two-rulings`, frozen at `b602e7f00bb6b4baeafebebb723c872e650ab658` until you push to it; you are now its only writer. Fetch before each push all the same.

The review found nothing wrong with the reading. What it asks, as adjudicated:

**Take**
- **M1.** A row that is red where the stretch stops at the leg's start: the reviewer's `probe_the_band_before_the_start_has_a_row` (on `embed/cone-door-two-rulings-review-0d5aae`), as a row of `beside_rows`. Correct the "Red where" sentence. With **S11**: say per row which mutant it is for, and drop a red that no row shows.
- **M3.** The predicate's text in its four places (`ruled_region.rs`, `Legs::COMPONENT` in `region.rs`, `docs/predicate-dimension-audit.md`, `docs/K-REPORT.md`) says what is measured now, by one wording.
- **M4.** The square edge's sentence is true of `f64` alone. First ask whether `Interval` can answer it as well, cheaply (an edge square to the leg has one place along it, so both its ends are the stretch); if that is as simple as it sounds, make it true, with the reviewer's case as a row at both scalars. Else correct the sentence, and the row that passes for another reason.
- **S1, S2.** `no_station_beside_a_ruling_is_placed_on_the_wrong_side` passes on a door that answers nothing. Give the floor a fixture that must be answered, apart from the search (`docs/prompts/implementer-discipline.md` §8, shapes 1 and 3). The pinned count: compare each newly answered station with the closed form in the row itself, so that a change of the count for a wrong reason is red for that reason.
- **S3.** Drop-or-keep by the spelling the module gives for it: `k_stats::trial`, or `splice_superseded` as the nine other sites do. Work out which of the two is right for a reading whose undecided answer is followed by another reading, at `Sym` too, and say so where it is called. If neither is, say why, in one sentence there.
- **S4, S5.** The two module docs say what comes first now, and which bound makes that reading sound. Move the kind test to where the skeleton asks its course for it, if that is a small change; if not, leave it and say why.
- **S7.** The paragraph on why the unit exists goes.
- **S8, N4.** One spelling of the band the door is handed: the rows call the production one.
- **S9, S10.** A sentence each, or a simpler fixture.

**Argued down**: S6 (the plane's point against the run's origin: both lie on the leg's plane by construction; add half a sentence only if you agree it is not plain). N2 is a row of CPAIR already (`a-cone-rulings-direction-is-rounding-near-the-apex`); add the reviewer's count to it if it says something new. M2 is mine, in the PR body.

**One thing outside the review**: the unit's author saw the `system-libm-calls` gate red on this head. Find out whether it is this diff's, and mend it if so.

**Then** merge `origin/main`, and run on the final head what the common rules ask for `topo` and `sweep`; the author ran nothing whole on it before the review. Re-run every mutant of the reviewer's table and give the table again.

**Report** as `CONE DOOR FIXED <head>`: what you did for each item, the checks with counts, and what is untrue in the PR body now.
