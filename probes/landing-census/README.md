# Landing census probes

MEASUREMENT ONLY, for the at-rest gate's landing census
(`work/embedgate/the-at-rest-gate-certifies-embedding.md`), on gate `9053a00a6d`.

- `reds.tsv`: every red of PR 9757's kernel job (three ε legs) and of
  PR 9689's slow-set job, one line each, with its class, refusal and
  the face kinds the refusal names.
- `refusal-trace.patch`: applies to `9053a00a6d`. With `CAD_GATE_LOG=<file>`
  the gate appends one line per finding (test, scalar, cells' kinds,
  the departure arm's exits on that pair). With `CAD_GATE_PASS=1` it logs
  the finding and lets the body finish, so a test that then passes has the
  gate as its only cause.
