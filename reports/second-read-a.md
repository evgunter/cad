# Second read of PR 10741, slot a (`9081f867` → `31e320a215`)

**Verdict: CHANGES NEEDED before merge.** Two majors, M4 and M5, probably with one root. No wrong body was found. M4 is a wrong answer from `corner_holds`, which claim 3 excludes; M5 is valid bodies lost, which claim 5 excludes.

Probes are pushed to `lever/corner-side-2-review-a` (`64f311ab3c6`): `geom-brep/tests/review_a_second_read.rs` (red on this head on purpose) and `sweep/tests/review_a_shafts.rs` (prints refusals, fails only on a wrong body).

**Two facts first, since they affect the author's runs beside me**
- **ε 1e-12 is no longer admitted on the merged tree.** Main raised the floor, and `.config/least-eps` is 1.37e-12. `CAD_TOLERANCE_EPS=1e-12` is rejected and the run decides at 1e-9; no test output I read said so. Any "1e-12" row run on this head was a 1e-9 row. It caught me too: I discarded those runs and repeated them at 1.37e-12.
- **PR 10814 is not in the frozen head.** `401da323c37` is no ancestor of `31e320a215`, nor of `30853b79e3`. `arc_end_rows.rs` and `ray_order.rs` are on main only, so that merge is still to come.

## Findings

**M4 (MAJOR) `edge_side` answers `Clear` on the wrong side for edges cut by two different planes from two walls that touch at the point, and `corner_holds` follows it.** `claim/edge.rs`, `by_wall`, `across: None`.
The side is read off the other ellipse's plane. A gap along the face's normal shows as distance off a leaning plane, so the plane's side is not the side along the face. `agrees` tests the lateral side at the known point only, with no band, and nothing checks it before that point.
- DEMONSTRATED by `cuts_of_two_walls_that_touch_at_*`, seed 0x51, effort 8, about 25,000 pairs over the three bands: wrong sides 17 at 1e-6, 45 at 1e-9, 75 at 1e-12 (bands given explicitly), of about 8,800 `Clear`s of that kind. 60 are conic pairs, 77 have a spline.
- None on one wall, none for two cuts by one plane, no wrong `Together`.
- Example: shafts of 0.2059 m and 0.7957 m on one ruling, cut at slopes (0.25, 0.5) and (0.2604, 0.5). The edges stand 0.5 mm apart one way, then 48 mm the other way at the known point.
- `a_corner_at_a_touching_shafts_rim`, same pair: `corner_holds` says `In` where the samples say outside, at 1e-6, 1e-9 and 1.37e-12. Its three sister corners refuse `Wall`.
- Two kinds: the known point stands within ε beside while past the band along the normal (this should be `Over`), or the edge ran 1e3 to 1e6 ε the other way first.
- It was there at `9081f867` for conics and I missed it: my first oracle used one face. The fix pass reads more pairs, splines among them, so more are exposed.
- No wrong body: about 30 wrong-side poses, six operations each, at 1e-6 and 1e-9, are right or refuse.

**M5 (MAJOR) Ordinary nested shafts, each cut at its own slope, built on both bases and refuse `SectorCornerUnread { why: Wall }` here, mostly in all six operations.**
DEMONSTRATED by `two_shafts_cut_at_two_slopes`, 60 poses, 360 operations, against `60511be65` and `30853b79e3`:
- 54 lost at 1e-6, 42 at 1e-9. At 1.37e-12 the 60-pose run timed out after 33 poses, with 24 lost by then.
- The poses below, run alone: all 48 operations refuse at 1e-6, and 42 at 1e-9 and at 1.37e-12 (the last pose builds there). Both bases build all 48 at every ε.
- As `r1 r2 gx1 gy1 gx2 gy2`: `.1 .2 .25 .25 .35 .25`; `.1 .5 .5 .25 .6 .25`; `.1 .8 .5 .25 .51 .25`; `.2 .8 .25 0 .35 0`; `.5 .3 -.25 .5 -.15 .5`; `.5 .3 .5 .5 .45 .5`; `.8 .3 -.25 0 -.24 0`; `.2 .5 0 1 .01 1`.
- 48 more poses, slopes 1e-6 to 1e-4 apart among them, at 1e-9 against `30853b79e3`: 66 of 276 operations lost, 54 as `Wall` and 12 as `Budget`.
- For M4's pair the `Wall` comes from `agrees`: planted out, its three refusing corners all answer, and all wrongly (1e-9). So `agrees` is right to refuse there, and what is missing is a reading. I infer the same for the other poses and did not trace each. Not bisected between the first pass and the fix pass.
- Suggested cure for both: read the lateral stand itself, past the band and one-sided over the stretch, as `in_one_plane` does; otherwise `Over`, or refuse. The author's `rims_part_as_they_slope` rows cover slopes across the touch only, not along it.

