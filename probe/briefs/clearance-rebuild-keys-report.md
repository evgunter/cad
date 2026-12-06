clearance-rebuild-keys: PR #8427, head b7f7d5e758599d5ac9f49f6d1565533a1a22ac0d (cut from origin/main a05891b645).

The construction (`m10_6_clearance_assertion_interval::an_expression_of_one_enclosure_and_nominal_is_not_served_another_rebuilds_pair`):
- A unit square extruded `1 + 1 m·t` (t a free scalar, nominal 0), a copy slid up 1.4 m, `clearance ≥ 0.5` between the top cap and the copy's bottom cap, over `t ∈ [0, 2s]`.
- `DocEdit::SetExpression` on the extrude's Distance to `1 + 1 m·(t·t/(2s))`. `s` is the largest power of two under ε/4.
- Both expressions enclose `[0, 2s]` to the bit and are 0 at the nominal; at the midpoint they are s and s/2.
- On main: every content and naming key is identical over both documents (printed). All 4 nodes are served (`recomputed 0`), and the served verdict cites the first document's pair (top at 1 + s, distance 0.4 − s) where a fresh run reports 0.4 − s/2. Red.
- Not built from the issue's own example: a length·length and a length/length are no formula (`MulNeedsScalar`, `DivNeedsScalarDivisor`), so the varying factor is a scalar. An extrude over a box 2⁻⁶ wide refuses its walls' end, so the box sits under the band. `p` against `4 − 3/p` was not tried.

The fix (the memo hit's guard in `eval_node`, now over `clearance_pair`). A prior verdict that cites a pair is served only where:
- the rebuild's point is this run's (`Witness::param`, as before). This fixes where the rebuild stood.
- the rebuild built the same result at each seat (`Witness::rebuilt`, new: `[Option<ContentKey>; 2]`, the f64 rebuild's content key at each node of `Witness::sides`, recorded in `wire_clearance`). This fixes the bodies the pair was found on. A seat's key hashes all it read, transitively, at the rebuild's values, so any upstream expression edit that moves a rebuilt value moves it.
- A verdict citing no pair is still served across boxes. That is why it is a guard and not a key, the same reason PR 7512's review moved the point out of the key: the key is computed before the verdict is known.
- The query door records `[None, None]` (it rebuilds per candidate; no memo serves it).
- `ClearanceVerdict::pair()` is a new reader beside `point()`. Serialization is unchanged; the binding census is OK.

Item 3, the store: no, by what the key holds. One drive replays one document, and its store lives and dies with the drive. A clearance's store key carries the whole leaf box, and the rebuild is that document at that box's midpoint. No other node reads the rebuild (`reads_the_rebuild`). The construction needs an edit between two documents.

Item 4: the cousin row is closed (PR 7470). At Sym the key hashes the expression's id, so this construction keys apart there. That leaves two rules, by lane: Sym keys the expression; at Interval and f64 the keys hold values and this guard holds a served pair to the rebuilt seats.

Rows and mutants (each run and reverted):
- The construction row: red on main; green here, with `recomputed 1` (the clearance alone).
- `a_clearance_citing_a_pair_is_served_over_its_own_run`: same document and box, a violated verdict, `recomputed 0`.
- Mutant "guard on the point alone": the construction reds, the served row stays green.
- Mutant "guard never agrees": the served row reds (the clearance is decided again), the construction stays green.
- Both rows green at 1e-9, 1e-6 and 1e-12, each under 0.03 s.

What ran on the final head (CI profile):
- Lint job steps as ci.yml spells them: green, except shellcheck (not installed) and actionlint (download), which did not run.
- editor-core whole with the slow set: 3,850 run, 18 red, all main's by name and none in a file this diff edits (the race row; sym_9; ten revalue_corpus; m10_p_lift; m10_di; witness_premises; the seat4/7/8 digests).
- pncad: 104/104. Binding census: OK.
- Not run: other crates' suites, the whole Python suite, hosted CI, viewer and wasm32.

Rows filed: none.

Territory (`work.py territory`): 4 paths. `clearance.rs` (clear, shell); `eval/mod.rs` (borders, tally); `eval/wire.rs` (borders, heldrecords, partframes, selfref, tally), six lines in `wire_clearance` only; the m10_6 test file (certread, ciw, green).

Least sure of:
- (a) That a seat's rebuild content key covers everything the verifier reads of that seat's body. I believe it does (a content key hashes the node's reads transitively), but a seat read through a selection or a family member resolves its body at `sides`' node and index, and I did not build a row for a family seat.
- (b) If an evaluation runs with no rebuild beside it (`lane.witness` None), no cited pair is served. That is safe, but I did not measure how often it happens.

The unit row is not closed.
