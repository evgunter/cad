# U9 span-projection: fix pass 1 (PR 9599)

Review of PR 9599 at frozen head `23b3c470`:
`oneround/review-span-projection-5d6cc33c` @ `c24261cab7`, file
`review/PR-9599/report.md`. Read it in full, with its scratch diff and probe
source. Verdict NOT-MERGEABLE-AS-IS; 3 MAJOR, 5 MINOR, 4 NOTE, 9 style
findings. Rulings below. Discipline as before
(`docs/prompts/implementer-discipline.md`). Foreground rule: never arm waiters
or background chains for your own builds; launch anything that outlives a 600 s
call `setsid`-detached and poll it in the foreground. Keep your private target
and scratch directories.

## Rulings

**M1 — TAKEN.** The one_line floor row samples a corner of the box. Make it
draw ends over the whole ±1000 m box, with the far end binned by reach up to
the 3464 m diagonal (the reviewer's row is the shape). Its bound is the floor
unit's 32·u·D (PR 9580), not main's. This PR merges **after** 9580: bring
9580's branch in when it lands (merge, never rebase), or stack on it now if
that is simpler. Until then the row may carry main's floor and fail past
~1.5 km; do not weaken it to pass. Correct the body's fit sentence to the
measured figures. If you can tighten the instrument so that `spread` measures
the reading's error rather than the enclosure's width, say how and show both.
The true f64 error is ≤ 0.78 of main's floor to the diagonal. Also fix S3
and S9.

**M2 — TAKEN; a wrong answer on accepted input blocks the merge.** `profile`
rejects nothing outside the session box (`crates/profile/src/lib.rs:123`). So
the re-posing's premise, that coordinates are bounded by the box, does not hold
there, and head reads a real gap of 11.6ε as Touch. Rule: the re-posing reaches
only the readings whose inputs the session box bounds. Profile's collinear arm
keeps main's reading and its accounting. Restore the three deleted witnesses
and main's ranges on its rows, and drop the "inside the session box" wording
(S6, S8). If profile's coordinates are in fact bounded by something you can
cite in code (a check every caller passes before this arm), stop and tell me
before you rely on it. State the change in the body.

**M3 — TAKEN as a disclosure and a pinned row; the class is accepted.** The
class: collinear 900–1500 m edges that touch at one stored coordinate without a
shared point key escalate at ε_min where main reads them as touches. Under Ev's
word on PR 8299 a refusing class is fine unless it refuses geometry someone is
likely to write naturally. A touch with no shared vertex key, at the least ε and
past 900 m, is not that, and the net refusals fall (≈6000 of 40 000 against
27 077). Pin it with a row: at ε_min it escalates or reads touch, never
disjoint. State it in the body under the classes that newly refuse, with the
counts. If you find it below 900 m, or at ε ≥ 1e-12 below the diagonal, stop and
report.

**m1 — TAKEN.** Add a census row that kills the reviewer's mutant 10 (read both
spans from a's far end).

**m2 — TAKEN.** Add pierce rows (in `pierce_rows` or `pierce_fuzz`) with a
negative lever, killing mutants 7 and 8 by name.

**m3 — TAKEN.** Census rows whose ranges were cut draw spans to the box
diagonal, where the claim reaches it. Where a row's subject lies outside the
box, keep main's range with a row stating what is true there now (cf. M2).

**m4 — TAKEN.** Restore main's association order for the router's charge
(`((P + n1) + n2) + n3`) at both `bare-rounding: re-pose` sites, so that
"byte for byte" is true.

**m5, S5 — TAKEN.** Update `work/oneround/site-rounding-charges-owed-a-re-posing.md`
(lines 47–49, 276–278) to what remains owed.

**n1 — TAKEN.** The module doc and body say that main's one_line already
projected from a0, and that only census carried a world-origin term.
**n2 — TAKEN.** The filed sine-quotient row says its bound is analytic and
unmeasured, and that reading end-to-line distances is the alternative it does
not weigh.

**Style S1, S2, S7 — TAKEN where it stays in this unit's diff.** Remove `trait
Closest` if one implementor is left. Fold `Span.at` into `len` if it holds one
shape. Correct the pose.rs module doc. If either refactor reaches beyond the
diff's regions, say so and leave it.

## Then

- Run the edited rows at each ε the hosted run uses, plus ε_min for M3's row;
  run the mutants named above; run profile's rows at main's ranges on seeds 0x1–0x4.
- Run `work.py lint`, `cargo fmt` and `python3 scripts/check-python-lint.py`.
- Push once, update the body (the merge order is after PR 9580), and send me
  the sha. The same reviewer does the delta read.
