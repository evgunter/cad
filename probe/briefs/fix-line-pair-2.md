(BOXFINISH orchestrator) Line pair, PR 9083: both delta reads of `c03d65762e` are in. Both are APPROVE-WITH-FIXES with no MAJOR. Both found the first review's two MAJORs fixed, and neither could falsify `LineFrom::Along`. This is the ONE fix list. Fetch and merge both reviewers' new rows: `boxfinish/review-line-pair-1` @ `04de8323b2` and `boxfinish/review-line-pair-2` @ `edb1d88d39`. Then report item by item (TAKEN / ARGUED), with a fresh hosted run on the new head, and freeze. After this I read the delta myself.

1. **The pins re-cut today name a false cause.**
   - Main's merge base `eb7d6574d6` already reads `sym_9` symbolic 1566 against its pin 1542, and the bracket's leaf `[1419, 1623, 0, 4]` against `[1399, 1557, 0, 4]`. Main's nightly 50448586029 is red on both rows (jobs 155702210745, 155702210769).
   - With the edge carrier spelled back from one chord read, the head still reads 1566 and `[1419, 1623, …]`. On the merged tree the line pair moves neither.
   - So the comments at `sym_9_retry_interval.rs:487-490` and `:652-655` ("when a line recorded its director and signed length … the pad's line carriers are the exact axis beside the fillets' radials") are false.
   - Fix: state what was measured (main moved; this unit moves each by 0). Then record the re-pin under main's open row `work/green/main-red-sym-9-the-ladders-receipt-reads-symbolic-1492-against-its-pin-1436.md` as a dated paragraph: what main reads at `eb7d6574d6`, that this PR re-takes the pin at main's reading, and that the moving merge is still unnamed. Do not close it; its owed bisect stands. The bracket's pin goes the same way, beside it in that row.
   - The `LADDER_TERMS` entry of `BRACKET_LEAF`, `[1397, 1559, 0, 20]` → `[1417, 1625, 0, 20]`: measure it on main's merge base the same way, and state its cause accordingly.
   - The L-face receipt's cause holds; leave it.
2. **Text today's merge made false.**
   - README, profile's line-record paragraph (l.608-611): "a segment that starts at a fillet's tangent point … has its stride minted from its own chord". A run-in from a trailing head records `Along(pending.dir)` (`path.rs:3397`, `:5641`), and the seam retrim keeps the first side's director (`:3907`).
   - `HeadStride`'s doc (`path.rs:3363-3368`): "mints every other line's from its own chord". `Along` ignores `Reached`.
   - `Stride`'s doc ("minted at one site per kind of side") lists its mints as `mint_stride` and stated sides only. `Along` is a third kind. Say what its `end_from` is at `Sym`: a form only where `(to − head) ∥ u` is one and `u·u` folds. One reviewer found every line of the fillet family proving zero under `SymRules::none()`; state that scope, no wider.
   - The Closed section: "`sym_9`'s receipt (1510 → 1490) is accounted in its pin" is stale, because the merge took main's side of that comment.
   - The PR body's item 18 still says PR 9119 has not landed, and its CI section must cite runs on the new head.
3. **Coverage on the frozen head.** Every run the body cites for the failing set, the 1e-12 list and the tour predates today's merge, which re-wrote the run-in and the seam retrim. On the new head, run and list:
   - the unit row's failing set;
   - the 1e-12 list;
   - the slow rows of the edited files;
   - the tour.

   Hosted runs with the demos, or local runs with the command and the counts.
4. **The door's read-back (`seg::read_back_line`) is held by no row.**
   - With it reading nothing, the whole profile suite passes. No public input reaches its refusal.
   - At `Interval` and `Sym<Interval>` it is skipped (`Witness::Exact`, `seg.rs:907`), so only rows guard `Along` there.
   - Add a unit row that is red when the read-back reads nothing, or argue why the read-back stays with no row.
5. **`retrim_first` writes `first.reached = Reached::Trim` (`path.rs:3900`) and nothing reads it.** Deleting the write turns no row red. Also, `Reached::by(RunIn) → Pen` is an equivalent mutant, since a run-in is always followed by its arc. Remove the dead write, or give it the reader it implies. Say in one sentence why `Along` does not consult `Reached`.
6. **`path.rs:3749`: `Leaving::Unset => Err(disagrees(…))` matches a value built two lines up as `Line` or `Arc`.** That is a typed refusal no input reaches, the shape item 11 removed from `PlanarChain::of`. Make it unrepresentable, or argue.
7. **`revolve/axis.rs` mixes spellings in one arm.**
   - `s* = −r/dr` and the half-angle are read off the vertices, but the apex is `stride.part(s*).end_from(a)` (`axis.rs:734`).
   - By your own item-8 measure, a collapsed revolve run misses its last vertex by up to the cosurface margin (the kink rows join at 150-500ε). That puts the apex off the axis by up to `s*·margin`.
   - Read the apex off the vertices as well, or add a row measuring the apex's radius on a collapsed run and argue it.
8. **Two rules for one situation.** `Along` records a held unit beside a length read along it, while a trimmed hop still mints its chord: the shape you declined for the hop on 12-13. Either both take `Along` or both mint, or say in one sentence what separates them.
9. **Re-run on the new head:**
   - the y-arm mutants of item 3 (length from the chord's norm; the sense dropped);
   - the first reviewer's five gate spellings of item 9.

   Report what each is red under.
10. **Style, take or argue:** `path.rs:5186`, where the read-back's miss is a typed `UnderdeterminedLeg` for what its own doc calls the construction's defect.

ETA first, then go.
