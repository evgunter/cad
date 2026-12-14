# Delta review brief: a kept crossing is placed with its reach (PR 9241), after the fix pass

**Read `docs/prompts/reviewer-style-lane.md` in full**, and `briefs/reviewer-common.md`. Both bind this review as they did the first.

You reviewed PR 9241 at the frozen head `7c3afa6da66`. Since then, a fix pass ran off the adjudicated union of both first reviews: `briefs/fix-a-kept-crossing-is-placed-with-its-reach.md` (`scalar/briefs` `3f659f854cd`), which carries the rulings and both reports verbatim. Every finding was taken. The pass also merged 9176's head, which carries 9147's final head.

**The delta's frozen head:** `2b60f270a450512ab44b7dc79f9c28ec99ff33f1`. Review the whole unit at this head, not only the delta, and read the delta against your first frozen head. The PR body is the author's account.

## Claims to falsify

1. **Every first-round finding is fixed as ruled.** For each of the fix list's 17 items, confirm it at this head with evidence (a row, a mutant, a reading), or say why not. Take your own findings first, then the other report's.
2. **No crossing read as the edge's own end carries a reach it does not have** (item 1).
   - Every `End` site hands on `None` (a solved end with no arc) or a bounded reach, and the reason is written at the site.
   - Each arm's arc covers both sides of the end: inward along the run, and outward by the band's reach past the end. Three arms can stand past it: `past_the_end` with reach Zero, `near_end`'s steep `BRACKET_SIDE` arm with `ROOT_ON` Zero, and the interval straddle. Build a crossing just past the end.
   - Find a shallow crossing, at sines down to 1e-5 and at ε 1e-12, where `Leg::place` or `landings` reads a side the model's crossing contradicts, or where the reach handed on is short of the arc the model's crossing can stand along. Use an exact oracle, not the body's prose.
   - The body gives a joined end (`OnSpan::Joined`) the carrier's length bound over its run as its reach, or the whole span where the end joins several roots. The arc is read by `Bracket::reach` alone, and `Bracket::length` stays zero. Find a reader that takes the end's enclosure through another door (for instance the solved-value door's `Encloses` length, merged since your first round) and so reads zero where the arc is not.
   - The body says two arms' arcs are pinned by no row (`BRACKET_SIDE` and the stretch). Check that each site says why, and whether the residue is scheduled.
3. **The in-band window's section side is read with its reach, through one door** (item 2).
   - The door topo reads a section with a reach through is one door, not a second spelling of `section_reaching`.
   - The sweep of readers after `meet` or `landings` that read a point through a closure or helper is complete. Find one the body's list misses.
4. **The circle leg's spread is a bound** (items 3 and 4).
   - No `unreachable!` stands on a decided outcome.
   - The image holds at the start's antipode. Find a candidate and true point whose arc exceeds the image.
   - The window's reach is an arc, or the chord is filed with evidence that no built reading produces a window it understates (item 5).
5. **Each refusal's class is true of its producer** (items 6 and 7).
   - `InBand` is returned only where a tighter tolerance cures it.
   - `CrossingUnread`'s text is true of every producer that reaches it. The three bounded producers go through the straddle and in-band class, or the body says why one cannot.
   - Test the measured count the body gives for the 40,000-span-end scan.
   - Item 7 is reported as a fallback. Judge whether the fallback is better than the item's letter, and if not, whether it is scheduled.
6. **Every guarantee is pinned where it is read** (item 8). Re-run your own mutants from the first round against the new rows, and any mutant from the body's table you doubt. A mutant that stays green is a finding.
7. **Style, prose, cost** (items 9 to 17).
   - One store and one site where the list asked for one.
   - Docs in the present tense, saying what is true.
   - The whole-turn read's measured cost (item 15) and the fast-set cost of the new rows.
   - CI on this head runs fmt, clippy and rustdoc; say if any step was skipped.

## Context the PR does not carry

- **Stacking.** 9176 (a leg's section side) has merged, and 9241 now targets main.
  - PR 9249 (a refused end's window holds the root it refuses) is on the same arm. It changes `Meeting::End` to carry the end's run, the parameter window its refusals read. Its review measured that run: it is the end's monotone piece, from the end inward to where f is decided past the band. It is at least (K−1)ε÷sine long (≥ 9 bands even at sine 1), and it bounds a crossing inside the span only, never the continuation's root past the end. A reach read off the run would therefore refuse every end meeting read against the band. That is why 9241's arc, not the run, is the reach.
  - 9241 carries its own arc for the end meeting, the reach. When 9249 lands, 9241 merges main and `Meeting::End` carries both, set at one site in each arm. That resolution is a later commit, outside this delta.
  - Review the arcs as built here. Check in particular that each arm's arc covers the crossing past the end as well as short of it (claim 2).
  - 9200 (the solved-value door) and 9203 (one foot on a carrier) have merged; the door takes the search's `Encloses`, and `Bracket::End`'s enclosure length is zero.
- **Known reds on main.** Hosted `gate ok` has been red on main's slow set at `offer_rows::every_withdrawn_tolerance_stays_withdrawn`, GREEN's open row. `bounds_census::every_sole_bracket_bound_door_is_in_the_roster` is red on main (GREEN `main-red-the-bounds-census-misses-sweeps-not-regulated-in-the-blend-battery`), as are three sweep rows at 1e-12 and two more slow rows, each with an open GREEN row. A red the body attributes to main is part of claim 1: check it at main.
- **`[ev]` 9181** (where a searched root stands at `f64`) is open. Do not read its comments dated after this brief's commit; its outcome does not bear on this unit's readers.

## Your label and isolation

- Your prompt names your label. Commit any rows to your existing rows branch `scalar/review-kept-crossing-<label>` and push.
- Until your report is delivered:
  - do not read the other label's rows branch;
  - do not read any PR comment on 9241 dated after this brief's commit;
  - do not read `analysis/` branches or `scalar/orchestrator`.
- If you glimpse any of them, say so.
- Report by `send_message` to the orchestrator session `session_013mPGJ2tTi93avT9LQ3X7aF`, in the first round's shape:
  - verdict on the ladder;
  - MAJOR / MINOR / NOTE, each DEMONSTRATED or BY-INSPECTION;
  - claims held or falsified;
  - a `## Style` section;
  - what you executed and what you did not.
- Name no model. Commits carry no Co-Authored-By trailer.
