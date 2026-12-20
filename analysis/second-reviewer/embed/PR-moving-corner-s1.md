# PR 9666, the moving corner's S1 (`embed/moving-corner-order-zero`)

- **Tier:** dual, letter H (a concurrent pair), logged in `work/embed/log.md` before the draw (commit 38b03de8b4a, PR 9667).
- **Frozen head:** d5d3cec4697. Merge base with main: 27fb1809604.
- **Protocol:** `docs/SECOND-REVIEWER-PROTOCOL.md` at 9269d104dfe.
- **Draw byte:** 77 (odd, so FF: R1 Fable, R2 Fable).
- **Blind byte:** 231 (odd, so A = R2).
- Drawn 2026-12-20T16:08Z from /dev/urandom.
- **Dispatched 2026-12-20T16:09Z**, brief `briefs/review-moving-corner-s1.md` @ baf61c9423d (`embed/w3-briefs`). Both get the same brief, concurrently, on the same frozen head:
  - R1 Fable 5.2 (`claude-fable-5-2`), `session_018u3gVHYVxh5PAShYGh9W6H`, 16:09:18Z;
  - R2 Fable 5.2 (`claude-fable-5-2`, arm FF, a separate agent), `session_018u3gVGApTsK2SpZL97o5xo`, 16:09:21Z.
- **R1 delivered 2026-12-20T16:37Z** (`R1-report.md`): APPROVE-WITH-FIXES. 1 MAJOR (M1, test gap, demonstrated: the provenance mutants m5/m1/m7 survive the PR rows and the topo lib fast set), 4 MINOR (two gate conditions without a row; module doc still value-only; `Tier3Facts::on_plane` docs inconsistent; hosted runs cited for another head), 4 NOTE. Probe branch `embed/moving-corner-s1-review-96935b` @ 9beeb56fd3.
- **R2 delivered 2026-12-20T16:51Z** (`R2-report.md`): APPROVE-WITH-FIXES. 0 MAJOR, 6 MINOR (origin condition unpinned; `/|n|` unpinned; nothing runs the read through its wiring, mutants on_plane-at-presentation/at-check-5/chain-built survive; hosted runs on the parent; `on_plane` doc/kinds; provenance rides `On` not `Psi`, demonstrated), 2 NOTE. Probe branch `embed/moving-corner-s1-review-e8c8dc` @ 07ac418c97.
- **Blinded** (blind byte 231, A = R2): `A.md` = R2's report, `B.md` = R1's, header lines replaced, R2's log path renamed.
