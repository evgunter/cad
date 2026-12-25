# Fix pass: PR 10920, a volume is a sum beside an enclosure

The review: `briefs/reports/review-pr-10920.md`, APPROVE-WITH-FIXES at `746009445e5`; its rows are `scalar/review-volume-sum` @ `fc053bf3794`. The branch is yours again.

**Decided: finding 1 does not stop the PR.** The brief called a sign that decided on main and does not here a stop. It is met only where a volume is about `1e-16` of its own flux terms, which is thinner than any admitted ε by many orders. So the fold stays as it is. The body says what is true: an enclosure can be a few ulps of the flux terms wider or narrower than it was, with the review's counts (131 narrower, 21 equal, 17 wider of 169; at most `1.3e-15` m³), and that no body lost a sign.

1. **What is told holds when it is typed back** (finding 2): `holds_at` widens over the expression that `relation_step` reads, one sum and then one allowance. Then `claim_walk` reads one volume once (style), and your moved row goes back to asking it beside a quadrature. If it does not come out in a few lines, file a row (P2) and say so.
2. **The doc link** at `props.rs:2130`, and the doc gate's workspace pass run to its end (finding 3).
3. **`cargo fmt` in the demos** (finding 4).
4. **Rows** (findings 5, 6, 7): take the review's; the slow set where they take 0.25 s or more. The two mutants that stay green (the claim's rounding exchanged; a closed-form face's carry dropped): the first is worth ulps and needs no row. For the second (finding 9), say by its type that a closed-form face takes no carry, if that is so; else one line where it is added, on when it happens.
5. **`AtRestPolicy::reported`'s doc** (finding 8), and the class: every doc in `props.rs`, `settle.rs` and `value.rs` that still speaks of midpoints, half-widths, zero pads or "four fields".
6. **One bracket, one spelling** (style): readers that want two ends call `volume_bracket()`; `held_volume()` goes. The four rows that assert on `closed` alone ask the whole bracket's width. For the 105 times `.expect("a certified volume")`: a short way for a test or a demo to ask for the four numbers of a certified body, in one place, if it makes those lines shorter than they were on main; else leave them.
7. **A dual** (claim 6): one line at `quadrature` on why it is `None` there.
8. The row `volume-bracket-ends-are-t-fields-…` closes with this PR: its text says what was built; I set the status at the merge.

Merge main in when PR 10933 is on it (`validate.rs`), and use its `less_between` there. Report the head, and what moved.
