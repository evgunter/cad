# PR 10977, the fix pass

Report: `briefs/reports/review-pr-10977.md`. After the P0 (`briefs/a-rest-whose-area-is-not-read.md`). All findings accepted, as follows.

1. The rest half of the row `a-reached-cap-picks-whether-two-faces-are-glued-…` moves to the P0's row, and `WITNESS_SEGMENT_CAP` and `WITNESS_CELL_CAP` are marked by what is so once that is on main. The glue half stays P2. Name the readers that the row left out (`ops.rs` `Held::apart`, `vtxfac.rs`).
2. `BALLS` is `construction`; its doc's "more only raise the bound from below" goes. A lower bound that falls with more work can also be kept at the best seen: say on a row if that is worth it, do not build it here.
3. `GROWN_ON` and `LOOKED` of the turn are `construction`. `CLIMBS`: settle the box's case by reading; if you can't, `construction`.
4. `DEFAULT_MAX_CELL_DEPTH` is `construction`: the tie rule.
5. to 7. and 9. Correct the reasons and the body as the report says.
8. `site_scan.py`: read the mount where the code is found, not by name in the raw text, so that the two are one place (S9). The three spellings that fooled it are self-test cases.
S1. Every doc above a marker that names another class than the marker: sweep them all, in `topo`, `geom-brep`, `geom` and `geom-core`. A doc need not name a class at all, since the marker does (S4).
S2. The two searches name each other in one line each.
S3, S5, S6: grep `cap` markers for "too" and "and so which"; replace a reason that is only a pointer by the reason; say wider or lower than what.
S7, S8: your judgement. S10: the scaled table leaves the row, since the P0's rows replace it.

Then its own gates and self-test, clippy, `topo`'s fast set if any code moved. I read the delta; no second review.
