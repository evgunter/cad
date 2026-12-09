# embedcone/apex-remeasure — measurement record (not for merge)

Main `40a4c3e886` plus print-only instrumentation (`TMP_GATE`: the verdict
door asked of every finished body at `AtRestBody::validate` and
`validate_assembled`, printed and never acted on; `TMP_TRACE`: at each
refusal, the refusing cell pair's departure trace: both presentations,
`zero_of`'s operands at its `Local` exits, the planes through the shared
cell and their two signs; `zl=[a, b]` on a `TMPGATE` row counts the ask's
`zero_of` `Local` exits, `a` the touched-with-no-zero arm, `b` the last arm).

Runs: hosted `probe.yml` (this branch's copy sets the two switches, runs
ignored tests with `--no-capture`), slow set included, f64 unless a test
builds at `Interval`:
- `48229118607` (`embedcone/apex-remeasure-measure`): rows 1 and 2, `a2.*`
- `48229122484` (`embedcone/apex-remeasure-measure-b`): row 3 A, B, C, G, F2, `b2.*`
- `48229126856` (`embedcone/apex-remeasure-measure-c`): row 3 D, E, `c2.*`

`*.sum`: each test's asks, the Embedded ones folded to a count, each
refusal with its trace (`summ.py` over the job log cleaned by `clean.py`).
`*.agg`: per test, the refusal signatures and their counts (`agg.py`).
`row1-probe.txt`: `tmp_embedcone_row1_probe`'s face census and verdicts.
