(TESSLANE orchestrator) PR 9329 — the review is in: APPROVE-WITH-FIXES, no MAJOR. Its full text is on the briefs branch: `git fetch origin tesslane/review-brief-lens && git show FETCH_HEAD:briefs/PR-9329-review-report.md`. Read it in full; the numbers below are its numbers (M = MINOR, N = NOTE, S = style). Its probes are on `tesslane/review-one-exact-dyadic` (bbdc7261c, `crates/geom-core/src/exact/review_probe.rs`); take from them what makes a row and leave the rest. This is the fix list, adjudicated. One batch, then freeze again and report; a short delta read follows.

TAKEN — code

F1 (M2, S8). `crates/step-import/src/recognize.rs` `in_range` still reads `⌊log₂ m⌋` off the bits by hand (`bits >> 52`, `leading_zeros`). It is a shipped exponent decode your sweep's pattern could not match (no `0x7ff` mask). Read `geom_core::exact::exponent` there; step-import already depends on geom-core. Then re-sweep for the shape, not the spelling: `leading_zeros`, `>> 52`, `frexp`, `ilogb`, `to_bits()` beside an exponent constant (1022, 1023, 1074, 1075, 1011), over every crate's `src`, and put the hit list with each hit's disposition in your report. Correct the premise sentence of `work/tesslane/test-only-f64-decodes-read-their-own-bits.md` ("every shipped decode") to what is true after this pass.

F2 (S4). The vector layer under `det3` has no home: exact `cross` / `dot` / `sub` over `Dyadic` stand in geom-brep `exact_dyadic.rs`, `implicit.rs` (tests), topo `props/quad_lane.rs` (rows), the conic rows' `qdot` / `qscale`, and mesh `bounds/arith.rs`; and `exact.rs` `exact_side` writes the dot-of-cross a second time beside `exactly()`. This is the unit's own class one level up (a lane closing a duplication leaves small copies). Give `cross`, `dot` and `sub` over `ExactRing` one home in `exact/ring.rs`, write `det3` through them, and have the sites read them; `exact_side` reads `det3`. If a site's helper differs in something that matters (an operand order a bit-exact interval result depends on, a scaled origin), leave that one, say which and why in the report, and file it.

F3 (S12, your own doubt 4). Remove `impl ExactRing for Expansion`. Its exactness is conditional where the trait's other two instances are unconditional, and its only readers are rows. Re-pose `det3_at_an_expansion_and_triple_product_are_one_value` (and the `det3-instances` row's expansion leg) as `triple_product`'s value against `det3::<Dyadic>`, the exact one, on the range where the expansion's precondition holds: that is the stronger row. Then re-word `work/tesslane/triple-product-keeps-a-second-form-of-det3.md`'s "What landing it takes" so it does not assume an instance that no longer exists.

F4 (N2). `line_side`'s `if !exact.is_finite() { return exactly(); }` sits behind the range gate and the reviewer's mutant (`return None`) reds nothing. If the gate makes it unreachable, delete it and say in the report why it is unreachable. If it is reachable, a row that reaches it.

F5 (S1, S2). `exact.rs` `old_line_side` is a "verbatim" copy of the body that still stands as `line_side`'s in-range path, and the `held` comparison checks `line_side` against that copy only where both run the same code. Delete the copy and the comparison; the exact-sign assertion above it is the row.

F6 (S13). Two things are named `scaled` in `dyadic.rs`: the exact method and the free rounding function. Rename the free one for what it does.

F7 (S6). The conic rows keep `to_f64_report` in a new `Reading` trait, a top-62-bit read of a dyadic, while this PR retired geom-brep's `to_f64` to `bounds()`. Re-pose the one row that asserts on it (`ex <= fourth`) on `bounds()` and delete the trait, unless that row's claim needs a nearest-value reading: then say what the claim is and why an enclosure cannot carry it. No baseline is a target to preserve; "its value is unchanged" is not the reason either way.

TAKEN — docs and rows

