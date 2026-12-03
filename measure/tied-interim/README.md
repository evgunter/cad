# tied-interim: the census door, main against the decided interim and rule A (MEASUREMENT ONLY)

Never merged. Harness: this branch's `MEASUREMENT ONLY` commits. They add:
- the census door (`TMP_GATE`), which walks only bodies with a kept tie;
- `TMP_NO_TIE`, which turns the interim off;
- `TMP_TIE_TRACE`, which prints each pair at a tied vertex;
- `TMPTIE`, each tie's sides, classes and horn;
- `TMPCROSS`, a `Crosses` verdict's distance from the nearest tied vertex;
- `TMP_RULE_A`, the narrowing.

All runs are of `sweep::all`, release.
- `decided-vs-main.txt`: the whole suite with the interim, against main + harness on the 155 tests that hold a tied body (`tied-tests.txt`). Each line gives walks, (before, after, unchanged).
- `decided-embedded-moves.txt` and `decided-crosses-moves.txt`: the moves outside the brief's class.
- `crosses-from-tie.txt`: each `Crosses` crossing's distance from the nearest tied vertex.
- `ruleA-vs-main.txt`: rule A against main on the same 155 tests.
