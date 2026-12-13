# Fix pass: PR 9147, the ring composite states its enclosure

Both reviews are in (a concurrent pair, rows branches
`scalar/review-composite-r1` @ `8a44a2d0a` and `scalar/review-composite-r2` @
`86567da39d`). Read both branches' row files; you may read them, the
reviewers' isolation is over. The PR head under review was `4c9c76dfdd`.
Merge `origin/main` in first (merge, never rebase).
`docs/prompts/implementer-discipline.md` binds as before, foreground rule
included: never arm waiters or background chains for your own builds/tests,
and launch anything that outlives a 600 s call `setsid`-detached, then poll it
in the foreground.

**Held out of this pass: the f64 placement of a shallow root** (one review's
F1: at ε 1e-12, and at sines below 1e-3 at the default ε, the stored f64 root
stands bands from the model's root with reach about zero). It is being
weighed by designers as a design question. Do not change what the f64
bracket or reach means in this pass, and do not file a row for it. The
orchestrator sends the outcome. Do not touch the P3 wording row the PR
filed, either.

## Fixes

1. **The door reads the bracket where the walk proved it** (F2, demonstrated:
   at `Interval` the door refuses the walk's own bracket `Unbracketed`, two of
   three crossings on a curved rational cubic × 1 km cylinder at sine 1e-2).
   The walk proves each end's side at the whole end (`walk.rs` ~703); the
   door re-reads at `lo.lo()` (`certify.rs` ~3023–3052) and loses the
   proof. Read each end's side at the scalar the walk proved it at. Port the
   red row `r1_red_the_door_admits_the_walks_own_bracket_at_interval` as an
   ordinary row under a plain name. The stacked door lane
   (`scalar/the-door-takes-the-enclosure`) rewrites the same door around a
   `&impl Encloses` and keeps `changes_sign` at the caller. Keep your change
   in the caller's sign read, where it merges cleanly into that shape.
2. **An f64 bracket closes on adjacent floats** (F3, both reviews,
   demonstrated: a root near parameter 0 closes on 4 to 4096 floats after 64
   halvings, so `decide_each` answers `Stretch`). Halve until the midpoint
   equals an end (`!(lo < c && c < hi)`), under a cap that covers the f64
   exponent range (about 1100), rather than a fixed `BISECTIONS`. Rewrite the
   `BISECTIONS` doc (`walk.rs` ~109–116), which claims a stop that does not
   exist. Port both reviews' near-zero rows
   (`r1_red_a_crossing_near_parameter_zero_closes_to_adjacent_scalars`,
   `review_r2_rows::a_crossing_near_parameter_zero_is_read_at_one_or_two_scalars_at_f64`)
   as one or two ordinary rows. Then the PR body's "at f64 one or two
   scalars" is true. Re-read it after the change.
3. **One home for the bisection and for the bracket** (style, sure:
   `walk::sign_change` is a second `piece::sign_change`, whose module calls
   itself the one home, and `composite::Bracket` is `half_angle::Bisected`
   plus `crosses`; the two already disagree on what an `Interval` end is).
   Fold them. Fix 2's adjacency stop then lives in the one home, and every
   caller of that home gets it. A row or golden that moves for another
   caller is re-baselined, and the PR body says what moved and why. If
   `crosses` makes reusing `Bisected` wrong, keep `Bracket` and say why in
   its doc in one sentence.
4. **At `Interval`, `decide_each` on a crossing is `Stretch`** (F4, both:
   220 of 220 measured; both ends are proved on opposite sides and never
   overlap). This is a text fix. Correct the PR body's readers' API and
   `cross.rs`'s sentences (~732) so they say that `Stretch` is the normal
   Interval case. Do not port the red row that asserts otherwise.
5. **Pin the door's composite sign read** (F5, both: the mutant that drops
   `changes_sign("spline_composite_stored_root_bracket")` stays green). Port
   `review_r2_rows::the_door_refuses_a_composite_bracket_with_no_sign_change`
   and check that it reds under that mutant.
6. **`changes_sign` reads each end's sign, not the product's** (style:
   `sign_of(side(lo) * side(hi))` underflows to zero below about 1e-162 and
   passes a bracket with no sign change; this predates the PR for the conic).
   Read the two signs apart, as the walk's `closed` does.
7. **`past_the_end` on the `Meter` arm** (F7 and a style note): its doc
   (`walk.rs` ~990–997) promises a chord bound that the `Meter` entry
   makes vacuous. Make the doc say what holds there. Pin the arm directly
   with a row that goes red when the arm is removed, not only through
   `curved_lane_spline_rows`.
8. **Fixtures that can go red** (style, both): `enclosure_rows` is single
   straight Bézier pieces crossing at t ≈ 0.3 at a fixed `ZERO = 1e-9`.
   Add a knot crossing, a curved or rational carrier, a crossing near either
   end, and one near parameter 0. Let the rows run at the run's ε rather than
   a fixed one. Where the exact `point` oracle cannot follow (more than one
   piece), use an exact sign test at the bracket's ends, as the reviews'
   oracles did.
9. **`end_rule_rows::the_spline_count_reads_a_joined_end_through_the_trim`**
   (style, both) accepts `In | OnEdge` while its doc says the zero stands
   `2K·ε` inside. Assert the one reading the premise implies, or correct the
   premise and say which ε produced `OnEdge`.
10. **Words that name causes the PR removed**: `Unsettled::Reach`'s doc and
    `said` (`roots.rs` ~179–185, 205) still blame shallowness, and the
    composite's `Reach` now comes from `Each::Stretch`, `decide_every`
    reading `Neither`, or an unbounded speed. Sweep the other user-facing
    texts. Also `admit_stored`'s doc (`certify.rs` ~2997–3003), which omits
    the composite, and `piece.rs` 1–4 once fix 3 lands.
11. **`settle`'s `Touch` arm** builds a bracket nothing reads (a touch is
    never proposed). Remove it, or make the arm unrepresentable.
12. **SPLICE's row**
    `work/splice/a-joined-ends-run-is-certified-from-the-proposed-root-on-a-torus.md`
    is about `every_candidates`' run fallback, which this PR deletes. Add a
    dated section saying the PR deletes its subject, and close it if nothing
    of it remains. Append one line to `work/splice/log.md` saying so; it
    merges by union.
13. **Knot `speed_hi`**: both reviews found `min` observably equal to `max`
    at a C¹ knot. Add one sentence at `walk.rs` ~301 saying why the larger
    is taken. No row.
14. **The PR body**: the readers' API per fixes 2 and 4; the deleted
    joined-by-stretch arm (a root whose chord to the end is within the zero
    but not chord + arc now refuses `Reach` where it read `Joined(end)`;
    practically never at f64, up to about 1.2 band at Interval); that
    `Bracket::on_value_channel` goes dead once `boxfinish/two-doors` (PR
    9104) lands, and whichever lands second deletes it; what moved under
    fix 3.
15. **Demos**: the render run on the earlier head `e8365400a` drifted
    `demos/renders-uv/montage-uv.svg`. Run `demo uv` (or the render lane)
    at the new head and at main, and either explain the drift in the PR
    body or fix its cause.

When done: push, post your report on the PR as a comment (`gh api
repos/evgunter/cad/issues/9147/comments -F body=@file`, the footer as
before), and send it to the orchestrator with send_message. List each fix
with its commit and its row, what moved, and anything you judged differently
from this list, with the reason.
