Designer A: the whole set on B's prototype (98cc45963, stage alone). Pushed to analysis/design-fork/graze-loops-hard at 709b44954: 162 cases (78 new), README with the table, results/form-B-98cc45963.txt (one line per case), runB.sh/summB.sh. Limit 120 s (first 84) / 150 s (rest), all three eps agree unless said.

Headline stands as in my interim: the only clear on a real loop is `pocket` (LoopFree([]) in 3.5–4.3 s at 1e-6, 1e-9, 1e-12; 12 at-end cells, none live). It is the rule as worded, not the side test or the coincidence guard. The loop is inside both faces but wholly within 0.6 eps of the end; the rim edge against that wall refuses (Unsettled(Floor)), and answers 0 meetings on the twin. So the rule is sound only together with the edge's read, and the text should say that a set-aside patch is answered for by the edge.

One line per family (loop / twin):
- part T=100 and T=0.3, rows 0 and -0.9: declined at the patch step (at-end cell not regular beside a live one), all three widths, 17–85 s / same. One twin (1e-12, T=0.3, row -0.9) no answer.
- part, row +0.9: T=0.3 declined Floor before the sweep (6–17 s) / same; T=100 declined at the patch step at 1e-6, no answer at 1e-9 and 1e-12.
- part-tan (tangent along the row under the risen part): declined at the patch step, 31–69 s / same; row +0.9 loop declined Floor, twin declined at the patch or no answer.
- high: declined Enclosed at the loop's own cells, 13–22 s, with all 64 at-end rim cells set aside / twin CLEARS in 1–2 s. The one family where the rule both acts and gains.
- lip, lip-tan, cap (both depths), two, round: no answer / no answer, never reaching the patch step (in the regularity sweep). So these say nothing about the rule, including "rise by sign alone".
- lip2, two2 (my single-critical-point remakes, which do finish): declined Enclosed at the loop's own cells, 3–9 s / twin clears 0.1–0.2 s. But no cell was at-end (the row there is off the partner, so phi excludes it): they do not make the rule act either. two2 is the only two-ends case that answers; the patch step is not reached in it.
- pocket: CLEARS / clears.

Which cases reach the patch step with at-end cells: part, part-tan, high, pocket. Only high and pocket get a patch set aside; part always declines there, twins included, so the rule gains nothing on a wall that rises along part of the rim.

Not attacked, and I say so plainly: "rise by sign alone" (no finishing case has an at-end cell resting on the rises() branch with a hook back down); a patch joining the edge only through a corner; a patch on a side that does not bound the wall's face; a loop crossing a periodic seam (by my reading of the code that last one would clear, and only by the missing side test, but I have not run it). `round` (loop round a patch) and `two` did not answer in 150 s. I can build finishing versions of these next if you want them; say which first.
