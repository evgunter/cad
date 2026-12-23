PR 10086, re-read of the fix pass at fcdacf743e6 (still the PR's head when I finished)

# Verdict: APPROVE-WITH-FIXES

Findings 1 to 5 and 7 are closed. What is left is three corrections of text (A, B, C below). No code or test change is needed, and I do not need to read it again.

## 1. Finding by finding

- **1, the cones: closed**, with corrections B and C.
- **2, `limb_sup`: closed.** I ran the mutants over 60 `geom-brep` rows picked by name; all 60 pass unmutated.

| Recording dropped | Red rows |
|---|---|
| stated chart envelope | 1: `mirrored_chart_images_recertify_on_the_reverted_plane_with_the_same_certificate` |
| plane × NURBS | 4, among them `the_door_certifies_the_true_carrier_and_records_the_lane_sup` |
| NURBS × NURBS | 1: `the_door_certifies_a_closed_form_carrier_on_a_spline_pair` |
| on-pair incidence | 7, all in `onpair_plane_nurbs` |
| shared row's envelopes | 1: `a_rim_on_both_walls_rows_is_a_certified_shared_row` |
| all (`limb_sup` = 0) | 13 |

- **3, `cell_region`: closed.** Dropping `limb_sup` in `certified_error` turns `a_certificates_error_reads_its_limbs_bound_beside_its_residual` red. Dropping the residual turns that row and `a_line_trim_off_its_locus_is_read_with_its_end_residuals` red.
  - Making `EdgeErrors::of` read `max_residual` directly, past `certified_error`, leaves all 15 `cell_region` rows green. The doc and the body already say that no edge with a locus certificate records a limb bound today, so I ask for nothing.
- **4, tracker rows: closed by reading.** The four stale names are corrected and the sheet row is closed with its reason. `certificate-bound-fields…` is still open, which is yours at the merge. `work.py lint` is ok.
- **5, `round_bound`: closed for behaviour**, see point 2. NaN read as 0, and `upper` answering 0 on a miss with no bound, each turn `a_part_with_no_certified_bound_reads_no_bound` red.
- **7, the nappe: closed.** Taking the lesser reading on a nappe turns `a_nappes_reading_is_not_undercut_by_the_double_cones` red.

## 2. `round_bound`'s one arm

**It never read as 0. The refusal is reachable for a lever, but only on a ring far outside the 1 km session box.**

- I drew 6,000 rings a run, minted on the run's band, with holes from just over the escalation bound to 30 times it. The carriers were a line by the hole, the axis itself, and a line across the hole. Each pose was read at `f64`, and again at `Interval` with radii of real width wherever that ring minted.
- Runs: one seed at the default ε, two at ε 1e-12, and two at ε 2.1e-13, about the smallest a run admits.
- **Tube radius up to 1,000 m: no refusal** at any of the three ε, at either scalar. Tube radii went down to three times the escalation bound.
- **Above 1,000 m the limb does refuse.** The examples printed all have a hole one or two ulps wide: `r` ≈ 4.0e4 m at ε 2.1e-13, 1.25e5 m at 1e-12, and 7.1e7 m at 1e-9. The interval arithmetic cannot certify a lever or divisor that the mint decided positive on the rounded difference.
- No bound came out as 0 or infinite.
- The width of an `Interval` ring caused no refusal that its `f64` ring did not also have, in the output I read.

**A. MINOR, text. DEMONSTRATED, sure.** `round_bound`'s doc ("No lever refuses here") and the body ("Limb 2 cannot refuse a torus's lever at all") hold inside the session box and not beyond it. `ring.rs` itself discusses a ring at 1e9. Say "inside the session box", and list the case under `# Errors`. The refusal is loud and safe, but its `why` ("composite bound is not certified") names the wrong cause there.

## 3. The account of the cones

**Mostly true, and it explains what I measured.** I read both quoted poses on both trees, at the Face locus:

| Pose | main | head |
|---|---|---|
| 0.0473, ruling +1.67e-7 | 1.2005e-6 | 4.327e-7 |
| 0.0473, ruling −1.67e-7 | 1.177e-6 | 4.105e-7 |
| 1.5e-3, ruling −1.0e-7 over [0, 0.0675] | 3.18e-6 | 44.96 |
| 1.5e-3, ruling +1.0e-7 | 1.0135e-4 | 1.0135e-4 |

The third is the row's 43.8 m to within the rounding of the quoted pose. The verdict is "refused" on both trees. All the looser bounds in my two seeds are Face cones. I did not reproduce the ring torus that went from 1.6e-12 to 1.2e-6, since its pose is not given, and my seeds hold no such torus. I did not re-run the 3,602 readings.

**B. MINOR, text. BY-INSPECTION, sure. The reason given for dropping `√|f|` is too broad, and it hides the simpler repair.**
- The new pcert row says of its two poses that `√|f|` "can be the other nappe's distance and is no bound on this one's". For the ruling 1.0e-7 off that I read, it was a bound.
- With `a = ρ cos α − σz sin α` and `b = ρ cos α + σz sin α`, `σz ≥ 0` gives `b ≥ |a|`. The point's foot then lies on its own nappe, at distance `|a| ≤ √|ab|`. So `√|f|` fails only on a part that reaches `σz < 0`.
- So on a part whose `σz` floor is not negative, the lesser of the two readings is sound on a nappe. That would give 3.18e-6 back in place of 44.96, and it does not reopen finding 6. The new nappe row stays green under it, because its points have `σz < 0`.
- For this PR: correct the sentence on the pcert row and add this as a repair to weigh. The unit row and the body say "can be", which is right as a general statement, but neither says when.

**C. MINOR, text. DEMONSTRATED, sure. The ring tori did not all escalate.** The body and the unit row say that the 24 "escalated". Of the 10 in my seeds, 6 did. The other 4, all on one ring, were `SectorRefused { Lever }` on main: a hole 2.1e-7 wide under ε 2.3e-6, so the lever is under the band's zero and not in the band. They certify now, and none is under its sampled distance. It is the stronger movement, so name it.

## 4. What the pass broke

**I found nothing broken.**

- The merged spindle row keeps both seedings and draw counts (40,000 and 60,000) and now also requires every draw to read. The `.config/nextest.toml` entry for the removed twin is gone, and I found no reference left to its name or to my file's old name.
- The torus lever row now takes its band from the run's. It is green at the default ε; I did not run it at the others.
- NOTE: `mirrored_chart_images…` holds the stated envelope only by `limb_sup > 0` and at most 1e-13, because an exact image leaves rounding alone. It catches a dropped recording and would not catch a wrong small number.

## Executed and not

- **Run:** the 60 `geom-brep` rows under 7 settings; 22 lib rows (the limb bound rows, the torus lever row and part of the projected fuzz rows) under 4; the 15 `cell_region` rows under 4; the ring probe above; the quoted poses on both trees; `work.py lint`.
- **Not run:** full suites, `sweep` (so its re-pointed row `onpair_rim_pcurves.rs` is read only), clippy, and the author's own runs, which the body still lists as open.
- No new rows from me. My probes are not pushed.
