# Design fork: what certifies check 7's volume at a box scalar, where the plain-interval re-derivation reads far wider than the truth

- Row: `work/boxfinish/the-two-parameter-plates-volume-refuses-on-a-junction-margin-that-is-not-a-number.md` (P1). The lane's trace is in its 2026-12-21 section, on `boxfinish/plate-past-the-junction` @ `ab452380ec` (PR 9719).
- Protocol: `e4f7f90fbd`.
- Drawn 2026-12-21T06:49:12Z, two `/dev/urandom` bytes: **111, 242**.
  - First byte 111 (not below 86) → two designers.
  - Second byte 242, even → Opus is **A**, Fable is **B**.
- Brief: `probe/briefs/designer-check-7-volume-over-a-box.md` on `boxfinish/briefs` @ `910f212c83`. The same brief goes to both designers. It states the problem only; the lane's two options and its prototype are withheld.
- Dispatched 2026-12-21T06:50Z, with the same prompt apart from the title's label:
  - **A**: `session_013QoYWVmnL5C7u29Uqg7tTm`, configured `opus`, created 06:50:02Z.
  - **B**: `session_013QoYWVdoN9t9M92jDgrZNU`, configured `claude-fable-5-2`, created 06:50:04Z.

## First reports (recorded before any reconciliation)

- **A**, 2026-12-21T06:57:35Z (about 7.5 min after dispatch).
  - Answer: at a scalar whose witness is exact (`Interval`, `Sym<Interval>`), check 7 reads the volume's sign off the role walk's own sum through the scalar's own decision (at `Sym<Interval>`, the read door). The interval re-derivation stays only at scalars that round (`f64`, `Sym<f64>`). `Round::certify` chooses on the witness, and `walked_closed_form` goes.
  - Argument: E12 (PR 7852) and `[scalars]` already decide it. The re-derivation's `from_certified` bracket is a bracket taken outside the door. PR 7344's soundness argument for walked curved faces is not specific to curved faces, and planes read one flux both ways (`[geom-brep.face-anchored.plane]`).
  - Confidence: likely (recommendation), sure that ratified text decides it. Rejected the framing: yes ("no fork").
  - Ratified text: none changes. Code docs and the last sentence of `[geom-brep.face-anchored.plane]` are re-worded ("at a scalar that rounds").
  - Alternative kept open: door first with the re-derivation as fallback, only if a measurement finds a body that only the re-derivation decides. The measurement: the mutant over the topo and sweep slow sets at three ε, then the plate.
- **B**, 2026-12-21T07:00:00Z (about 10 min after dispatch).
  - Answer: the same final state. At an enclosing scalar (`Interval`, `Sym<Interval>`), check 7 reads the walk's own sum at that scalar through the ordinary sign read (the read door at `Sym<Interval>`). The re-derivation certifies only at rounding scalars. Prefer the choice on the per-scalar policy (`AtRestPolicy`) rather than a run-time match, so `rederive` admits only scalars it has a sentence for.
  - Argument: `QuadLane::lift` means two things. At `f64` it is an exact embedding; over a box it brackets each coordinate and drops the expression, which E12 (PRs 7852, 8421) forbids as the only read.
  - Confidence: sure (principle), likely (the open detail). Rejected the framing: yes (not a new fork; it is the parked third question of `check-7s-volume-reading-is-loose-over-a-box`).
  - Ratified text: none changes.
  - Alternative kept open: a meet with the re-derivation at enclosing scalars (`Real::meet_readings`), only if the measurement shows a body at a point that needs its conditioning.
  - It names a premise check: whether the 31 stops are refused finishes or passing finishes that the drive bisects on a logged escalation.

## Reconciliation

None needed: A and B agree on the final state, on the measurement that picks between reading the walk alone and meeting it with the re-derivation, and that no ratified text changes. Decided without Ev, 2026-12-21 07:05Z. Not a design-fork row (rule 1: no `[ev]` PR).
