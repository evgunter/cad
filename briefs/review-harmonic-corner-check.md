# Carve-out check: `embed/harmonic-corner` (the reader-bearing part of PR 8362)

You reviewed PR 8362 twice, last at the frozen head `42a1aecdf4`. The
adjudication of that round split the unit (`briefs/fix-joint-lift-2.md` on
`origin/embed/w3-briefs`): the part with a production reader is re-landed as
fresh commits on `embed/harmonic-corner` off main; the joint record stays on
`embed/joint-lift` for the unit that reads it. This is a short check of the
carve-out, not a third review. The rules of your first brief hold (work
alone, read no other reviewer's branch or report, message no session but the
orchestrator, never name your model, no trailer on a commit).

**Frozen head: `e5f697931e`** (`git fetch origin embed/harmonic-corner`); the
unit is `git diff a0dccd2383...e5f697931e`. PR 8633's body is the author's
account; read it once, as a hypothesis.

## Claims to falsify

1. Every code hunk of the diff is a hunk of `42a1aecdf4`'s diff against its
   main, or is one of section B's corrections. Nothing of the centre came
   along: no `Lift::joints`, `LiftJoints`, `JointWhole`, `JointKind`,
   `Lift::surface`; `Lift::runs` and `quad_lane.rs` are main's to the letter.
2. Nothing on the head references what stayed behind: no doc sentence, row,
   filing or PR-body claim leans on a joint record, a kind, or a run broken
   at a singular joint.
3. The two turned verdicts are as you last read them, each asserted against
   its twin's own reading, and mutants a5 and a7 are red by the rows the body
   names (re-run both by definition).
4. Section B's corrections are true on the head: the vertex measurement says
   what was measured and over what; the `SKIPPED` arm is loud and typed, or
   gone; the stale sentences you or the other reading named are corrected;
   the sweep's reds are named in the body.
5. Anything your delta report raised that belongs to this part and is not
   closed.

## The report

To the orchestrator by `send_message` (`session_018u3gVFQSECnnYvnvggrF2a`),
at most 40 lines, then end your turn: a verdict on the ladder, findings as
MAJOR / MINOR / NOTE with confidence, what you executed against what you
read, wall-clock time and tokens if your harness shows them.
