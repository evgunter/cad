# Fix pass: PR 10551, no spent cap picks an answer

The review of `af7d1913e68` is in: **APPROVE-WITH-FIXES**, no MAJOR. In about 16,900 cases drawn to break it, old file beside new, nothing that built refuses now, and no image moves with either of its caps. The report is `reports/PR-10551.md` beside this file; its findings are cited as F1 to F8 and its style list as S1 to S8. Your hold on pushes is lifted. The rules of `implementer-common.md` stand, and so does `docs/prompts/ci-and-merging.md`: run what can tell you something.

Order: the fixes, then main merged in, then the checks, then the body. Answer each item as done, done otherwise (say how) or not done (say why).

## The code and its docs

1. **The row pins the round (F1).** Take the reviewer's ten lines from `scalar/review-no-cap-picks-an-answer-r1` (`e1f062ff307`): the least refined image has `CLOSED_FORM_CHAIN + IMAGE_DEGREE` control points.
2. **`KRAWCZYK_ROUNDS` (F3).** In `isolate_split` the spent rounds give `Isolated::Unsettled`, and the cell is halved. Its doc says what happens on each route.
3. **The touch rounds get a constant of their own (F4).** `pcurve_cache.rs:5117` stops on `SSI_HULL_WORK` and returns the hull it has reached. More work narrows that hull, so there it is a cap, while limb 2's use is construction. Split it as you split `REGULARITY_CELLS`: the same value, a name and a doc that say which it is, and the doc at `:5020` with it.
4. **Every doc that names one of the thirteen is read again (S1).** "Fixed Newton iteration cap … no cap" in `projection_policy.rs`, "this cap clears every m = 64 row … no cap" on `SSI_HULL_CUTS`, "(the cap)" in `subdivide`'s doc, and what else there is. After this no doc calls one of them a cap.
5. **`COVER_FLOOR` and `SSI_HULL_CUTS` give their reason in their own words (S6)**, a clause each. "As X is" sends the reader away.
6. **`build` (S3, S4).** The ending after the loop cannot run and names the wrong refusal. Shape the loop so that it is not there. `let mut chain = spans;` goes.
7. **Words (S5, S8).** `refine.rs:16`: "could certify". The module doc's sentence on breaks is two sentences, and cites `landing` as well.
8. **`crossing` and `landing` (S7).** They share the halving loop, its bound and the follow. One helper if that comes out shorter and as plain; otherwise leave them and say so.

## DESIGN and the row

9. **DESIGN's *Not yet* (F5, S2).** "Unit 6" comes out, since the link is enough. "No input is known at which one does" is more than the runs show: two `curve_meet` calls of `a_slanted_rod_and_a_coaxial_rod_are_cut_alike_in_either_order` move at half size, and no cap is named for them. Name it with your switch, over that one test: it is a bisection of the names, not another round of the suites. If it is one of the thirteen, the sentence stands and the row says so. If it is not, it gets what the others got. If an hour does not find it, the sentence says that one such place is known and not yet named.
10. **The row's entry for unit 6 names the six sites that F6 lists**, or the body stops saying that it names them all. Name them.
11. **Unit 3's line in the row (F2)** says "take the breaks whenever it lands on one". It says what is built: a span that misses where the path lands takes its break in that round.

## The body

12. **Under Deviations: the breaks are taken where a span misses, and PR 10010's body said "whenever the curve runs onto that edge" (F2).** Give the reason: neither lets a bound choose, and this one leaves alone the images that round the corner within their share. Ruled: it stands.
13. "Nothing that built refuses" is said of the inputs tried, yours and the reviewer's, with F7's margin: the new build needed one round more than the old in 2 of 2,220 cases at ε = 1e-12, 20 at most of 24, so a path that the old one cleared on its last round could refuse. Say also F8 (the speed bound of a few moved images rises, up to 1.5 times), and F3's correction of the claim about crowded breaks: the old images there had no break.

## Then

14. **Merge main.** PR 10241 (`Refusal::Capped`) may be in it by then. It meets you in `ssi/certify.rs`, in the row and in DESIGN's `[failure]`, whose *Not yet* says that the code has neither the refusal nor the factor: with 10241 in, it has both. Where a list conflicts (`.config/nextest.toml`, the row's units), keep what each side added, and compare with both parents.
15. **Checks, on the merged head:** clippy over the workspace and the two demos, the gates, the doc gate, the fast sets of `geom` and `geom-brep`, your new row at three ε, and `topo`'s fan rows. The suites at other ε and the slow rows need no second run unless item 3, 6 or 8 moves a bit, and it should not: compare the images of the slow rows that moved before with your recorder, or say why they cannot move.
16. Push, report to `@parent`, and hold. If main conflicts again after that, merge, see that it compiles, and report; no second list.
