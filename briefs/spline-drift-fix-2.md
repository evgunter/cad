# PR 9012 (spline control drift) — final pass after the delta read

The delta read of your fix pass (head `6c68f5e370`) is APPROVE: no MAJOR,
no wrong definite verdict; M1–M3 and the MINORs are confirmed fixed. Its
report is `review/PR-9012/delta-report.md` on
`oneround/review-spline-drift-a08e5260` @ `35fc1d8fdd6f8c44a30e696060becea7ee96a504`
— read it whole. This is a small last pass; ONE push, then the PR merges on
`gate ok` (whose only red today is main's
`enclosure_mints::every_variant_of_held_is_a_named_mint`, SPLICE's P1 row).

Keep reading `docs/prompts/implementer-discipline.md` (by path) as binding.
Never arm waiters or background chains for your own builds or tests; launch
anything that outlives a 600 s foreground call `setsid`-detached and poll it in
the foreground. Private scratch and target directories only, never the session
scratchpad.

## Items

1. **m-A — the body's class sentence.** The body says naturally written
   geometry does not refuse. State exactly what the reviewer measured, in the
   body's "what moves" section: at ε ≥ 1e-12 none of 690 points placed on the
   chart (or half a band off it) moves; at ε 2.5e-13, of 230 points placed on
   the chart by the chart's own `f64` evaluation, base reads 229 on the surface
   and head 227, and the two that newly refuse (at 579 m and 777 m) lie 1.04ε
   and 1.78ε from the exact chart, so the head's refusal is correct and the
   base's answer was not. **Ruled here, not put to Ev:** these points are truly
   outside the band, the head refuses rather than answers wrongly, and ε
   2.5e-13 is below the least ε the admission floor approved on PR 9580 will
   admit. Say that in one sentence; do not argue it at length.
2. **m-B.** The `Interval` row indexes its four-entry weight-width list with
   `% 3`, so 0.45 is never drawn although its doc and the body say it is. Make
   the row draw every entry (or make the doc and body say what it draws; the
   first is wanted).
3. **The NOTE on the far row** (it sees a rounding move only at start
   2^29−1, not at 999): if a start the row already holds can be made to show
   the move, do it; otherwise say at the row which start carries it.
4. **The sibling folds' reason**: put the one-line reason at the sites, not
   only in the body (the reviewer's NOTE).
5. **Style**: the seven items. Take each or decline it with a reason in your
   report. "Trim holds its periods twice, at S and at f64" is the one to look
   at hardest (two spellings of one value is the shape this repo removes).

Then update the PR body (its counts and the m-A sentence), push once, poll the
run in the foreground until `gate ok` concludes, and report: head sha, `gate ok`
result and any red besides main's, and what you did with each item. Then stop.
