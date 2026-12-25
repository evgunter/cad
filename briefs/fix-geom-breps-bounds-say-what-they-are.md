# Fix list: PR 10959, `geom-brep`'s bounds say what they are

The review is `briefs/reports/review-pr-10959.md`: APPROVE-WITH-FIXES. Six of the 48 `cap` markers have the wrong class, and no value moves. I read findings 1, 2, 4 and 6 against the code and the rows, and take them all. Your head was frozen at `0d2888ab584`; the freeze ends with this list, so work on the PR's own branch.

## The classes

1. **`LAY_ROUNDS` and `LAY_PIECES` are `construction`** (finding 1). `Ends::branches` answers any refusal of the Hermite carrier by the marched one, so what they refuse picks what is stored. The reason says that, and the program row's list ("The sites where a spent bound starts another construction") gets both names. The reviewer looked for a third under `Ends::hermite` and found none. Look once yourself from the other end: every constant that `LocusCertificate::searched` can come to refuse on.
2. **`QUOTIENT_WORK_MAX`, `WINDOW_COPIES` are `unsettled`** on `a-body-stands-whose-edge-check-4-ran-out-of-work-on` (findings 2, 3). Put the reviewer's text into that row, with its table of the flat floor beside the cylinder: it is the first input on which more *work* answers there. The row stays P2; say in "Why P2" that a wall of degree 19 is what it takes, and that no whole body was built. Your counts go under "Counted" as I asked.
3. **`SAMPLED_CUTS` is `unsettled`** on RESTFRONT's row `a-sampled-edge-the-chart-singularity-reading-cannot-settle-is-exempt` (finding 4). That row still calls the constant `SAMPLED_BUDGET`, and its line numbers are old: mend the name and the place, nothing else of it.
4. **`SPREAD_HALVINGS` is `unspendable`** (finding 5), and the program row's line on it changes. The reason says that all 52 always run and what turns on the number.
5. **`Coeffs::times`'s doc is wrong** (finding 6): "the contact is read there without it" does not hold for a wall's row on a plane. Mend the doc, name the limit on the row of check 4 (degree 16, lower than anything above), and leave `BINOMIAL_EXACT_MAX`'s class.
6. **`QUOTIENT_WORK_MAX`'s doc** gives (24, 10) as the Bézier wall that comes to the limit. By its own formula the first at degree 24 is (24, 13).

## The reasons

7. **S1 is the one that matters after the classes.** A `cap` reason that says "refuses" is a statement about the kernel, and whoever puts a factor on the constant will trust it. The reviewer's table follows all 48 to their reader's end: go through your reasons beside it, and where the reason stops at the constant's own function, let it name what the last reader does. Short: no reason needs a second line for this.
8. **S5, where it is cheap:** "wider", "looser" than what a larger count would leave.
9. **S3:** the four docs that state the class beside the marker lose that word (`end_root.rs`, `pcurve_cache.rs`, `chart_singularity.rs`, `ruling.rs`). The marker is its one home.
10. **S2:** four constants typed `Cap` are `construction`. If their readers hold them by `Allowed::fixed`, the type says it at the reader, and one sentence in the program row settles it. If one is read as a bare `Cap`, or by its `size()`, hold it by `Allowed::fixed` where that is a line; else the row names the unit that does it (the ruling sweep's or unit 8's).
11. **S4:** `CLOSE_DEPTH` stated from its own argument, not as twice `NARROW_DEPTH`, if the number stays the same. **S6:** the long line.

## Then

- The counts in the PR body and the program row: `cap` 42 (32 bare), `construction` 56, `unsettled` 8, `unspendable` 103, `floor` 1, if you agree with every one of them.
- Merge main. Run the gate and its self-test, `from-f64-allowlist.sh`, `work.py lint`, clippy and the doc gate over `geom-brep`. No test run is owed for markers and docs. If 10 or 11 touched code, run the rows of that file.
- Report the head and what you did otherwise than this list says. I read the delta and merge.

For `topo`'s part (PR 3, with another lane): tell me in the report which of your reasons you found hardest to get right, in two or three lines. It has 100 sites of the same kind.
