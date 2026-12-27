# Review of PR 11849 at 931f935483b

**Verdict: APPROVE-WITH-FIXES.** The new bound held. Every member missed at head comes from one of two doors that main also has and that the diff does not touch. The PR's headline ("covers every member of its box") and the closed P0 row claim more than is true. I took the known `half_of`/seam hole as given and do not count it.

**Reach, which corrects the setting.** `Link::lowest_on` is called outside tests from one place, `measure.rs` `link_reads`, and only through an EDGE link. When a vertex and an edge are measured, the edge reads the vertex, in either seat. So vertex-link `lowest_on` (F1 and the known hole) is public API that no gap reads today.

## MAJOR

**F1. `twin` joins two roots that are far apart when the segment is exact and the body is boxed.** DEMONSTRATED, sure. Not in the diff; by reading, main has it too.
- `point` (link.rs:4465) asks only whether the segment's six coordinates are points. `joined` then treats an in-band reading as joined, although its own comment says an enclosure "joins nothing".
- With a boxed body, the discriminant's low end reaches 0. The two roots' distance is then undecided, so `twin` (4711) is true, and only `-b/(2a)` is read. Nothing goes into `lost`.
- **Pose:** a right-notched block. The link is at (0, 0, s) with s in [0, 5.778e-3]. The top is z = s, the walls are x = 0 and y = 0, and the notch is x, y > 0. The exact segment runs from (-0.295, -0.129, -0.297) to (-0.144, -0.011, -0.518).
- **Reading:** head gives [-0.302778, -0.297]. The member at s = 5.778e-3 is -0.313214, so the miss is 1.04e-2, about twice the box.
- 8 of 20,000 random segments miss this way. All 8 are cured by making `point` false wherever the scalar encloses. Curing it this way costs width: the p99 gap under the members goes from about 5.6 to 50–130 box widths. That sample was chosen for head's narrow answers, so it overstates the cost.
- This is claim 5's "second way to miss", and it is not bounded by the band. The same `point` feeds `meets`/`apart`, `at_distance` and the derivative's `start`/`end`. I did not demonstrate a miss through those.
- **Needed:** fix it, or file a row and narrow the title and the body's "roots that the band joins are as on main", which does not say that a member can be missed.

## MINOR

**F2. `Link::wedge` drops a plane it should keep over a boxed body.** DEMONSTRATED, sure. Pre-existing, outside the diff; it needs its own row.
- At link.rs:4996 a side read `None` with `ahead` negative gives `Some(false)`. The doc's reason, that an in-band reading means "within the band of the ray's line", is false for an enclosure. In an obtuse wedge the point can still be over the wedge.
- `Link::offset` then misses at both ends, for example [0.5245, 0.5498] against a member at 0.2142.
- It missed 15 of 55,905 vertex-type cones (another seed: 16 of 55,839) and **34 of 47,318 edge links**, the kind a gap reads.
- With that arm giving `None` when the side is undecided, the counts were 0 of 56,244, 0 of 56,237 and 0 of 47,553.
- `lowest_on` inherits it: one box's high end is 5.3e-4 below a member, which I confirmed with an independent distance oracle.
- It needs large boxes or nearly straight wedges, by my argument. I built no document that reaches it.

**F3. The outside proof leaves out a step.** BY-INSPECTION, sure of the gap; I think the bound survives.
- The text goes "from a plane to the ray, from a ray to the apex". A walk that starts at a ray's lost nearest point can go the other way, into the wedge's plane. That plane's read nearest point may lie off the wedge, so it bounds nothing, and its `bend` is not counted.
- The repair is to pick the direction. A line meets the convex region over the wedge in one interval, so one way from the ray never enters the plane. At the apex, stay on the apex's square.
- The proof should say both.

**F4. The fence's doc is stale, and its needles miss the new reads.** BY-INSPECTION, sure.
- link.rs:7962 still says structure is read "only at fourteen named call sites", "four in `Link::lowest_on`". The diff adds nine more sites.
- `past_lost_roots` branches on `structure_positive` of `least`, `-least` and `floor`, which are signs. `passed_over` and the tie's `run` use it too. `structure_positive(` is not among the needles, so the row that says it holds structure reads cannot see them.

