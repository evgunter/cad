# The battery behind `../report.md`

- `battery.rs`: copy to `crates/profile/examples/zz_battery.rs` in a
  checkout of the head and of the merge base, build with
  `cargo build --release -p profile --example zz_battery`, and run with
  `CAD_TOLERANCE_EPS=<eps>`; bodies on stdin, one verdict per line on
  stdout (`VERBOSE=1` adds the refusal's sentence and its `Debug`).
- `gen.py`: bodies built about their fillet, and the 60-digit oracle
  (needs `mpmath`). `allc.py`: the exact table of every candidate of an
  arc × arc pair.
- `batA.py <eps> <stem> [frames]`: the structured battery (six frames
  with `frames`). `batR.py <eps> <stem> <n> [seed]`: the random one.
  `batT.py <eps> <stem>`: offset circles crossing near tangency.
- `anaA.py`, `anaO.py`, `anaF.py`, `cls2.py`, `p1.py`: the analyses
  (base against head; verdicts against the oracle; frames; the rival
  candidate class; the centre against its offset circles).
- `ulp.py`, `follow.py`: one ulp of r; the anchor recourse followed.
- `mutants.py`, `mutants.log`: the thirteen mutants and what went red.

The scripts name `/home/user/review-scratch` and two target
directories; change the paths at their heads. A stem's files are
`<stem>.bodies`, `<stem>.jsonl` (design and oracle), `<stem>.head`,
`<stem>.base`.

## Added for `../delta-report.md`

- `run3.sh <stem> <eps>`: a stem's bodies through three trees (head,
  the no-state, main's base) into `<stem>.y`, `.n`, `.b`.
- `batM.py`: legs ending near the offset curves' other crossing.
  `batS.py`: sweeps from 3e-5 rad to nearly a half turn, six frames.
- `anaD.py <eps> <stem> y|n`: base against a state, with the designed
  candidate's pointwise fit computed exactly. `allc2.py`: the exact
  replica of the head's per-candidate pass for an arc × arc pair.
  `anaS.py`, `arcdev.py`: fit verdicts against the exact margin;
  emitted arcs against the asked loop.
- `mutants2.py`, `mutants2.log`: the seven mutants planted on the head.
