**Branch:** `ux/opening-in-step`, from `origin/main`. **Rows:** `work/ux/opening-a-document-slows-faster-than-it-grows.md` (P2) and `work/ux/a-landing-lists-every-output-for-each-pick.md` (P2, E), which is probably part of it.

A document of 400 patterns takes 21 s to open, and one of 100 takes 2.1 s. A person waits for that at every open.

1. **Time the stages first**, at 100, 200 and 400, for patterns and for body copies, in release at the workspace's own opt levels: the parse and its load checks, the evaluation, the gather, the at-rest checks, the display budget's fit, the pick index, the first frames. Take the build after PR 10479 and PR 10425, since both moved work about. Send me the table with what you think each square is, and go on without waiting.
2. **Cure `named_outputs` as its row says** (a node's outputs read off a table by node, and not by filtering the whole document's), and see what is left.
3. **Then each square that is left**, largest first, as long as the cure is one that the code wants anyway. One that needs a design gets a row of its own with its share of the time, and stops there.

**Hold it by counting, not by timing:** a row that builds the document at n and at 2n, counts what the stage does (outputs listed, names compared, pairs tried), and is red when that more than doubles by a margin that you say. Nothing goes into shipped code only to be counted (DESIGN `[simple.checks]`): use a counter that exists, or count from outside through what the test supplies.

**Beside you:** PR 10701 and `ux/as-it-settles-kept` rewrite `eval/schedule.rs` and touch `eval/mod.rs`; `ux/as-it-settles-window` owns `crates/viewer/src/session.rs`, `evalseam.rs` and `pickcache.rs`, and will hand the pick index out body by body. Tell that lane (`session_013mPGJ2sfLAfqA1LYJnU5KF`) before you change `pickindex.rs` beyond a call. `ux/census-log` is in `product.rs`.

No result, name or record may change: the pinned digests stay as they are. One review, of style, unless a cure turns out to need more. The PR body leads with the table, before and after.
