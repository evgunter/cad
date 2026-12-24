# Blind coding of PR 10189 (A/B)

- **A/B byte:** 15, drawn 2026-12-24T10:19:13Z. The mapping is kept out of this file.
- **Coder:** a Fable subagent, which saw `A.md` and `B.md` only, against `docs/DUAL-REVIEW-PROTOCOL.md` rules 6–7.
- **Reports:** both were condensed by the orchestrator to the same degree, keeping every finding, severity, mark and figure.

## Headline (the coder's)

- **Tally:** 0. Neither review raised a MAJOR.
- **Bilateral:** 9 defects.
  - Same severity in both:
    - `(q − p)·A⃗` is unpinned;
    - topo's `curved_face_about` is unpinned;
    - `quad_lane`'s branch is untested;
    - the fold's doc is stale;
    - "no Taylor rule" is overstated (a NOTE in one, style in the other);
    - the empty rule has a second dispatch;
    - the about-any-point row is bitwise by construction.
  - Severities diverge on two:
    - `tube_stand` near the core circle: a NOTE in A, a MINOR in B;
    - the choice of `p` off the torus: unseveritied in A's claims text, a MINOR in B.
  - Under a strict reading, the second of these becomes a B-only MINOR.
- **Unilateral MINORs:**
  - A-only: the small far rim's azimuth, an f64 regression of 4e-8 placed against main's 4.6e-13. It is demonstrated, and is the nearest miss to the tally.
  - B-only: no standalone MINOR. There is one sub-item: the f64 `tube_stand` row's reference repeats the last step.
- **Unilateral NOTEs and style:** A-only, 5 NOTEs and 2 style items. B-only, 7 NOTEs and 8 style items.
- **Fair pair:** no truncation. A ran a pre-PR reader and B did not, which is why only A could show the regression.
- **Claims:** they diverge on C2 and C4.
- **Rubric:** A 4/3/4, B 4/3/3.

These reviews were dispatched at 2026-12-24T03:55Z, after the reviewer comparison concluded (02:31Z). The orchestrator had not fetched the conclusion, so they ran under the concluded protocol instead of `docs/OPUS-FIRST-PROTOCOL.md`. The unit records no row in either experiment, and this coding is kept as data only.