**F5. No row in the PR holds the `drop` of a tie that involves a ray.** Likely; I did not run the author's rows against this mutant.
- The body says that every miss its search found is on the square block, which is plane against plane.
- Zeroing `drop` for ray ties alone has a geometric witness in my search: a right-notch vertex with the body boxed, missing by 3.8e-3 (answer low end -0.40928, member -0.41312). The full pose is the `rv=1024 notch1-1.57` line of `h11.txt`.
- Pin it, or say in the body that this term is unwitnessed.

## NOTE

- **N1.** The derivative loses its bound slightly more often than the body's table suggests. On my aimed poses 5,400 of 9,235 are unbounded, against 5,264 with nothing counted as lost. The body claims this only for its own table. (sure)
- **N2.** `no_member_is_outside_the_least_about_a_lost_tie` skips refusals with `continue` and counts none, so it would pass if every pose refused. (likely)
- **N3.** `bend` still has no geometric witness. I added chords square to a ray, at one to a few box widths from it, on turned cones, with exact ends or a boxed body. Nothing missed with the term removed. (sure of the runs)

## Claims, one by one

1. **Inside bound:** holds. Only the wedge active on each side of a kink matters, and that pair's root is read or counted. For pieces that share a foot, the square's derivative agrees, so excluding `lies_in` pairs and seams costs nothing. `drop` is a product of enclosures, so its high end covers every member.
2. **Outside bound:** holds once F3's step is added.
3. **What is left out:** apart from the known hole I found no sibling pair of rules.
   - Seam to plane always lands on a counted piece.
   - `counted(None)` is safe. If every real ray has an opposite half, a point nearest the apex is square to that line, so the line covers it.
   - `outward × ray` is right for closed sectors, folded rays and wide sectors, because it is used wedge by wedge.
4. **`placeless`:** holds. `[0,0]/[x∋0]` is the whole line at `Interval`, so a zero numerator does not hide the other root. At `Sym` I only read it: the read door declines a reciprocal that holds zero.
5. **What the band joins:** false, F1.
6. **Derivative:** 0 bad among bounded answers on 18,471 readings. Taking out the pieces' tangents gives 13 bad.
7. **No question, `f64` unchanged:** by reading only. `boxed` is false at points, so `lost` is empty and `least` is returned.
8. **The `bend` mutant:** N3.

**The known hole:** I could not aim a pose that misses by it. At the complement of a right notch, ties of the dropped edge, the cure moved the answer in 784 of 32,766 readings and none missed without it. Two aimed runs of 20,000 (ray against ray in the bisector plane) also missed none, and main's reading covered those too. No gap reaches it.

## Search and mutants

Cones: pyramids of 3 to 6 faces, a dart, knives, and notches with 1 to 3 seams, plus complements, turned at random. Segments: along pairs of planes, along rays, over ties. Ends and body boxed one at a time or together. All at `Interval`. Members at corners and at random, then coordinate descent. The counts below are readings that had a lost root and were not already wide.

| run | result |
|---|---|
| head, four full runs plus two at edge links | 0 of 45,952 miss |
| head, two longer runs cut off by their time limit | 1 miss seen, an F1-type pose (6.5e-7), no totals |
| gap under the members' least, in widths of the widest coordinate | p50 0.7, p90 3.8 (poses over 6 were skipped) |

| taken out | members missed |
|---|---|
| every lost root | 11 of 23,846, and 4 of 4,521 at edge links |
| every tie's `drop` | the same 11 and 4 |
| the greatest `top` | the same 11 and 4 |
| the pieces' tangents | 13 bad derivatives |
| `bend` | none |
| mine: `drop` of ray ties only | 1, by 3.8e-3 |
| mine: the second root's sign swapped | none seen |

