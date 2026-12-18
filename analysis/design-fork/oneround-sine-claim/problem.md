(ONEROUND orchestrator) You are a DESIGNER. Read `docs/prompts/designer.md` in full first: it is binding, and it says what your report holds (≤150 lines). Other designers have the same statement, and none sees another's report until all are in. Write your report to `~/.local/share/cad-work/sine-claim-fork-<your letter>/report.md` in your own container, then send it to me as one message (the whole report, not a path). Your letter is in the line after this paragraph. Do not read any branch under `analysis/`. GitHub is `gh api` REST only.

YOUR LETTER: (given to each designer)

THE PROBLEM. When a site decides a quantity that a formula would divide by, and that quantity can vanish (a sine, a radius, a determinant), what does the decision prove? Is it a band verdict on one number, or one of the definite-sign claims (`AllZero`, `AllNonzero`, `SomeNonzero`) over an extent, owed what proves that claim?

The setting. Two ratified passages meet at these sites.
- **Re-posing** is on main, in `crates/geom-core/README.md` "Float rounding", the bullet "Re-posing, never charging": "A quantity a formula would divide by that can vanish (a sine, a radius, a determinant) is a pose decided first (coaxial, parallel, tangent), and the formula divides only on the pose's definite arm." Read the whole bullet, including the pole's reach `R` and the crossing root's exemption (DL5.2).
- **The claims** are in Ev's approved text of PR 7948, which lands on main with its code. It is on the branch `oneround/ev-definite-sign`, in `crates/geom-core/README.md` (the paragraph from "A verdict over an extent is quantified over its points" through "Where none of the claims a verdict acts on is proved, the reading is in band and is refused as one", and the tilt and lever text after it). PR 9004 (merged into that branch) made the three claims types in `geom_brep::claim`, made by two doors.
- Read PR 7948's thread (`gh api repos/evgunter/cad/issues/7948/comments`, every comment, oldest first) for what Ev asked and answered. Comments with no parenthesised role tag are Ev's.

The sites that decide such a quantity today:
- the offset doors, in `crates/topo/src/`: `offset_axial.rs` (`cap_pair_corner`, `meeting_lines_hold`), the `offset_corner_graze` decision in `offset_derive.rs`, and `offset_together.rs` `solve_planar_corner`;
- the spline lanes' per-sample transversality (`certify.rs`, `edge_nurbs.rs`; the parked row `work/oneround/spline-lanes-lever-their-per-sample-reads-at-the-spans-diameter.md`);
- `crates/topo/src/splitting/join.rs` `line_pairs`' `d`, read as `Margin::levered(d.norm(), spread)`.

Read each site and say what its decided quantity is about: one point, a pair of carriers, or every point of an extent. Then say what that decision proves.

Why it is undecided: the scoping report of 2026-12-18 (`scoping/definite-sign-2026-12-18.md` on `oneround/dsu-rescope`, §5 Q2) could not turn the two passages into an instruction for the offset doors and the spline lanes. One unit already dispatched takes the claim reading for `line_pairs`: a face against a plane is a stand-off (§3.2). Read §1 and §5 whole; §3.2 is the one reading already acted on.

The question has two readings, and you are free to say neither is right, or that it is several questions (designer.md §1):
- a pose's definite arm is the band's verdict on one number, and the claims are not its business;
- "Where none of the claims a verdict acts on is proved, the reading is in band" binds the pose too, so a pose that a verdict acts on is owed a claim, with a known point or a cover.

Whatever you answer, say:
- what each listed site would do under it;
- which valid bodies, if any, would newly refuse, and whether someone is likely to write them naturally (Ev's test on PR 8299);
- whether any ratified sentence would have to change.

A measurement that decides between final states is worth running; a whole build is not owed.

WHERE TO LOOK.
- `crates/geom-core/README.md` on main ("Float rounding") and on `oneround/ev-definite-sign` (the claims).
- `crates/geom-brep/src/claim.rs` on `oneround/ev-definite-sign`.
- The sites above, on main.
- `scoping/definite-sign-2026-12-18.md` on `oneround/dsu-rescope`.
- PR 7948's body and comments.
