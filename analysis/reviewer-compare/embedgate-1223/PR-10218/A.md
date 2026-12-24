Review report, PR 10218

**Verdict: APPROVE-WITH-FIXES.** No claim falsified on correctness; no false `Embedded` in 20 probe bodies. The fixes are rows and prose.

Head 4748971355 checked out; diff taken as instructed. Run on a tree carrying my probes and env-switched mutants (off by default).

## Claims
1. **Held (run).** Tie content right for arms 0.3/0.7, reversed edge, record order flipped, an end 0.14 mm from the touch, and two coplanar rims: outside each other parting 3 (1+2) toward the second, inside parting 1 the other way, arms = chord to the nearer end. A spline cannot reach the path: `cuttable` admits lines and circles only (inspection).
2. **Held, but the kind is pinned nowhere** (MINOR 1). Third order cannot arise between lines and circles.
3. **Held.** Gap subtracts (`decide_across`: Positive only if sagitta − gap clears); `tie_parts` reads no gap (inspection); mutant red. Not verified: the question's own accounting for the two faces' different cut points.
4. **Held (run).** Oracle by hand geometry. Face in the wall's tangent plane: `Crosses`. Face in the top plane: `Crosses`. Tilted into the drum 1e-3, 1e-7, 3e-10: `Crosses`. Tilted out 3e-10 (within ε along the ruling): `Crosses`; out 1e-7, 1e-3: `Embedded` (valid). Second drum beside (walls touch along a ruling): `Crosses`. Second drum's cap on the top face: `Refused(Sliver)`. Line 5.5e-9 or more inside or outside: no tie.
5. **Held (inspection + rows).** `read_meeting` has one caller, `meeting_of`, from the edge–edge arm. `leaving`'s rewrite reads the same `stored.deriv`. Existing crossing rows green.
6. **Held for rigid and mirror.** The ninth mutant is green here too and I agree it is equivalent: `sides` is unread for a meeting tie (a mutant leaving sides unmated is also green). No scale door carries facts (grep); not exercised.
7. Mutants below.
8. Findings below.

**Fast set, default ε:** 12 of 5,938 red; the same 12 names each red on ac6cd8c0a6 (run there).

**Mutants (run; 8 new rows + `every_kind` + `census::ties`):** gap not counted → undecided row red. Ties not handed to the question → 5 red. Piece's other end → 5 red. Mirror: parting turned, sides not swapped → move row red. Proper motion leaving `parting_dir` unturned → move row red. Survivors: MINOR 1, 2.

## Findings
- **MINOR 1** (sure, run). `crates/topo/src/census/ties.rs:383`: changing the refusal to `EdgeMeetingUnread` turns nothing red. The removed row was the last to name `EdgeMeetingTangent`; grep over `crates/` finds no assertion. `record_ties.rs:3753-3768` asserts only "no tie, something unread". My probe of its cases: only the gap case reaches `EdgeMeetingTangent`; the others refuse in the census as `EdgeMeetingUnread` or `EdgeMeetingNotOne`.
- **MINOR 2** (sure, run). `rest_facts.rs:293-295`: under a mirror, swapping edges and sides but not `from_start` turns nothing red. That attaches each way's tie to the other way's pieces. The fixture is centred, and a verdict cannot see it (see Style 7).
- **MINOR 3** (sure, run). No row holds two arcs, though the body says the census's 15 include them. Coplanar rims tie correctly; the valid outside pair is then `Refused(Uncertified, Departure)` in 0.4 s. I did not find whether a tracker row covers that refusal for two arcs (unsure).
- **MINOR 4** (sure, inspection). Body: "the three slow ones"; `.config/nextest.toml:1916-1921, 2470` adds four.
- **MINOR 5** (likely, inspection). Prose left on the old premise. `crates/topo/README.md` "Whose tangency is it?": "Tier 3 decided that they part… If tier 3 has no such fact, it refuses". `injective.rs:19388` (`ties_between`), `:23640` (`facts_of_end`), `:23706-23712` (`held_to_facts`) all say "tier 3 kept". The last quotes two DESIGN sentences that DESIGN.md does not contain (pre-existing).
- **NOTE** (unsure). The README edit replaces "A tangent meeting of a curved edge refuses" and makes tier 3′ the source of a second-order fact the question holds to. The body does not say whether that changes a ratified decision. It reads consistent with `[topology.tiers]` ("one order down where they are tangent"); I did not establish whether the replaced sentence was ever ratified.
- **NOTE** (sure, run). A line 5e-10 inside the rim (truly crossing it twice, 6e-5 apart) ties as one tangent meeting and reads `Embedded`. Within the band's zero, so I take it as a touch; flagging it.
- **NOTE** (sure, run). Cost. A valid wedge whose face rises 1e-7 over the drum's top gave no answer in 6.5 min (debug, gate budgets; I stopped it). Tangent-plane faces take 31–47 s to `Crosses`.
- **NOTE** (likely, inspection). `tied_vertex.rs:177` passes `horn: None` always. Where one face holds both edges the two pieces are that face's corner, which `rest_facts.rs:90-95` says carries a horn. Only tier 3′'s link refusal (open row `tier-three-primes-link…`) keeps that from the question; no *Not yet* beside the rule.

