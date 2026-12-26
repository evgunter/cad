# Review of PR 11677 at 9bfb2063537 (merge base e3c2872b303)

**Verdict: APPROVE-WITH-FIXES.** I found no wrong answer. Claims 3, 4 and 6 stand. Claim 1 is false for a place found by a search. The code already behaved that way on main, but this PR's title and docs now state it as the rule. MAJOR 1 needs a decision before merge: change the rule, or narrow the text and file a row. The hosted probe job had not finished when I last looked.

## MAJOR

**1. A refusal under a solved place's `Reach` can be final when a smaller box decides it. DEMONSTRATED, sure (at `geom`'s and `geom-core`'s public doors; not run through topo).**
- **Where:** `TwoEnds::reaching` (`predicate.rs` ~1505-1545) and `Allowance::no_smaller_bound_decides` (~1368). Both put the reach back and ask whether the reading alone lies in the band.
- **Why it fails:** that is sound only if a smaller box's reading lies inside this one. A searched place is one candidate for the whole box, drawn from the middle of the box (`one_foot.rs` `mid`, `bisected`). A smaller box draws another candidate, up to a reach away.
- **Case:** a point 9 to 10.6 ε past a feature, projected on a line, ε = 1e-9, K = 10. It goes through `one_foot::search`, `admit`, then `decide_reaching_signed`.

| Box (ε past the feature) | Drawn at | Reach | Sign |
|---|---|---|---|
| [9, 10.6] | 9.8 ε | 1.86 ε | refused, FINAL |
| [10.4, 10.6] | 10.5 ε | 0.23 ε | `Positive` |

- On the negative side, the claim through `decide_bound(either_way(..))` does the same: FINAL, then `Fails`. ε = 1e-6 gives the same results.
- **Cost:** no wrong certificate. A drive would report the whole leaf as a true sliver and never certify its decidable part. In my cases the box also held members that really are in the band. I did not find one where every member is decidable.
- **What it contradicts:**
  - ERROR-DESIGN E6 (l.246): refused as a sliver "only where no smaller leaf could decide its question".
  - The PR title and body: "the one bound that can, a solved place's reach".
  - `reaching`'s doc: "no smaller reach then puts both in one answer". That is true of the reach but silent on the candidate.
- **Not new:** main's `reading_alone` is the same rule (read, not run on main). The PR's own row shrinks the reach and the reading, and never redraws the place.
- **Sites that use it (by reading):** `region.rs:1462,1467`, `replace_face.rs:4990`, `edge_join.rs:1321,1968`, `pair_section.rs:5152,5467`, `on_surface.rs:204`. I did not check which of these take a searched place over a wide box.

## MINOR

**2. `decide_bound` now takes any margin, but only two kinds read a claim correctly. DEMONSTRATED, sure.**
- Its doc says that it holds where no member is more than `zero` past the bound. Only `EndTerm::Less` and `EndTerm::Reach` use `Against::alike`.
- These claims are refused at `Interval` though every member keeps them:
  - `at_least(0)` and `at_least(3ε)`; `at_least(0)` is refused at `f64` too
  - `at_most(1)`
  - `between(0,1)` and `between(3ε,2Kε)`
  - `levered_between` of 1 with arms 0 to 1
  - `upper_bound` of 1 and `lower_bound` of 0
- `of([0,1])`, `less_between` and `either_way` hold, as they should.
- The cause is equality of signs in `TwoEnds::bare` (~1452) and `scaled` (~1570), and a single accepted sign in `UpperBound` (~1720) and `held.rs` `floor_read`. On main the parameter type kept these margins out.
- No caller today, and the error is only an over-refusal.

**3. Docs that this change made false. BY-INSPECTION, sure.**
- `k_stats.rs:24` says every door delegates to `classify_as`. `:651` calls `classify_quoting` the one body and names `classify_bound` as going through it. `decide`'s doc (~2422) says the sign is read only there. `classify_bound` now goes through `classify_saying`.
- `decide_bound`'s doc says "Where `decide` would answer, the sign is `decide`'s". Below it, the new paragraph says that the verdict is `Zero` wherever the claim holds.
- `held.rs` ~81 says that `Margin::less` "also knows when its refusal is final". It never is now.
- ERROR-DESIGN E6 still names "a pad" among the bounds that may be final. A pad is a bare `less` now.
- `replace_face.rs` ~4960: "With no reach it is `gap_within_eps_along`'s reading", but that function calls this one.

## NOTE

**4. The reach put back can round over a band edge. DEMONSTRATED, sure; the same on main.** The doc says "a sum that reaches one rounds to it or past it", which ignores that the first sum was already rounded.
- **`Interval`, `Dual` and `Sym`:** wrong finals occur only for `less_reach_in` and `plus_reach_in`, in the examples about one ulp from an edge. Reading −9.999…e-9 with room 9e-9 is final under a reach of 1.9e-10, and holds under a reach of 0.
- **`f64`:** `either_way` and `within` do it up to 1e-7 ε inside the edge at ε = 1e-9 under reaches of 1 m and 100 m. By reading, the drive uses boxes only.

**5. A stored `verdict_summary` from before this PR, compared with one after, shows a false `Positive` to `Zero` shift for every claim that holds. BY-INSPECTION, likely.** `vdiff.rs` ~798 and ~891 count signs. The body does not mention it.

**6. The open-end leg's verdict for "on the leg" goes from `Positive` to `Negative` (`region.rs:1462`). BY-INSPECTION, sure.** The body does not say this outright.

