# PR 9842's fix pass

The review is `review/PR-9842/report.md` at `827b14851d` (`oneround/review-spline-tube-check-24b20f6d`). Read it in full. Verdict APPROVE-WITH-FIXES: 1 MAJOR, 6 MINOR, 4 NOTE, 9 style.

**Taken**

1. **M1.** `ContactContrary` IS reachable for an `Intersection` through `EdgeCurve::certify`. Two planes cross at a small angle, and the carrier is a line of the first square to the crossing line, short enough to stay within the band of the second. The refusal is right: the carrier does not run along the crossing. So the behaviour stays, and:
   - add the reviewer's witness as a certificate-level row, at `f64` and `Interval`, with its control (the same span along the crossing line certifies). Take an angle and a length that hold at ε default, 1e-6 and 1e-12, or scale them by the band. Red with `edge_contact` returning `Ok`. Fast set if it costs under 0.25 s;
   - correct the doc of `a_contrary_contact_refuses_the_certificate`: say in one or two sentences what the samples read (the normals' sine) and what this reads (whether the normals' cross runs along the edge), and point at the new row. Strike the argument, in the doc and in the PR body.
2. **m1.** Move the wall's turn off the chart line `u = 0.5`, so that no window straddles by rounding alone, and re-run the reviewer's mutants. Record in the PR body which the row kills and which the unit rows catch. It need not kill all of them: unit rows do.
3. **m2.** Match the refusal's cause, not only its check: `ssi::certify::tube_enclosure_undecided`, or the predicate. Drop the arm nothing reaches, or say why it stays. Rename the helper to what it then says.
4. **m3.** The flat ruling is at chart `u = 2/3`, carrier `t = 0.7`.
5. **m5.** Write the leaning-cylinder witness into `work/embedsmooth/an-unread-edge-is-left-unmarked-not-refused-at-rest.md`: the pose, the span, what each lean does, the doors tried (yours and the reviewer's 45 attempts) and those not tried (split, revolve, STEP).
6. **m6.** `carried` has two callers: `topo::session_box::placed_edge` as well. Correct the body, and the sentence in `certify.rs`.
7. **s1, s2, s3, s5, s6, s8, s9**: the sentence that does not parse; status words in doc comments ("ratified and waits", "refuses nothing yet"): state what the code does and name the row; the span at the second touch.

**No change**

- **m4** (no control on the same wall for NURBS × NURBS): that wall's clean spans are the filed issue. Item 3 is what tells the turn from a clean refusal there; say so in the row's doc.
- **s4** (one more `certify` helper in a test file): a class wider than this PR.
- **n1, n2, n4**: nothing owed. **n3**: a known row on main; the orchestrator adds the seed.

Then merge the base (`oneround/ev-definite-sign`) if it has moved, run geom-brep's suite with its slow set, clippy and the gates once, bring the PR body up to date (the runs on the final head included), push once, send the head, and end the turn. Do not wait on the hosted gate.