I did not run as mutants the three rules that only save width (passed over, seams, planes apart).

## Style

Exercised: Q1, Q2, Q3, Q4, Q5, Q7, Q8. The first two matter most.

- **S1 (Q7, Q8), sure.** `lowest_on` is about 500 lines with some twenty closures. Gathering the lost places needs only the pieces' coefficients, `seams`, `half_of` and `wedge_sides`. It wants a home of its own, which is also where the known hole's pair of rules would have sat side by side.
- **S2 (Q7, Q5), likely.** `wedge_sides`, `passed_over`, `other_half`, `counted(None)` and the ray ties serve vertex links, which no gap reads. At an edge link the only tie inside is plane against plane. Much of the proof's weight and all of the known hole are for an unused reach, and neither the doc nor the body says so.
- **S3 (Q2), sure.** `past_lost_roots` has about 60 lines of doc for about 65 of code. The body tells the proof again in other words, and each rule is explained a third time at its line. F3's gap is in both tellings.
- **S4 (Q1), likely.** `Round::lowest_on` meets the same loss by reading the whole segment. The body says why the two differ, but `Round`'s doc does not point here. A reader finds two answers to one problem.
- **S5 (Q2, Q7), sure.** Which rays are dropped is spread over `seams`, `half_of`, `other_half` and `counted`, each relying on another to keep the place. That is an invariant held by convention, and one value per line with its halves would hold it. F1 is the same class: `point` is a fact about all inputs, computed from some.
- **S6 (Q4), sure.** The closed row's text and the test header explain misses only by lost roots. F1 and F2 make "covers every member" untrue as written.

## Ran, and only read

- **Ran:** a probe crate against this head with switches patched into `link.rs`. The worktree is restored; the patch, sources and logs are in `/home/user/rv-11849-probes` (`instrument.patch`, `probe/`, `*.txt`). `work.py lint` is ok.
- **Not run:** the author's rows, topo's or editor-core's test binaries, `Sym<Interval>`, the document, the timings and the hosted runs. The build lock was contended for most of the session.
- Nothing pushed and nothing posted on GitHub.

# Decisions of the orchestrator (2026-12-27 11:45Z)

The review's correction of the setting decides the rest: only an EDGE's link is asked `lowest_on`, and an edge's link has two planes and one line. Rays, seams, other halves, the known hole and F1's pose are all of a vertex's link, which no gap reads. So this PR lands small, and what serves only the vertex's link is not polished here.

- **Reach, first, and cheap.** Confirm it by a run and not by reading: a panic in `lowest_on` at a vertex's link, over editor-core's gap rows. Say it in the doc, the body and the title.
- **F1**: taken. `point` is asked of the link's own numbers too. Measure on EDGE links and on the 432 readings. If ordinary edge poses lose width, F1 is not cured here: it goes into the row below with the pose, and the text says so. `work/censusread/links-joins-ties-an-in-band-reading-at-a-point-scalar-and-not-over-a-box.md` is about the same line: read it first.
- **F2**: a row of its own, P0 until a run or a bound says otherwise. It is the unit straight after this one: the one-arm cure, rows at an edge's link for `offset` and for a gap, and a document if one can be found in an hour. My own read, no reviewer.
- **F3, F4, F5, N2, S6, S4**: taken, as you propose. The proof stands once, in the doc; the body gives its idea in five lines and points there.
- **S1, S3 (beyond the above), S5 and the known hole: not here.** They go into one new row, P1, M: `lowest_on` is asked of an edge's link alone, so it becomes a door that only an edge's link has, and everything for rays and seams goes. Its first step is to look in open rows and branches for a reader that will ask a vertex's link. If there is one, the row says who, and S5's form (one value a line, with its halves) is the cure instead. ATREST has rows on this function: post one line on their log when you file it.
- **PR 11868 (seams) is held** until that row's first step is answered. If the vertex's link goes, it goes too.
- **The delta** goes to the same reviewer agent only if F1's cure stays in. Otherwise my read is enough.
