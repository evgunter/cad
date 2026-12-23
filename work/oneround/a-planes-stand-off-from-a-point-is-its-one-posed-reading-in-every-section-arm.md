---
id: a-planes-stand-off-from-a-point-is-its-one-posed-reading-in-every-section-arm
kind: unit
title: A plane's stand-off from a point is its one posed reading in every section arm; the apex lane charges nothing
status: closed
opened: 2026-12-11
priority: P1
cost: M
parent: site-rounding-charges-owed-a-re-posing
branch: oneround/apex-gap
refs: [8299, 7411]
closed: 2026-12-15
pr: 9008
---


## The unit

The census's U7 (`analysis/oneround/reposing-census/units.md` on `oneround/reposing-census`), after its question (Q1) was weighed by two designers who agreed on their first reports (2026-12-11 20:55Z).

**The finding.** `geom_brep::intersect::plane_cone_section` reads the plane's stand-off from the cone's apex as `(apex − q)·n` at `f64`, with `q` the plane's stored origin, and charges that reading's rounding (`e_δ`) before dividing by the section's sine. The brief that went to the designers called the dot product well conditioned and the sine the defect. It is the other way round: with `q` far along the plane the sum's terms are the size of `|apex − q|` and cancel to the gap, so the formula loses digits exactly where the gap is decided against ε times a sine. That is a formula "Float rounding" says is re-posed, and the re-posing is on main: `geom::plane_offset` on `Real::difference_dot` (PR 7411: error-free differences and products, a compensated sum, the gap rounded once at `f64` and enclosed at `Interval`), which `curve_face` and `curve_pair` read and `intersect.rs` was not swept onto.

**What is built.**
- The apex gap is `geom::plane_offset`. Its `Rounded`, the `rounding` closure, `e_δ` and the charge in `apex_start` go; the start is a plain quotient of two values each right to its own digits.
- `c = a·n`'s charge and the "undecided" arm it feeds, and the two "a zero size is the apex" arms of steps 3 and 4: each goes if the lane shows nothing reaches it once the gap is posed, or is kept with the pose that reaches it.
- Steps 3 and 4 size the served conic from the posed gap (today from the plain one, uncharged: a far-stated plane off the apex is served a conic sized from a gap wrong by `u·|apex − q|` over about `|D|`).
- Every other hand-spelled `(x − q)·n` in `intersect.rs` and `intersect/conic_arc.rs` (the cylinder's, sphere's, torus's and plane×plane's arms; `OpenConicSection::new`) reads the same door. Where every use of the plane's origin in an arm is that offset, `SectionPlane` hands the arm the normal and the reading and no origin, so an arm cannot depend on where the plane is stated.

**What moves.** The two rows that pin the charge (`pn_apex_tangent_generator::a_far_stated_grazing_plane_is_read_to_its_gaps_rounding`, `pn_apex_pair_over_a_span::a_plane_through_the_apex_reads_its_reach_on_its_gaps_rounding`) invert: the same real plane is served the same outcome wherever it is stated. One designer measured this on the crate at `76b90ae216` (26 of 28 apex rows pass with the gap posed and two charges zeroed; the two that fail are those two). Toward a decision, not a refusal; the lane measures both directions.

**Not this unit.** `Reach::turn_lever` (`extent.rs`, which PR 8333 edits; both designers read it as a different shape); `pair_bound`'s azimuth term (a tangent pose, `work/germ/section-carriers-read-off-acos-near-a-degenerate-pose-carry-unread-rounding.md`); a plane lifted to `Interval` whose re-minted normal is two ulps wide (the stored-frame units). Once the normal is not a point, `Real::difference_dot` at `Interval` falls back to the plain enclosure, which widens the stand-off by about `4u·|x − q|` from a far statement (the review of PR 9008, its Note 4); that is the same units'.

**Tier:** single review, FULL, on Fable 5.2: verdicts move in the apex lane, and believing the sweep takes more than reading it.