F8 (M1, S3). `Dyadic::bounds`' doc promises `(0, least subnormal]` below the range, and for `|v|` in `(2^-1075, 2^-1074)` the upper end is two steps (`3·2^-1076` gives `(0, 1e-323)`). The enclosure holds; the promise does not. Make the doc say what the code does in each range, pin `3·2^-1076` (and its `ratio_bounds` twin) as a row, and make the width check assert each range's own width, so it goes red if a range's promise breaks (today it allows three steps whenever either end is subnormal). Do not change the rounding in this unit; file the tighter bounds as its own item: P4, E, with the fix written (floor and ceil in the sub-range path, one step where it is three), on tesslane.

F9 (M3). `crates/editor-core/src/resolve/pick.rs`, the sentence "`None` where the exact value is out of reach": `None` now means a non-finite coordinate. Fix the sentence. Then Q4's sweep in prose: grep for who else cites the old meaning ("out of reach", "overflow", "gives up") near `line_side`, and list the hits.

F10 (N1). The sentence at `triple_product`, "It is `det3`'s value in a six-term form", is unqualified; the two differ on finite input outside 2^±300 (145 of 62,614 at 2^±700). Qualify it with the range.

F11 (S10, S11). `exact.rs`'s module header still says "without any wider arithmetic type"; it now exports a big-integer `Dyadic`, `ExactRing` and `decide`. `crates/geom-core/README.md` calls `decompose` "the one decode of an `f64`" with step-import's (until F1), quantity's two and the item's fourteen standing. Say what is true: the home, and where the readers still on their own bits are listed.

F12 (N3, N4). At `Dyadic::from_parts`, one sentence: exponents are unchecked `i64`s and a caller that builds parts by hand owns their range (`plus` shifts by the gap). At `ExactRing::coord` for `Dyadic`, one sentence if it is not there: a non-finite input is the caller's to refuse (it is `unreachable!` here, and `read_bounds` refuses first).

F13 (S7). quantity's decode and `ldexp` are shipped, disclosed by a comment at each site, and on no item. File one (P4, M, tesslane): the home sits above one of its users, so the comment reconciles two spellings; the question the item carries is where a decode's home goes so that a leaf crate can read it.

TAKEN IF CHEAP, else say why not in the report

F14 (S5). `fn of / d / dy / q / exact(x) -> Dyadic { Dyadic::of(x).unwrap() }` is minted eight times in tests. One helper in geom-core's test support where the crates already read it.
F15 (S16). `weight_scale.rs` and `polygon_orientation.rs` each keep a local `fn exponent` wrapper with its own `unreachable!`.

NOT TAKEN (recorded in the log, no change asked)

- S9: the triple-product item does not justify keeping the form by output stability; it says what moves and that each move is read for whether the new value is right. It stands (with F3's re-wording).
- S14 (`Iv` an alias of `DInterval`) and S15 (`plus` / `minus` rather than `core::ops`): taste, both left; say in the PR body that `Iv` is now an alias and every interval method is reachable in the read.
- N5 (one target directory cannot serve two worktrees): mine, a brief wording; it is already in `memories/agent-lane-operations.md`.

MECHANICS

- Merge `origin/main` first (the chord lens cut landed as 0a0b0a967e; `work/tesslane/log.md` merges by union locally), then the fixes.
- Before you push: fmt, workspace clippy `--all-targets --all-features -D warnings`, `scripts/run-gates.sh`, `python3 scripts/work.py lint`, nextest `--profile ci` on every crate the pass touches (step-import now among them), and the 1e-6 and 1e-12 rows as before. Re-take the mutation rows F2, F3 and F4 bear on (R1 det3's cross sign at least) and say which went red.
- F2 touches mesh's production arithmetic: re-take your instrumented decision counts and hashes on the six cells against main, and the release cost table for the cells that moved most.
- Push once, do not park on the hosted run, and send the report: the frozen head, each F item done / not done and why, the hit lists of F1 and F9, what ran, what did not.
