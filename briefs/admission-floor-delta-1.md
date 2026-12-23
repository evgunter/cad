# PR 9580, delta read 1 (both readers, the same brief)

You reviewed PR 9580, the admission floor, at `1050bbf5ad`. Read what the fix pass did with your review and the other one, on **`738dd97d0c`** (`oneround/ev-admission-floor-wip`, frozen for you). The PR's own branch gets that head, plus what the suites or you make it change. You work at the same time as the other reader, and neither fetches the other's delta report. The two first reports are both open to you now: `review/PR-9580/report.md` on `oneround/review-admission-floor-a872c582` and on `oneround/review-admission-floor-7ccd20cb`.

**What changed in the design since you read it.** Ev approved it on 2026-12-22, on the PR: the door asks a carrier's whole stored extent (each stored point's coordinate plus its radii), against the session box scaled by the run's reach over the box's diagonal; the radius counts along every axis, a circle's own included; a cone's apex is not asked until the cone is stored in STEP's form. Do not reopen that. Read the PR's body and comments on GitHub, then the lane's account on the branch: `analysis/oneround/admission-floor/BODY.md` and `COUNT.md`.

**Read:** the lane's own commits since `1050bbf5ad`, and what its merges of main decided beyond text (`git show --remerge-diff <merge>`; first-parent log). Not main's own text, and not the whole unit again.

**Decide, for each finding of your own first review:** fixed, filed (the row exists), not taken with a reason that holds, or not done.

**Claims to falsify:**

1. **No reading between two admitted carriers passes the budget**, 32 unit roundoffs of the box's diagonal, in any family the rows hold. The `in_the_box` and `at_corners` draws reach what the door admits, corners and large radii included.
2. **The family rows call the sites' own formulas.** A fault planted in a site (`pair_section::torus::sphere_gap` was the one that got away) turns its row red.
3. **The door is pinned.** The 23 mutants of `mutants4.py` are red for the reason each names, and the first reviews' surviving mutants are among them or cannot be posed any more.
4. **Every door that admits a body asks the extent, after the box**, with one predicate; a body past the box keeps the box's refusal.
5. **The refusal's words** say what is so, and its recourse is what `[tolerance.recourse]` in `docs/DESIGN.md` allows for a limit of the kernel.
6. **The importer** holds a slender cone's and a cylinder's ruling at the foot of the point it runs through, and that changes no line's points beyond rounding.
7. **`COUNT.md` leaves out no body someone would draw naturally** that main builds and this refuses. This is the one finding that would take the PR back to Ev, so name such a body with its size and its ε.
8. **No row that ran at ε 1e-12 stands down now**: each is keyed to the least ε, in the slow set too, and main's rows of the last days are among them.

**Also** `docs/prompts/reviewer-style-lane.md`, on the delta.

**Runs:** probes, mutants and single rows as you need. The lane is running the suites at three ε and the tour on this head, so do not repeat those.

**Report:** `review/PR-9580/delta-1.md` on your own review branch: the ladder verdict; each first finding's state; MAJOR / MINOR / NOTE, each DEMONSTRATED or BY-INSPECTION; then Style. Do not name your model, and put no co-author trailer in your commits. Push once, send the session that dispatched you the sha, the verdict and the counts in at most 30 lines, and end the turn.
