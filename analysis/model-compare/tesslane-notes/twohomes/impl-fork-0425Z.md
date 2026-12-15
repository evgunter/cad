one-exact-dyadic: a cost finding over your 10% line, and a fork for you. Head 9528aa2f3e. The door is in as you ruled in A, the items are filed, and this branch is green locally on everything I've run.

THE SLOWDOWN. `read_bounds` in mesh's release profile, best of 3, main 0b779be07c against this head, two alternating rounds:

| cell | main | this head | change |
|---|---|---|---|
| cubes 125 | 0.011 | 0.013 | +20% |
| cubes 1000 | 0.104 | 0.128 | +23% |
| fan 2000 | 7.1–7.6 | 10.2–10.5 | +40% |
| book 200 | 0.90–0.91 | 1.01–1.23 | +11–37% |
| sphere 64×32 | 0.036–0.043 | 0.044–0.054 | noisy, about +20% |
| sphere 200×100 | 0.39–0.46 | 0.48–0.58 | noisy, about +20% |

The test profile shows the same shape: fan 51–52 s against 64 s (+24%), cubes 1000 0.56–0.70 against 0.63–0.83.

WHAT I TRIED, AND THE CAUSE.
1. `#[inline]` on every ring and dyadic method, in case the crate boundary had cost inlining. No measurable change; I reverted it.
2. A dot-of-cross body for `det3`, `a·(b×c)` with 9 products, which is mesh's old form. That recovers everything: fan 7.2–7.4 s against main's 7.7 s, book 0.89–0.94 against 0.97, cubes 1000 0.09–0.11 against 0.11.

So the cost is the body's form. You ruled that `line_side` keep `None` exactly where it is today. For that, the one body must be `triple_product`'s six-term form, `Σ a_i·(b_j·c_k)` with 12 products, which reproduces its expansion bit for bit, `0·∞` NaNs included. The row `det3_at_an_expansion_is_the_six_products_bit_for_bit` holds that claim, and `line_side_answers_what_it_did` holds the door to its earlier body.
- In mesh that form costs 12 interval or BigInt products where it had 9.
- It also gives a wider interval, so more predicates fall to the exact path.
- The dot-of-cross form at Expansion merges the cross term before scaling, which moves where an overflow makes it non-finite. `line_side`'s `None` could then appear or disappear past f64's range, and nowhere else: its sign wherever it answers is exact either way.

THE FORK:
- (1) Keep the six-term body. Mesh pays about 20–40%: one body, every `None` unchanged.
- (2) A dot-of-cross body, with `line_side`'s `None` kept by a separate guard that recomputes the old six-term finiteness. One body for the value, but a second copy of the old form inside that guard. I don't recommend it.
- (3) A dot-of-cross body, and close the P3 item I filed in this same unit. `line_side` would fall back to `det3::<Dyadic>` where the expansion is not finite and every coordinate is, so it answers `None` only for a non-finite coordinate.
  - The only observable change is `Some` where it said `None`, for rays whose products leave f64's range.
  - Its one shipped reader is editor-core `resolve/pick.rs`.
  - Mesh is then as fast as main, or a little faster.
- My recommendation is (3). It's the fast form and the direction the item already names, and its one behavioural change is past f64's range with one reader, so it is easy to state in the PR. If you want nothing observable to move in this unit, (1) is the honest alternative, with the slowdown recorded on the item.

Until you answer I'm running the full local checks (the ci profile for the touched crates, the ε rows, workspace clippy, the gates, the demos) on this head, which has the six-term body.
