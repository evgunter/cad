# Fix pass: PR 10905, a search hands out what it found

The review: `briefs/reports/review-pr-10905.md`, APPROVE-WITH-FIXES at `4ea3e538200`; its rows on `scalar/review-search-found` (`f31dfc245`). Every finding is taken but 9, which is main's. Merge main in first: PRs 10894 and 10936 are on it, and `from-computed-sites.sh` changed in PR 10927.

## The construction (findings 1, 2, 5, 6, 8)

`closest_pair` gives its pair four kinds of tangent, and finding 8 says that nobody needs one: `meeting` replaces the walk's and the pose's, `at_an_angle` strips `polished`'s, and in `stored_beside` the tangent can only do harm. A number whose tangent no reader wants should not be handed one, right or wrong. DL5.3 says what it is: code reached through a dual's value returns a selection.

1. **`closest_pair` returns `[T::Value; 2]`**, and `end_of` and the four cases go. `Span::beside` returns the pair on the value channel too.
2. **`stored_beside` takes the member's place as what the search found.** `Member::Edge(edge, u)` holds `u: T::Value`, and the door gives it the tangent that its own equation has: the member's foot of the span's point, `foot_step`, whose divisor stays off zero at any angle. The doc's sentence, that the way `u` moves does not enter, is then true of every real tangent, and the door can no longer be handed one that is not. If you see a shorter true form, take it and say why.
3. **The walk and the pose** read their pair between the polish and `meeting`. Where those readings only decide, they read the value view; a pair becomes a `T` once, in `meeting`, with the equation that it solves. This also ends most of the `[s, t].map(Real::without_tangent)` (style 3): a place is a `T::Value` until it is handed out. Go as far as this goes with no public type changed but `Member`; where it stops, say in the body where and what holds the number there.
4. Rows: `a_shallow_searched_crossing_at_the_storing_door` and `a_searched_pairs_tangent_at_the_storing_door` come in as assertions: at each pose of the review's table the stored tangent is finite and holds the exact one, and it is no wider than the base's by more than the box accounts for. If the tight figures cannot be held (the review rightly says that the base's rested on a false zero), print yours beside them in the body.

## The witness (findings 3 and 7)

The public door `reads` answers alike with the fix in and out, since `polished` finds the foot again. So first answer: is there an input for which `reads` keeps the clamped witness (no foot found, or one moved past the window), on a component whose runs cover its span?

- **If there is**, that is the row, through `reads`, and `moving_as_foot` reads its step at a place that is off the foot by up to the pad: say so in its doc, with the order of the error (pad × curvature).
- **If there is none**, the witness is a search's product that is never stored: it returns `T::Value`, `polished` makes the `T`, and `moving_as_foot` and its row go.

## The other findings

- **Finding 4.** `T::found` with a step that hands back its argument is an unlisted zero tangent. `from-computed-sites.sh` rosters its callers by file and function, as it does the net entry's; a call off the roster is red, and so is an entry that calls it nowhere. Its message says what a caller owes: the equation that the number solves. `Link::lowest_on`'s lane adds itself.
- **Style 1.** One `foot_step`. `store_foot`'s dual body, `tangent.rs` and `pair_section.rs` each write the same equation; it belongs in `geom`, beside the foot.
- **Style 2.** The module and trait docs of `StoresFoot` say what it is now: the scalars that a root is stored at, a foot among them. Leave the name, since other lanes build on it.
- **Style 4 and 5.** The reflow, and `polish.rs`'s "taken at `T`".
- **Claim 8.** In the body, name the listed place steps that a dual reaches by type (`run_window`), and what their numbers go into.

## Checks

The digests of the review's `digest_rows.rs`, head against the merge base: `f64`, `Interval`, both `Sym`s and the *values* at both duals stay equal to the bit. Then `geom-brep`, `geom` and `topo` fast, `editor-core`'s `coincidence_door`, the gates, clippy. The comparison that you are running now is of the old head; let it finish only if its answer still serves you.

Mark the PR's body with what moved: at a dual, which stored tangents differ from the base and by how much.
