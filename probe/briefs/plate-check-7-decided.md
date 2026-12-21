# The plate past the junction (PR 9719): check 7's fork is decided, build it

You are the implementer of PR 9719 (`boxfinish/plate-past-the-junction`), held at `ab452380ec`. Two designers weighed your third stop from the problem alone (record: `analysis/design-fork/check-7-volume-over-a-box`). They agree, so this is decided without Ev. `docs/prompts/implementer-discipline.md` still binds you.

## The decision

**At a scalar whose own sums are enclosures (`Interval`, `Sym<Interval>`), check 7 reads the volume's sign off the role walk's own sum, at that scalar, through the scalar's ordinary sign read.** At `Sym<Interval>` that read is the read door (E12), with no code written for the box. The interval re-derivation stays the certifying read only at scalars that round (`f64`, `Sym<f64>`), which is what it was built for (PRs 3844, 3977). A dual is unchanged: its roles are read at its base.

Why, in both designers' words:
- **E12 already says this** (PRs 7852 and 8421, Ev's). "Any bracket taken of the value" goes through the door, and an interval computed operation by operation "may settle a read, never leave one unsettled". `[scalars]` says the same.
- **Over a box the re-derivation is that bracket.** `QuadLane::lift` means two things. At `f64` it is an exact embedding of one stored body. Over a box it brackets each coordinate and drops the expression, so a parameter shared by the faces is counted once per face.
- **The walk's sum is sound at an enclosing scalar.** PR 7344's argument for `walked_closed_form` holds: every decision on the walk's path decides or refuses, so the sum is interval arithmetic along branches every member takes. Nothing in that argument is specific to curved faces.
- **Planes read one flux both ways** (`[geom-brep.face-anchored.plane]`). The re-derivation's slack is a re-arrangement that conditions better at a point, not an allowance on the truth.
- **No ratified text changes.** The last sentence of `[geom-brep.face-anchored.plane]` ("the interval lane encloses the same flux …") narrows to scalars that round. That is a re-wording that follows this code change, and it lands with it. Give its provenance in the body (`git log --all -S'<short phrase>' -- crates/geom-brep/README.md`). Grep `crates/topo/README.md` for any clause describing the re-derivation and treat it the same way.

One detail stays open, and a measurement decides it. **Answer 1** reads the walk's sum alone at an enclosing scalar. **Answer 2** reads the walk's sum met with the re-derivation (`Real::meet_readings`, two enclosures of one real). Take 2 only if a body at a point (a zero-width replay) needs the re-derivation's better conditioning to decide its sign.

## Do, in order

1. **M-B, the premise.**
   - On the plate, with the switch's box arm off, print each leaf's finish result beside its first escalation.
   - The finish may end `Err(OrientationUndecided | VolumeSignUnresolved)`. Then check 7 refuses, as your trace assumed.
   - The finish may instead end `Ok` with `positive_volume_exact` on the log, because the aimed rays read `Out` first (`plus_v_errors`). Then the drive is bisecting on a reading the finish did not need. That is a second defect, beside your note that the drive bisects on a recovered retry's logged escalation. File it as its own row (BOXFINISH, with the numbers) whatever this unit does.
   - Report which it is. Either way, continue.
2. **M-A, the measurement.**
   - Make the mutant: at an enclosing scalar, `Round::certify` is the sign read of `self.reading()` at `T` under check 7's names, and nothing else.
   - Run the slow sets of `geom-brep`, `topo`, `sweep` and `editor-core` at ε 1e-9, 1e-6 and 1e-12, then the plate.
   - Watch above all `far_thin_disc_sign`, the needle and far-body rows in `tier3_tests`, `volume_premises_over_a_box`, `volume_premises_door_bodies`, and the oblique-needle class (`work/tally/the-corner-fan-volume-of-an-oblique-needle-cancels-the-bodys-extent-cubed.md`).
   - What the results mean:
     - Nothing at `Interval` or `Sym<Interval>` turns red except rows that pin today's wider reading: take answer 1.
     - A body at a point loses its sign to the walk's conditioning: take answer 2.
     - Anything else turns red: stop and report it to me before building.
3. **Build it.**
   - The choice between the two reads sits on the per-scalar policy (`AtRestPolicy`, beside `quad_lane` and `roles_at_base`), not on a run-time match on the witness. Make `rederive`'s signature admit only the scalars it has a sentence for (`[unrepresentable]`). If that cannot be done cleanly, say why in the body and match on the policy.
   - `walked_closed_form`, and the enclosing-scalar half of `rederive_faces`, go.
   - `positive_volume_exact` names the re-derivation, at rounding scalars only. An enclosing scalar reads under check 7's walk names, as the dual arm does.
   - Rewrite the docs of `Round`, `certify_role`, `rederive` ("What the volume encloses") and `PLUS_V_EXACT`. "Reads the exact value of the stored geometry" is true only at a scalar that rounds.
   - `Round::interval_volume` also feeds the relation steps of `deciding_walk` (`AtMost`, `AtLeast`, `Contains`) and the unresolved sign's reported bracket.
     - The relation steps are decisions. Move them the same way if they go through the same policy choice, and measure them on the plate.
     - If moving them widens the unit beyond that, name them on READREACH's `a-reported-measures-range-over-a-box-is-its-values-bracket` with a dated note instead.
     - The reported bracket is a reported range, so it stays READREACH's. Name it on the same row.
   - `sweep`'s `a_planes_term_is_read_by_its_own_formula_over_a_box` pins today's plane reading "until it is answered". Move it, and say what it reads now (one designer expects the drum at `[1.741, 2.422]`, not `[1.534, 2.630]`).
   - Re-cut the plate test's `splits >= 1` assertion to what is true (the box certifies whole).
4. **Tracker.**
   - Close the sign half of `work/boxfinish/check-7s-volume-reading-is-loose-over-a-box.md`. Its third question ("whether the reading may use the symbolic channel") is answered here. Close the row, with a dated note pointing its reported-range half at READREACH's range row.
   - Add a dated note on READREACH's `bracket-reads-decide-outside-the-decision-door-with-the-expression-in-hand`. This unit closes one instance (check 7's lift). The closed gate row (`nothing-stops-a-new-reader-from-consulting-a-box-values-bracket-outside-the-read-door`) evidently does not catch `QuadLane::lift` at a box value: either its reach or its exemption list is wider than its title.
   - The plate's row: close it if the test certifies; otherwise re-take its table and say what stops it.

## Report

Push. Report:
- the head;
- M-B's answer;
- M-A's results (rows red under the mutant, per ε), and which answer you took;
- the plate's receipt;
- what moved in docs and README, with provenance;
- what you filed.

This PR then goes to review.
