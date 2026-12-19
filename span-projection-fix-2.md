# U9 span-projection: fix pass 2 (PR 9599)

The delta read at head `2b3ac4a87` is in: `oneround/review-span-projection-5d6cc33c` @ `d5b186222a`, `review/PR-9599/delta-report.md`. Read it in full. Verdict: APPROVE-WITH-FIXES. Every item of fix pass 1 holds under execution, including the M3 (b) pin row going red with `len` put back for a's far end. Rulings below. Discipline and the foreground rule are as before.

**D1 (MAJOR, main's too) — TAKEN, fix it here.** `census.rs:6308–6311`, `ee_bound_backed`.
- **The fault:** where an overlap's bound is b's stored end, b's coordinate is read from a rebuilt point, `q = a.p0 + û·s`, through `eb.line().param(q)`, and then compared with `eb.far()`. That is two readings of one stored point, and `pm_census_bound_end` escalates. It is ruling (b)'s class at a site the sweep missed. The reviewer measured: at ε_min, 1193 / 7900 / 12321 escalations per 20 000 at 300–1000 m / 1–2 km / 2–3.4 km; at 1e-12, 4 at 1–2 km and 149 at 2–3.4 km. Main reads it about the same.
- **Rule (b) applies:** a bound that is a stored end reads that end's own stored coordinate, with no point rebuilt from a's axis.
- **Pin it:** a row like the delta report's probe that reads Touch with no escalation from 300 m to the diagonal at ε_min and 1e-12, and goes red under the rebuilt-point form.
- **Body:** "every reading of a span's end uses that coordinate" must be true on both sides. Say what changed at this site and give the counts before and after.
- **If** the fix reaches beyond `ee_bound_backed` and its callers, or moves any verdict, stop and tell me before you push.

**D2 (MINOR) — TAKEN.** The pin row's 1e-12 leg cannot fail as drawn (250 draws against 13–69 per 100 000). Draw it where the class lived: past 2048 m, with enough draws that putting `len` back for a's far end goes red at 1e-12 with ε_min skipped. If the cost is too high for the default set, put that leg in the slow set and say so.

**D3 (MINOR) — TAKEN.** Putting `len` back survives the full topo fast set at five of six sites: `edge_vertex_at`, both cuts, the meetings' `CarrierSpan`, and the midpoint clip. Add rows, or extend one row, so that each of those mutants goes red by name. Run them.

**D4 (MINOR) — TAKEN as a sentence.** The floor row's exact value takes the rounded axis as given (about 0.43 of main's floor at the diagonal against the true chord). Say so in the row's doc and in the body. It still fits 32·u·D.

## Then

- Run the edited rows at default, 1e-6 and 1e-12, plus ε_min for D1's and D2's rows. Run each mutant named above, and the topo fast set.
- Push once. Update the body with a "Fix pass 2" section, one line per item.
- Send me the sha and stop. The PR still merges after 9580.
