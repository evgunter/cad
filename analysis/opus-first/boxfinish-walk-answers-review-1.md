# Review of PR 11002 at 0205dd1fb5, against c499183292

**Verdict: NOT-MERGEABLE-AS-IS**, for one MAJOR. The core of the rule holds: I found no meeting lost, and nothing main answers is answered otherwise. What fails is where the reported meeting stands.

Probes are on `review/walk-answers`, c1392a6f4e (`crates/geom-brep/examples/walk_answers_probe.rs`, `probe/walk-answers/`). z is the band's zero and e its escalation (10z).

## MAJOR

**M1. A witness beside a shallow crossing is handed out as the crossing, any distance from its root, where main refuses.** DEMONSTRATED, sure. (Sent early; this adds the counts.)
- `walked` lists a span's middle that lies within z of the other span (`Root::Beside`). It then answers for the pieces holding the true root, so the root is never polished.
- `Root::Beside`'s doc (`pose.rs`) says the opposite: "handed out where the root lies in its ring; further off, the root is a second meeting of one stretch, which escalates". `Found::placed` does not catch it, because the kind is a proved `Crossing`.
- At sine 1e-3 the point is 900z from the root. Over drawn poses the worst was 8.4e-4 m, or 840,000z.
- The same crossing read with the line's stop at 0.6 and at 0.7 gives two `Ok` answers 900z apart, both `Crossing`. Main refuses the first.
- In my family of shallow crossings beside a middle, 648 of the 1,440 checked readings are newly answered, and all 648 stand past e from the root.
- `work/onecopy/a-crossing-read-beside-its-root-lies-past-the-band-from-it` has the ring-bounded form (2.04z). The PR removes the ring's bound and does not say so.
- **If witnesses are simply barred from answering** (my mutant), all of that family's gains go, about a third of the gains in my two general families go, and `a_straight_spline_meets_a_line_once_at_interval` goes red. So that bar is too blunt: some of those witnesses stand on their root.

## MINOR

**m1. The walk is slower on general pairs, not faster.** DEMONSTRATED, sure of the direction; opt-level 1, both trees run side by side.
- Over 112,000 readings: 180 s here, 134 s on main. The three slowest families are 1.35 to 1.5 times main's.
- Pairs that answer cost about 10 to 25% more in most families. Pairs that refuse cost 1.2 to 2.5 times as much.
- A wiggling spline against a line: 18 meetings, 5.0 ms against 3.3. At 64 and 128 knot spans, where both trees refuse, 20.9 against 6.2 and 23.8 against 8.0.
- The body's "137 s on main, 104 s here" is for its own draws, and it does not say that others go the other way.

**m2. "`|w|` is at most three zeros" is a caller's promise that nothing enforces.** DEMONSTRATED, sure.
- `Span::joined` asserts only that the named point is within e, and only in debug builds. `plane.rs`, `InPlane::span`, refuses only past e, though I found no path from there to the walk.
- With each carrier's own end 5z or 9z off the vertex, on opposite sides, the curves are 10z to 18z apart at the corner and cross further on. The head answers the corner alone and drops the crossing in silence. Main escalates.
- Edges certified at Zero, as topo's docs say theirs are, stay inside the premise. I did not trace every caller.
- By inspection, likely: even inside the premise the sum can reach four zeros. On a span shorter than about a zero, or closed on itself, a point can read as an end whose named point is z away, on both spans. The slack has room, and I have no wrong answer from it.

**m3. An end answers for a crossing the same way.** DEMONSTRATED for ends named 0.9z off, sure.
- At slope 0.03 the crossing is 60z inside, the head answers `AtEnd`, and main escalates.
- By C5 the stretch has one meeting and the ends come first, so I do not call it wrong. The same row ("One crossing read at an end and inside", 5z) loses its bound here too, and should say so.

**m4. No row reads where a meeting's point is.** BY-INSPECTION, sure.
- `answered_rows::wrong` asks that a true place lies on a listed meeting's stretch, and that a listed pair is within 2.01z. A point 840,000z from its root passes both.
- "The lists of meetings differ: 0" covers only pairs that both trees answer. The 5,073 new answers were checked for stretches, not for place.

**m5. Two wrong rules of mine leave all 554 `curve_pair` rows green.** DEMONSTRATED, sure.
- Taking the pieces' run as half of what it is, and taking the known gap as zero instead of three zeros.
- The body's faults are all gross ones. Nothing pins the rule from its unsafe side. The basin's own factor of two may make the first nearly harmless.

## NOTE

