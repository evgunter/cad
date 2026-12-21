# The rest head's three strata (`embed/rest-head-strata`, PR 9718)

- **Tier: dual, letter H.** Logged in `work/embed/log.md` by PR 9709 (merged 02:22Z), before the draw.
- **Frozen head:** `a3a86a0c8b14827e940224b125b4ecded23ac477`. It is stacked on the placement's frozen head `2b81a56124` (PR 9713), which it merged, and it has not merged main. The unit's diff is `2b81a56124...a3a86a0c8b`. PR 9718's base is `embed/rest-trim-bound`.
- **The lane's checks** at the frozen head (opt level 1):
  - fmt, clippy `-D warnings`, gates, rustdoc and lint are clean;
  - topo ci 5543/5543; sweep ci 3060/3060; the diff's slow set 71/71;
  - ε at 1e-9, 1e-6 and 1e-12 on the new and edited rows: 9/9.

## The draw (05:04:32Z, /dev/urandom)

- **The R2 byte is 78.** Even, so R2 is the FO pair's (R1 Fable, R2 Opus).
- **The blind byte is 224.** Even, so A = R1.

## Dispatch (05:06Z)

- PR 9718 is opened with base `embed/rest-trim-bound`.
- The brief is `briefs/review-strata.md` on `embed/w3-briefs` @ `7c7dbf5ccf`.
- Both reviewers were dispatched together, at 05:06:41Z and 05:06:44Z:
  - R1 (Fable): `session_018u3gVGvEeFBVL8qPGJ1QW6`
  - R2 (Opus, by draw): `session_018u3gVJK1PLwUebqJA7W5kr`

## R1's report (05:45Z)

Saved verbatim in `PR-strata-R1-report.md`. R1 approves with fixes: no MAJOR, four MINORs, five NOTEs.
- No wrong `true` was found, by reading or in about 84,000 seeded random readings.
- The MINORs:
  1. The foot parameter's step term is unpinned, DEMONSTRATED (under the mutant, a wrong `true`).
  2. `inside_span`'s strictness is unpinned.
  3. The `plane_feet` hull rule and its defect are unpinned.
  4. The brackets against the vertices' error in item 3's text.