**N9 (MINOR) One order of one operation reports a broken invariant.** Shafts on opposite sides of a ruling, one gentle cut through both: `A ∪ B` refuses `ClassificationInvariant { "two edges touching along a line are read at other than their two ends" }`, while `B ∪ A` builds. `30853b79e3` builds both. 4 of 1,008 operations: at 1e-6 `.8 -.2 .003 0`, `.8 -.2 .005 0`, `.5 -.3 .003 0`; at 1e-9 `.8 -.2 .0005 0` (both shafts cut alike). Not traced.

**N10 (MINOR) `EdgeSide::Over`'s doc and the PR body still say "less than about 0.04"**, not the limit in your message.

**N11 (MINOR) The body is stale.** It says the branch conflicts with its base; it lists `corner-far-wide`, whose code is gone, and the two guards that rows now hold, as uncaught; it does not have M5; its checks are from before the merge.

**N12 (NOTE)** `EdgesUnread` has no row in `editor-core/tests/refusal_concision_chains.rs`. I did not check whether that roster must be complete.

## The claims

1. **Mostly held.** By reading, with rows run where named:
   - Mine: 1 (M3) is answered for one shaft but not for two (M4, M5). 3, 4, 5, 8, 10 and 12 are answered, and 6 has its rows. My corner oracle and the author's `corners_from_any_seat` pass, 16 rows.
   - By other means: 6, 9 and 20 hold. 13: the reason holds as far as claim 4 goes. 14: the new doc's reason holds (in a needle the segment stops short of where it can be read), but there are still two homes; see Style.
   - 21: not re-checked. 2, 7, 11 and 15 to 19: read in the diff only.
2. **Broken** by M4. `AllButSliver` held in the prism and cusp bodies, 0 wrong volumes. `least_lean` on two shafts cut by one plane gave no wrong side. Two splines about their point are among M4's pairs. The 5 cm ball's divider: read only.
3. **The seam: no wrong body, and your limit held.** Steepest lean at the common point where `Over` was followed by a side: 0.166 at 1e-6, 0.108 at 1e-9, 0.003 at 1e-12. For rims of 0.1 and 0.3 m in one plane: 0.008 at 1e-6, 0.0008 at 1e-9. The wrong corner of M4 is a `Clear`, not an `Over`.
4. **Not broken, and barely tested.** I tried a shaft along an elliptic loft's osculating circle (a third-order tie); the profile validator refuses that outline (`EllipsePairUnbuilt`), so no body was built. `unproved_bend` is as described, and the row is filed.
5. **Broken** by M5 and N9. The rest held:
   - Prisms and cusps, merged head against `30853b79e3`: nothing right became refused at 1e-9 (2,019 right on both) or 1.37e-12 (2,252). At 1e-6, against `60511be65`: 2,465 right on both, none refused; 2 operations are missing from the merged log and I did not chase them.
   - Against `60511be65`, 29 operations are lost at 1e-9 and 43 at the least ε. They are the base's: `30853b79e3` does not build them either. The body's "none lost" predates the merge.
   - No wrong volume anywhere. **Not run:** balls on cones and tori, lofts beside bricks, `Interval`.
6. **No disagreement in the poses I ported by hand from main.** 1,170 arc-end poses, the straight-edge table, abutting arcs, horns, the chain of ties (both refuse in band) and 12,696 straight-corner pairs: `edge_side` and `corner_holds` agree with main's answers. Not ported: the box and `Interval` poses, and splines by a touch, where main's rows want unread.
   The merge resolutions read as sound. The dropped rows on gaps between band-coincident vertices are covered by poses with starts 0.9ε apart.
   **`splitting`:** `rules.rs` is byte-identical to `30853b79e3`, so what the two dropped refusals caught is decided by the base's `FaceAcrossFromNeighbours` and `SideOfFaceUnproved`. By reading, nothing they refused passes here that the base refuses.
7. **No full second copy found, by reading only**, and not an exhaustive search. Nearest: `bound_run` and `holds_direction`.
8. **The mutants**, by reading unless said; I planted none of the eight again:
   - `corner-far-wide`: cannot matter; code gone. `walk-one-sided`: cannot matter, as in my first review.
   - `over-not-at-foot`, `beside-the-foot`: can matter. My two guard poses reached them, and the author has them as rows.
   - `fate-onebound-always`: can matter. It would take a corner with nothing in it for a whole turn. `tip_wraps`' own rows do not hold the call.
   - `divider-always`: can matter. Beside an undecided bound the divider says whether the face crosses at all. The unit row holds the function, not the call.
   - `slit-rest`: not settled. `ellipse-no-most`: speed only.

## Style (changed code only)

- `by_wall` is about 200 lines with six closures, and `sided`, `leant` and `across` each switch its meaning. The two-ellipse case is where M4 sits; a function of its own would show that nothing there reads the lateral stand.
- `agrees` compares with zero and no band, and its comment says "a nearer point tells", which is what fails in M4.
- `bound_run` and `holds_direction` each build a run for a bare direction, by different lengths. One helper taking the length would do.
