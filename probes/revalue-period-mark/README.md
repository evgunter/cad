# Where two builds part at a period mark: the probe

Read-only instruments behind the row
`two-revalue-documents-part-at-a-period-mark-read-at-exactly-zero-on-the-gate`
(EMBEDGATE). Nothing here is wired into a cargo target, and `probe.patch`
is not for main. It applies to `embedgate/gate` `cb999c93395` and, with
`git apply --3way`, to `embedgate/merge-main-2` `4f42b28a516`.

- `probe.patch` tags each recorded decision with the at-rest ask it was
  taken in (0 outside one) and keeps the stack of a period mark read
  within 1e-12 of zero. It adds the ignored test
  `revalue_corpus::probe_parting`. `PROBE_CHECKING=1` runs the whole of
  `AtRestBody::validate` under `k_stats::checking`, for a trial of that
  change.
- `compare.py <dump dir>` aligns the two builds' decisions by stream: the
  build's, each ask's, and each without the F31 predicates.
- `bodies.py <dir>` compares the bodies in `<dir>/dump`, as each ask
  received them.

Run, after `cargo test -p editor-core --test all --no-run`, from
`crates/editor-core`, with the test binary it names:

    PROBE_DUMP=<dir>/dump REVALUE_DOC=boss_union PROBE_INSTEP=1 RUST_BACKTRACE=1 \
      <binary> --ignored --exact revalue_corpus::probe_parting --nocapture

Leave `PROBE_INSTEP` out for the apart move. Set `CAD_TOLERANCE_EPS` for
another ε. About 30 s a run in a debug build.
