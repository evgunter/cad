# Review of PR 11199 at a1d1d351

**Verdict: APPROVE-WITH-FIXES.** M1 and M2 both need settling before the merge. The design holds, and the documents in the body are the right cure.

Probes and mutants are on `review/loops-meet` (888e33fe04): `crates/topo/src/validate/review_loops_meet.rs`, with the mutants behind `RV_MUTANT` in `validate.rs`.

## MAJOR

**M1. Two slow-set rows go red. DEMONSTRATED, sure.** (Sent earlier.)
- `the_lanes_record_alike_at_the_nominal_interval::cup` and `::vessel` pin `topo::AtRestRead::RingVertexGap:Positive:Choice` as the f64 lane's first differing entry. It is now `topo::AtRestRead::LoopsMeet:Negative:Choice`.
- The body's "No pin" is wrong. The fast set cannot see this; the nightly would.
- Fix: re-pin the first name in both entries.

**M2. Claim 1 is false on one route: a box reads two loops apart, with nothing left undecided, where members refuse. DEMONSTRATED at the door, sure. Whether an ordinary document reaches it: unsure.**
- `ring_outer_meeting` picks arm 4 or arm 5 by `loop_circle(lp, band).ok().flatten()`. Undecided over a box, that `Err` is dropped and arm 5 answers. A member that decides "one circle" takes arm 4, which reads the ring against the loop's first circle and not against the arc nearest it.
- On main the undecided `topo::ContainRead::OneCircle` stayed on the record, so the leaf split. The new door drops it. None of the doc's four bullets covers it.
- Pose (`rv_one_circle_undecided`, red on this head): the outline is two quarter arcs of radius 2 about (0,0), and a half circle of radius 2 about (ε+s, 0). The hole is a disc of radius 0.5 inside the first circle's left side, 10.2, 10.5 or 10.8ε off. s = ±0.1ε.
- The box says Disjoint with 0 escalations. At s = −0.1ε to 0, five of nine members say Escalated on `RingCirclesNested` (margin 9.2 to 9.3ε at gap 10.2ε). Main leaves `OneCircle` and `RingCirclesNested` undecided on the box.
- Scope: the loops really are more than 10ε apart, so no wrong body results. Members that refuse sit inside a leaf that can certify. They need a disc hole about 10 to 11ε from an outline whose arcs are within ε of one circle. By inspection the box's own width is not limited to 0.2ε.

## MINOR

**m1. Nothing goes red if the `loop_own_contact` half of the change is wrong. DEMONSTRATED, sure for the rows I ran.** Each mutant below passes the 7 new rows, 4 seeds of the new search, and 409 rows matching `validate::`, `draft`, `splitting::`, `shell`, `loop_crossing` and `one_region` in topo's unit tests:
- `own_unasked`: `loop_own_contact` does not ask the question at all.
- `own_all_read`: it always records `Clear`.
- `kinds`: `arms_read_every_pair` ignores the edges' kinds, so a spline pair would record a false `Clear`. The only `ClearAsRead` row covers the missing plane.

`rv_own_loop_answers` catches the first two. Nothing I wrote catches `kinds`.

**m2. The finality rule has no row. DEMONSTRATED, sure.** `final_kept` (hand the caller a final source although something open was read past) passes the same rows. My hunt went red on it on both seeds tried.

**m3. Two more single faults pass everything, my hunts included. DEMONSTRATED, sure.** `line_window` takes an undecided `RingMeetSpan` as past the end. `centres` takes an undecided `RingMeetCentres` as apart. So "each has one written pose" holds for the faults the body lists, and not for all. Older `validate::tests` rows do catch arm 3's locus, arm 4, the overlap, the arc window and the existence margin.

**m4. The body's table is wrong for one loop against itself off a plane. DEMONSTRATED, sure.** It says the record then says that something was not read. `loop_own_contact` returns before the question, and the record is empty.

**m5. A sentence elsewhere is now false. BY-INSPECTION, sure.** `line_line`'s doc in `crates/profile/src/seg.rs` (about :2637) says "where check 9 leaves both on the record", citing the row this PR closes.

## NOTE (all BY-INSPECTION)