## Ratings
- **Idiom and structure: 3.** Small diff, `MeetingPart` makes an unread tangency unrepresentable; but `TiedVertex` is stretched and a walk convention re-spelled.
- **Test quality: 3.** Content and piece rows are sharp (5 mutants die); kind unpinned, mirror `from_start` unguarded, no two-arc row.
- **Honesty of docs and comments: 4.** Body's mutant table and ninth-mutant claim reproduce; one count wrong, some prose stale.

## Style
Exercised Q1–Q8. Most important: 1, 7, 4.

1. **(Q7/Q1, likely)** `rest_facts.rs:93-95, 603-606`: `TiedVertex` reused for a point that is no vertex. `sides` is inert, `horn` always `None`, and `from_start` means "along the parameter", not "at the edge's start", reconciled by comment. Class: a type given a second role by prose; look at `injective::Tie::ends` too.
2. **(Q1, sure)** `tied_vertex.rs:104-130`: `leaving_from` re-spells the walk convention `EdgeCurve::walk_tangents` / `walk_departure_deriv2` own (`geom-brep/src/certify.rs:4181-4197`), which `leaving` called before.
3. **(Q1, sure)** `injective.rs:1605`: test-only `Boundary::tied_ends()` beside the field `Rim::tied_ends` (`:796`), a different concept. It returns an unnamed `(f64, f64, f64)` with `NaN` as a sentinel and the ray's `x` alone.
4. **(Q3, sure)** `clearance.rs:7254-7255`: `turned` can never be true for a tangent meeting, since tier 3′ refuses a meeting on a span-tied edge. `along != turned` is exercised one way only.
5. **(Q5, sure)** `tied_vertex.rs:1-57`: the module header is tier 3's; tier 3′'s `read_meeting` is in none of "What is read / refuses / is not read".
6. **(Q2, unsure)** `injective.rs:1489-1495`: "under a name that is no vertex of the body's" is enforced by nothing; `extend` would replace silently.
7. **(Q3, sure)** `record_ties.rs:3950-3988` and the other verdict rows: a meeting's two ties share one parting and differ only in ray and arm, and `tie_parts` reads neither ray nor way. An `Embedded` assertion cannot tell which way's tie sits on which piece. Class: verdict-only rows over ties; the content rows are unmirrored.
8. **(Q1, unsure)** `tied_vertex.rs:165-169`: the gap is recomputed from the carriers though the census's `PointMeeting` already carries the meeting's point and margin.
9. **(Q2, likely)** `tied_vertex.rs:147-149`: "no lune" rests on `edges_meet` finding one point, which holds because cut carriers are lines and circles. That dependence is unstated and breaks if `cuttable` widens.
10. **(Q6, likely)** The two disclosed deviations (gap counted; first witness no longer `Crosses`) are improvements. The closed-rim and two-plane gaps are filed.

## Not checked
Sweep, step-import, editor-core; the edited sweep row; the 15-test table; slow sets; ε 1e-6 and 1e-12; `Interval` beyond the PR's own row; circles in two planes; clippy, fmt, run-gates; the question's ε accounting noted under claim 3.
