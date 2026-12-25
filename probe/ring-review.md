# Never merge: the review of PR 11227 at 8dea99871d

- `crates/geom-core/src/sym/ring_review_rows.rs`: the hunt (`RING_HUNT_SEED`,
  `RING_HUNT_SECS`), the replays, the two tables, and four rows. Two are green
  and hold what no row of the PR does; `a_large_form_beside_a_stopped_factor_is_still_proved`
  is red at the head.
- `sym::review_knob`: `REVIEW_RING_KNOB` (1 skip nothing, 2 the session's terms,
  3 both) and `REVIEW_MUTANT` (2 to 12).
- `probe/leaf-draws` (from `boxfinish/probe-section-line-leaf-draws`): `RING=1024`
  adds the attempt, `MEMBERS=1` compares a certified draw's record at seven members.
- `probe/curved-draws`: a prism and a cylinder, united or subtracted, as documents.

The hunt's one differing form (seed 101, case 12425) is the check's own: it asks
at 1024 bits under a second budget, and `trig_closed` keys no budget.