- **n1 (sure).** `Span::end_rule`'s doc (`curve_pair/span.rs`, about :1866) rests on the start's undecided chord staying on the log "so no leaf certifies on that end". Through check 9 it no longer stays. Harmless here: `window` reads either end as inside.
- **n2 (sure).** The four bullets also leave out two circles read as concentric past an undecided existence margin (`RingMeetCentres` Zero gives Apart). I checked it: every member answers Apart. The body's table row ("every point where they could meet is read") is not true of it.
- **n3 (sure).** Two lone-vertex rings do not come through the question. `lone_rings_contact` still records a bare `RingVertexGap`.
- **n4 (likely).** The comment on `AttemptEnd::Unsettled` says a narrower box may settle it. `MeetUnread` also holds limits (`Unsupported`, `SurfaceUnread`) that no box settles. A failed node was bisected on main too, so this costs nothing new.
- **n5 (likely).** A refusal turns non-final for any open reading that was read past, one that cleared its own pair included. That can cost splits, never a wrong certificate.

## The claims

1. **False by M2.** Otherwise it held in the reading of arms 1 to 5 and in the hunts.
2. **Held.** 355 boxes that meet, no member apart. For arm 6 I read `found`, `beside`, `unplaced` and the shared run as definite from their docs; I did not test it.
3. **Held.** Where both answer "met", the records are equal. No caller builds on the contact's shape: the split and the shell use only whether there is one, and the draft names faces in a refusal.
4. **The code is right** in what I read and in the poses, but only partly guarded (m1).
5. **Held in the hunt.** 58 final boxes; no member and no quarter-box answered. See n5 for the other direction.
6. **Held.** The arms' code is unchanged, and main's door agreed verdict by verdict on every two-loop draw, box and members. An escalation's final flag can differ, as intended. For one loop against itself, by inspection only.
7. **See m1 to m3.**

## Style

Exercised: Q1, Q2, Q3, Q4, Q5, Q7. The first two matter most.

- **Q2, sure: the argument sits at the door, and the drops sit in five functions.** `whether_loops_meet` discards every escalation beside an answer, whoever left it. M2 is one its author did not list. The next `.ok()` added to an arm will be dropped just as silently. A reading an arm means to go past could be a `one_sided` / `Wanting` with its own `why`, and anything else left open could then stand beside the answer.
- **Q1, sure: the glue is a second copy of `profile::validate::judge_pair`**: `Wanting::reading`, `rests`, `open`, `a_split_may_decide`, `ask`. The two already differ: profile keeps what is open beside an answer, topo drops it. Neither text mentions the other.
- **Q1/Q7, likely: `Sign::Zero` means "overlap" in `Gate::SegmentsMeet` and "apart as far as read" in `LoopsMeet`.** Any reader of the record has to know which.
- **Q7, likely: `ClearAsRead` is a statement about coverage, stored as the middle value of a sign.** For one loop, a single arc beside a neighbour gives it, so every rounded loop records it: 493 of 493 apart in my draws. It says little there.
- **Q7, unsure: `met` is written out of the closure.** `asked`'s doc says such a site owes an argument, and the comment gives one. It still leaves an `Option` that has to agree with the answer; `map_or(Disjoint, …)` would hide a disagreement.
- **Q1, sure: `loop_own_contact` walks its pairs twice**, and `all_read` restates by hand which pairs the reading closure skips (`own.len() == 2`). The two can drift, and m1 shows nothing would notice.
- **Q3, likely: the search `continue`s on any undecided box**, so it never tests claim 5.

## What I ran

- The two hunts, 7 seeds of 150 draws each: slots, stadiums, three-arc circles, rounded and notched outlines, short edges, discs, lone vertices, and one loop whose notch nears its far side. Two loops: 290 apart, 276 met, 326 undecided, 158 not built. One loop: 493, 79, 322, 156. No violation. On main's door, 151 of the 290 apart and 76 of the 276 met left something undecided.
- The written poses, 11 mutants, and the new rows on the branch (7 of 7, unmutated).
- `the_lanes_record_alike_at_the_nominal_interval`: 33 rows green; `cup` and `vessel` red (M1). `die_composed` is red on main too (`work/green/main-red-the-composed-dies-lanes-part-at-a-sphere-faces-loop-area.md`). `cut_cylinder` was stopped unfinished after about 5 minutes. `drafted_box` and `die_composed_tour` were not run.
- Everything at the default ε, opt-level 1, on a tree that carries my mutants switched off.

**Only read or not covered:** ellipses (never drawn), the price table, the body's documents through the driver, other ε, the rest of the slow set, Python and the demos. I did not run main itself: "main's door" is its body, run in the same binary. When I looked, the hosted run on the head (51833202336) was still pending.
