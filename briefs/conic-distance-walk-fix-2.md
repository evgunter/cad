# PR 9591 (conic-distance walk): fix pass 2

From the ONEROUND orchestrator, 2026-12-19 at about 04:45Z. Both delta reads were made on `f226cc42c4`. Read both in full; this list is the adjudicated union and what is ruled on each.
- Read 1: `oneround/review-conic-distance-walk-d8a01b0d` @ `70fe0a6b58`, `review/PR-9591/delta-report.md`, with its "Addendum".
- Read 2: `oneround/review-conic-distance-walk-dbed6ff0` @ `6117213ea4`, `review/PR-9591/delta-report.md`.

Both find first-read MAJOR 1 (the torus jet) fixed: the product-rule jet was checked by hand and against independent double-double series, with no division left on the torus walk and 0 wrong in the box. Both find MAJOR 2 fixed at a span's start only.

## Ruled MAJOR

**1. The end rule's refusal is dropped at the STOP end** (read 1 MAJOR 1, read 2 D1; both demonstrated).
- `place_root` hands the run as `(root, end)`, which is descending for a root past the stop. `PlaceWhy::Unjoined` keeps it as handed, and `place_past`'s window hull (cross.rs ~l. 2141) assumes r0 < r1. So the window stays off the span, is discarded, and the door answers "no meeting".
- Fix: take the window over the run in either order. Both reviewers show one line, `let (r0, r1) = (r0.min(r1), r0.max(r1));`, ahead of the hull; use whatever the code's own `ascending` helper is.
- Look for every other consumer of a `(root, end)` pair that assumes ascending order, and say what you found.
- Rows: every end-rule row reads BOTH ends (`SpanEnd::Start` and `SpanEnd::Stop`), and closes on the exact count expected, not `met >= 20` (read 2 D6).
- Batteries, base against head:
  - read 1's 3,456 arcs (four near-Villarceau fixtures, both ends);
  - read 2's 68 in-box stop-end arcs;
  - your own three carriers at ε 1e-9.
- Report: 0 arcs answered short a meeting, at either end. The stop end matches the start.

**2. `run_within_reading` reads an end in the band's gap as Off** (read 2 D2; demonstrated). Ruled MAJOR: it gives wrong answers in the box.
- The doc says this is "as a two-valued reading always read it". It is not: main never read the run's ends, and joined these runs.
- Read 2 found 285 arcs that differ only so (main answers the end's meeting, head none), all with |δ(end)| within 1% of ε. In 250, the exact distance is inside the zero band. In 140 of those (63 rows, in the box), head's answer has no meeting for the crossing at all.
- Ruled:
  - An end reads `Off` only where it is decided off (`Positive` or `Negative`); that much is new and sound.
  - An end whose distance is in the band's gap is not `Off`. It falls through to the pieces, as main read the run. Do not make it `Uncertified` either: that refuses 250 right answers to fix 35.
  - The open half of the splice issue (`work/splice/an-end-on-a-torus-past-a-shallow-crossing-reads-no-meeting-where-the-run-certificate-runs-out.md`) stays open. Make the doc say exactly what is read.
- Rows: read 2's 63 in-box rows become a row (or a battery row over them), green on head after the fix.
- Battery: the 285 arcs, base against head. Report every one still differing from main, with its exact distance.
- If the fix moves any of the splice issue's 17 gap-band rows to a refusal, stop and tell me.

## Ruled MINOR

3. **Refusals of main's right answers, stated by class** (read 1: 42 end meetings at ellipse R 10 / r 1, ε 1e-9; read 2 D3: 72 on its battery).
   - Both reviewers judge the refusals sound: a far root's run, whose middle is in the gap, refuses the whole arc though a near root holds the start. The body's "no answer turned to a refusal" is false. Re-count after fixes 1 and 2.
   - In the body, state each class with its count at the three ε and its smallest body, and say whether someone writes it naturally. If you judge it natural, stop and tell me before the push: it goes to Ev (PR 8299).
4. **`place_by_runs` compares only neither-joined and all-joined** (read 1, by inspection). With two uncertified runs, an inside root is placed without refusal. Add a row that reaches it, or show it unreachable with a debug assertion naming why. It must refuse where a run is uncertified.
5. **No row reads a run whose middle is in the gap** (read 1; its mutant survived). Add one, and say which mutant it kills.
6. **The body's account of the out-of-box answers** (read 1 Q3, read 2 D4).
   - The doors answer outside the box: it is checked in topo, not at geom-brep's doors. Every such answer fails the standard.
   - Read 1: 25 of its 34 lie at 1.5e3–4.5e3 m, not "7e3–1.5e6 m". Read 2: all of its are the 9,000 m family.
   - Restate it with the true ranges and where the box is checked. Nothing in the box is wrong (read 1: 25,262 in-box answers all right).
7. **The judge's correction** (read 1's addendum). It is sound in substance: a meeting off the arc, held as the start's, is right by C5's end rule. But it is a patch in form. Make the judge read `on_span` and treat a joined or end meeting as standing at its end, with no shifted arc. The doc of any reader that takes the meeting's parameter must say it is not a point of the arc there: read 1 measured it up to 6.2e6 ε of arc before t0.
8. **A stale doc** (read 2 D7). Fix it.

## Ruled NOTE, file or state

9. **The first-harmonic arm answers "no meeting" at an end on a wall**, on main and head alike (read 2 D5; 20 arcs). Pre-existing. Add its measured pose to the P2 closed-form-slack issue it belongs to. Do not fix it here.
10. **Mutant N1b survives** (read 2). Say in the body whether it is equivalent, with the reason, or kill it.
11. **A curve_pair fuzz row is red at seed 0xe23df1835f11f0ba on main too** (read 2). If no issue names it, file one (`work.py new … --kind issue --program oneround`) with the seed and the command; otherwise cite it.
12. **Isolation.** Read 2 reports that your fix-pass-1 body names the other review's branch and summarises it. From now on the body cites the fix list, not either review's branch.

## Then

- One push to `oneround/conic-distance-walk`.
- Update the body: one line per item above; the batteries' before and after counts; the three ε.
- Run locally: the workspace suite at profile ci, the gates, clippy with CI's flags, and the slow rows of the files you edit.
- Send me at most 40 lines: the sha, items 1 and 2 with their counts, item 3's classes, and the checks. Both reviewers then make a last delta read.
