# Review of PR 11236 (frozen head `1c0b37f1383`)

**Verdict: APPROVE-WITH-FIXES.** No MAJOR. The mechanism does what C3 now says, all six mutants do what the PR claims, and across 3 ε × 3 poses × 6 ops in both orders no pose built a wrong body. The fixes are an unfiled extra reading, a listing deviation the body doesn't report, and stale citations in the filed items.

## Findings
1. **MINOR, BY-INSPECTION, likely.** One more reading of a plane × cone pair inside the Boolean is not filed. `boolean/fan.rs:480-520` `plane_fan` reads the pair through `chord_join::cone_apex_plane_section` (`chord_join.rs:3299-3327`), at the cone face's own `section_reach` from a vertex, not from the held value. Neither the C3 *Not yet* note nor the chord item (only `bool_planar_chord_spec`/`section_case`) mentions it. It is a real apex vertex, so the virtual-apex harm does not reach it, but claim 3's "the only ones left" is false.
2. **MINOR, BY-INSPECTION, sure. A spec deviation the body does not report.** Only lines and the apex are cut by the cover. Closed conics are listed by ball placement (`plane_cone.rs:309-312`, `placement(.., region)`), and open-conic arcs over the cover's ball (`:356`, `arcs_over(region, band)`). The module doc (`plane_cone.rs:5-15`) says the pair is read over the faces' cover, yet "a loop clear of the region is not listed" holds only for the ball. No wrong answer (main listed over a larger ball), but the body's "read across the `Reach` it is handed" overclaims.
3. **MINOR, BY-INSPECTION, sure.** Filed items carry stale facts: the chord item names `cover::cone_face_reach` as `section_reach`'s source (retired here; `chord_join.rs:1380` calls `cone_region_reach`); line cites moved: chord 3191/1907/1279 → 3717/2144/1337; sectors 351/394 → 393/446; `section_cert` 883 → 909; `cones.rs` 326/823 → 289/757.
4. **NOTE, DEMONSTRATED, sure.** The mutant table holds at all three ε, with two notes: at 1.37e-12 `region-ball-again` also turns `a_box_face_through_a_virtual_apex…` red (the PR says green, measured at the default ε only); at 1e-6 that row stands down.
5. **NOTE, DEMONSTRATED, sure.** The pad, the listing and the cut are pinned only by the glue unit row. Mutants 2, 3 and 4 leave the moved-within-ε row green at every ε, as the PR says. No Boolean row pins them end to end.
6. **NOTE, not settled.** The sweep slow-set compare: at 17:06Z 52128548980 (head) in progress, 52128551604 (main) pending.

## Claim by claim
1. (a) held at all three ε; red under `holds-ignores-cover` and `span-not-narrowed`. (b) held; `every-pair-own-region` reds the cylinder row at all ε. (c) held: `no-band-pad` window [0.55, 1.3] reds the glue row; `operands-only` reds the countersink row (`ApexStandOff`), glue green. (d) not settled for the sweep slow set; held on every probe pose (main `fe8e4a8627` gave identical outcomes at least and default).
2. Q1 confirmed: mutant 6 escalates at `RulingRead::Cut` (margins −1.0e-8 default, −1.0e-5 at 1e-6, −1.37e-11 least); design question, correctly left to the other-arms item. Q2: countersink green at all ε; nothing schedules the bracket gap.
3. Held except finding 1. The domain is built and read as C3 says; each support/nearest/farthest query on `Within(Meet)` reads the per-query min and max, so the pad is sound at grazing angles. Table keyed by surface pair; second reading gone; `cone_face_reach` callers accounted for.
4. Held, no wrong body: item's three families at three poses (axes, oblique, moved-oblique) built right in both orders at all three ε; near rim within ε vacuous (frustum refuses to build below 10ε; 100ε differences refuse typed; least ε 100ε/1000ε refuse tier 3 as main); a cone face reaching its apex with the box ±ε/2 off refuses by name (`ApexStandOff`, `SiteFootBend`); two faces on one carrier (groove, pointer-equal slots) builds right near rim 3e-5..1e-2, refuses `ApexStandOff` with the near face reaching the apex, as main; countersink green.
5. Partly held (findings 1, 3). 6. Mutants held (finding 4); slow-set compare not settled.

## Spec deviations the body does not report
Loops and open-conic arcs listed over the cover's ball, not the cover (finding 2); `fan.rs` reads the pair at another reach (finding 1).

## Style (Q1–Q8; most important S1, S8, S3)
S1 sure: `topo/src/cover.rs:335-372` `covers_meet` is a third spelling of "a refusal is the meet's identity"; its doc says `meet_within` reads its ball but it does not call it; `meet_within`'s "the one construction" now false. S2 likely: `pair_domains` rebuilds the operands' meet beside `a.boxes().region(b.boxes(), band)` at `glue.rs:649`. S3 sure: `Held`'s `region` and `domain` kept equal by convention; `PlaneConePose` likewise. S4 sure: `section_table.rs:135-157` `match match`. S5 likely: `glue.rs:671` `BTreeMap<_, Option<Cover>>` collapses two Nones. S6 likely: `held_off_the_value` name describes the retired mechanism. S7 likely: the glue row checks the generators' ends inside the window, not that they reach its ends. S8 sure: `plane_cone.rs` module doc (finding 2). S9 likely: open question 2's measurements have no register or item. S10 likely: `geom/src/cover/tests.rs` `Cover::within` row misses `meridian_range`, `feet`, nearest from a `Site::Line`. S11 unsure: domain gated twice (`reads_its_own_region`, `traced_in_r3`). S12 sure: duplicate comment in `holds` and `span_in`.

## Rubric
Idiom/structure 4; test quality 4; doc honesty 3.

## Executed
Runs 52133285970 (head default 24/24), 52135357612 (head 1e-6 24/24), 52137276637 (head least 23/24, the red is finding 4's check), 52140212404 (head default 3/3), 52139094503 (main least 6/6 identical), 52141270712 (main default 2/2 identical). About 1 h 30 min.
