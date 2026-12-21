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
