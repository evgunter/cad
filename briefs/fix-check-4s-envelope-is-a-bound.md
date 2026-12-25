# Fix pass: PR 10923, check 4's envelope is a bound

The review: `briefs/reports/review-pr-10923.md`, APPROVE-WITH-FIXES at `7c28d94db99`; its rows are `scalar/review-envelope-bound` @ `347f06b7ee0` (two red on purpose, for findings 1 and 3). The branch is yours again. All findings are taken but 2, which is PR 10933's and is with its lane.

1. **A floor less a bound is a lower bound** (finding 1). `Positivity::positive_held` answers both signs, and below zero it has shown nothing. Give a held margin the mirror of `upper_bound()`: a step for a number that every bound in it pulls *down*, which answers `Positive`, or is undecided over ends that reach up without end. Where no bound went in, the number is a reading and keeps both its answers; `Held` knows which it is. Use it at the four sites the review names (`reach`, `ApexFloor`, `net_incidence_past`'s `Lever`, the torus's `core`), after showing for each that the bounds in it do all pull one way. Then `positive_held` and `positive_bound` say one rule, and could be one function.
   - The row `a-margin-less-a-bound-answers-the-side-the-bound-does-not-show` (P1) is this class. PR 10934 puts its own table of such sites there. Say on it what this step ends and what is left; take the sites of that table that are one-line moves, and no more.
   - The body's "an envelope passes or is open" and DL5.2's *Not yet* list become true of what the code does.
   - The unit row's table: carry the "together" case on to a box of 4.
2. **A zero by identity is stored as zero** (finding 3). The verdict knows that the zero is proved, so the record's end is `0.0` there and not the band's. Take the red row; look for the body the review did not find: a pole or a row whose two terms are both zero by identity over a box, at `Sym<Interval>`.
3. **The verdict holds its band** (finding 5): `certificate()` takes none.
4. **Rows** (findings 4, 6, 8): take the review's; put each new row of 0.25 s or more in the slow set; `spiric_rim.rs` asks again what it asked before.
5. **The docs say what is stored** (finding 7): an upper end of what was decided, no more than the band's zero, and not "the end that was decided".
6. **The three terms no row holds** (the table's zeros): `incidence` in the Lipschitz floors of the cylinder and the sphere, in the cone's drift and the torus's core, and the apex's pole term. If one row each is cheap, write it; else one tracker row that names them.
7. **Style**: at each `Held::read(…)` in the iso, focal and spiric lanes, one clause on why no bound is in it. The audit calls the seam class a hull: if one of them does hold a bound, that is a fault, not a comment. `Arithmetic` gets a constant, so that no caller hands in the scalar's zero or two; `decided` is named for the cap that it is; the five imports inside functions say why, or move up.
8. Your own doc link (`trim_error.rs:3`).

Checks: `geom-brep`'s lib rows with the slow ones of the files touched, the review's rows, the gates, the doc gate. The bits at `f64` need no second look unless a formula moves. Merge main in when PRs 10933 and 10934 are on it. Report the head and what moved.