- **n1.** Body, point 4: "the size of the pieces, change nothing that is recorded". The exit itself records nothing. But a piece it does not settle is cut and polished on the record, so what it settles does change the record. BY-INSPECTION, likely.
- **n2.** `Answers`: "the harder to prove the longer that is" is not always so. `Read::curvature_near` falls back to the whole carrier's bound, which can be under the bound it had at a shorter reach. Harmless: a proof over a longer run covers a shorter one, and a stale `failed` only costs work. BY-INSPECTION, likely.
- **n3.** The moved joint row no longer asserts that the two-sided basin proves nowhere. Its doc still says so. BY-INSPECTION, sure.

## The claims

1. **No meeting lost: holds.** My own distance search, both orders: 10,500 readings at 1e-9 and about 3,360 each at 1e-6 and 1e-12, no loss. Families: near double crossings, corners, kinks, rational and uneven splines, self-returns, spirics, periodic cubics, spans over a seam.
2. **The proof: holds**, given `|w| <= 3z <= e`. A kink strictly inside the window makes the curvature bound infinite, so nothing is proved there. A meeting held at one end alone reads two-sided, over more than it needs.
3. **Three zeros: only on a premise** (m2).
4. **The memo: sound**, one-sided and over enclosures. `found.points` is only pushed to, so the index stays right. Its stated reason is off (n2).
5. **Kind: unchanged wherever both answer.** What is no longer learned is that a witness has a root elsewhere (M1).
6. **Boxes: hold.** About 17,000 at `Interval` and 366 at `Sym<Interval>`, nine members each. None answers differently from a member that answers. In 23 `Interval` boxes and one `Sym` box a member refuses. The `Interval` ones main has too, and more of them.
7. **Main's answers: hold.** 112,000 readings at 1e-9 and 28,000 each at 1e-6 and 1e-12: none lost, none different to 1e-12 in parameter. The cost half fails (m1).
8. **Not PR 10798 twice: agreed**, by reading.
9. **The rows go red** for the body's faults, by its table, which I did not re-run. See m4 and m5 for what they miss.

## Ratings

- **Idiom and structure: 4.** `run_to` and `window_over` split `window` cleanly, and the exit is one test in the loop.
- **Test quality: 3.** A real distance search and good box rows, but the point's place and the safe margin are unpinned.
- **Honesty of docs and comments: 3.** The proof is careful and checks out. `Root::Beside` is left false, and the time and "no meeting is lost" lines read wider than what was measured.

**Deviation the body does not report:** a new class of answers whose point is not at the crossing (M1).

## Style

Exercised: Q1 to Q8. The first two matter most.
- **Q4, sure.** `pose.rs`, `Root::Beside`, and `tangent.rs`, "A walk's witness ... within the band of a crossing", both rest on the ring that this PR takes away. The code drifted from something that was meant to hold, so rewording them would erase the only record of it. I would look for others that lean on "two meetings of one stretch escalate".
- **Q7, likely.** `Found` drops the `Root` when it lists a meeting, so the exit cannot tell a witness from an end or a polished pair. M1 follows from that.
- **Q7, likely.** `Vec<Answers>` runs beside `found.points`, kept in step by `resize` and by nobody ever removing a point. A type could hold that.
- **Q1, unsure.** `Found::ring`, `Found::placed`, `joined_to_ends` and now `Answers` each say when a place belongs to a found meeting, each by its own measure. No page says how they relate.
- **Q2, sure.** The new section is 54 lines for an exit of about 60. The proof earns its place. The closing "Nothing of it is on the record" paragraph and the doc of `Answers` partly repeat it.
- **Q2, likely.** "Three" is a literal inside `answer`, and its reason is a page away.
- **Q1, sure.** `answered_rows::golden` is a second copy of `meet_oracle::golden`, and `over_a_box` of `found_meeting_rows::over_a_box`.
- **Q3, likely.** `a_found_meeting_answers_for_its_own_stretch_alone` skips every refusal and counts none, so a walk that refused everything would pass it. Its neighbours would catch that.
- **Q7, unsure.** `slanted_loft_doc` branches on `slant == 0.0` to keep the old steps.
- **Q6, likely.** The seven corners still refused at ±0.05 are recorded only in a row this PR closes, so nothing schedules them.
- **Q5, Q8.** Nothing further.

## Ran, and only read

- **Ran:** the draws, boxes, costs, witness and named-end probes on both trees, except `Sym` boxes, which I ran on the head alone; `curve_pair`'s 554 rows, green unmutated; four mutants.
- **Only read:** the hosted runs, the body's fault table, the `editor-core` and `.config` changes, the tracker rows, the documents. I ran no Boolean end to end, so M1's effect on a finished body is inferred.