**7. Finality of `plus_reach` is held by one lib row, at `Sym`. DEMONSTRATED, sure.** Making it never final reddens only `the_rule_reads_the_doors_enclosure_at_sym`.

## The seven claims

1. **Finality:** falsified by MAJOR 1, and by an ulp in NOTE 4. With the place held fixed, `less`, `less_reach`, `plus_reach`, floored, `either_way` and `within` gave no wrong final at `Interval`, `Dual` and `Sym` (two seeds, two ε, sign and claim).
2. **Nothing lost:** the body's table of `Margin::less` callers is whole by grep: `settle.rs`, `pair_section.rs:243`, `on_carrier.rs:450`, `interior_cuts.rs:717`. I found no generic or helper route. The only finality lost under a reach was within about 2e-15 of the reach (or of ε, if larger) from an edge.
3. **The claim's answers:** about 595,000 reads per run and ε against the rule written out, at `f64`, `Interval` and `Dual`, mirrored, with NaN, infinite and absent reaches: 0 wrong. By reading, `gap ≤ ε` and `s ≥ end` turn where they did.
4. **No reach at `within_eps_along`:** nothing lost, by reading. For a gap ≥ 0 the margin never enters the positive sliver, so answer and record agree. `gaps_apart` (~4874) still asks the same question through `decided`.
5. **Readers of the record (by reading):**
   - Drive's comparison (`classify_replay`, `vdiff.rs`): compares signs, so a box and its members now agree.
   - Vector key: moves, with its golden. The certifying key stands, because assertion rows are dropped from it.
   - Clearance's two bars: read `Kept`, not the sign.
   - Assertion bound: one predicate now mixes answers (`≥`, `≤`) with signs (`=`).
   - K report, k-lint, margin watch, re-valuation: read the classifier's own sign, so unchanged.
   - Tests that match on a verdict: I found none that needs a claim's `Positive`.
6. **One sample per decision:** 1.35 million decisions per ε at `Probe`, over 12 margin kinds for sign and claim and 3 for the far edge. No answer stood beside an undecided sample, nor the reverse.
7. **The rows can fail:** all nine of my mutants went red. Eight are red in the lib suite:
   - a claim answered from its better end
   - `plus_reach` as a bare bound
   - `less_reach` as a bare bound
   - `alike` pairing the wrong signs
   - finality read off the moved ends
   - an unfloored distance
   - a claim with no reach read as a sign
   - a failing claim logged `Zero`

   The ninth skips `settle_as_one`. It passes the whole lib suite and is caught only by `sym_contradiction_instrument_rows::a_margin_holds_whether_the_decision_it_was_compared_in_was_answered`. So the removed `answered` row is still covered in general, but I saw no row for a claim over a reach specifically. The row that now compares answers loses nothing I could find, since the new record row pins the signs.

## Style

Questions exercised: Q1, Q2, Q4, Q5, Q7. The first two matter most.

- **Q7, a call site does not show that its refusal can never be final. `predicate.rs:2019`; likely.** `Margin::less` sits beside `less_reach`, and the difference that matters to a drive is only in the doc. The PR removed the one comment that said it at a site (`interior_cuts.rs:717`, "a smaller box may move either way"). The class is a finality rule carried by prose: `less_reach_in` also takes a bare `f64` room whose steadiness nothing checks.
- **Q4, prose that names the funnel is written in several places and drifts together. `k_stats.rs:24, 651, 2422`; sure.** Three passages describe one route and all three went stale here. There are now three nested bodies (`classify_quoting`, `classify_as`, `classify_saying`), and no one place says which door uses which.
- **Q2, one question still has two spellings. `replace_face.rs` ~4874 and ~4969; likely.** `gaps_apart` reads "within ε" through `decided`, and `within_eps_along` through the claim. A reader must work out that they agree.
- **Q1, the doors. Likely.** `decide_past`, `decide_miss` and `decide_positive` each give an answer the others do not. `decide_bound_flagged` differs from `decide_bound` only by its ledger row, and takes a bare value where the other takes a margin, so the pair does not read as one door.
- **Q5, two types named `Kept`. `replace_face.rs` ~4991; likely.** `k_stats::Kept` and `ladder::Kept` meet in one file, so the new code spells out `geom_core::k_stats::Kept::Holds`. The two mean different things.
- **Q4, who cites the removed doors. Sure.** Only closed tracker rows still name `less_unsettled`, as history.

## What I ran, and what I only read

- **Ran:** the `geom-core` hunt (200,000 tries, seeds 1 and 2, ε 1e-9 and 1e-6), the `geom` searched-place probe, and the nine mutants.
  - All nine ran on the lib suite (baseline 1214 passed).
  - Three of them (`plus_reach` bare, a claim with no reach read as a sign, `settle_as_one` skipped) also ran on a 17-filter subset of `tests/all`. Its baseline had one failure, `flagged_census::every_shipped_site_cites_a_ledger_row_that_exists`. I put that down to my mutant edits and did not check it on the clean head.
  - The full `tests/all` did not finish in my 200 s limit.
- **Only read:** everything in topo, geom-brep, editor-core and sweep, and main's behaviour.
- **Hosted run 51983943119:** its probe job (geom-core, topo, editor-core, sweep) was still in progress. Check it before merging.
- **Pushed:** `review/margin-doors` (ffe3d22ea04), with two probes: `crates/geom-core/examples/rv_margin_doors.rs` and `crates/geom/examples/rv_a_searched_place_moves_with_its_box.rs`. I removed the mutant worktree and its target directory.
