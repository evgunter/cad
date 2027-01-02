# Review of PR 12452, frozen head cc3d6772c6

The change reviewed is `git diff 28c3ef3179..cc3d6772c6`. Line numbers are those of the frozen head.

## Verdict: APPROVE-WITH-FIXES

0 MAJOR, 3 MINOR, 8 NOTE.

I found no pair that is cleared and crosses, no answer that differs between the two orders, and no
difference in a guided replay. What is to be fixed is text that the change made untrue (MINOR 1
and 2) and a unit row that says "box" and uses none (MINOR 3).

## Findings

### MINOR

**MINOR 1. The record of `InOnePlane::meet` does hold the route, in its open readings.**
`crates/geom-brep/src/curve_pair/plane.rs:659`. DEMONSTRATED.
The body says "A pair's log holds its answer and not its route". That is true of the verdicts. It is
not true of the readings left undecided. Of 30,382 pairs that the spans answered (`Interval`,
ε = 1e-9), 9,746 leave more undecided readings with the order on than with it off, 3 to 88 of them,
commonly where the carriers' answer leaves none ("open 4 for 0" alone is 2,880 pairs). 50 leave fewer.
Nothing live moves. `profile::meeting::read` drops what a clear pair left open, I saw none
open there, and it is the only caller outside tests that shares ends. But a subdivision takes an open
reading as its cue to split, so the next caller that shares ends would split on them. The same
was so before this PR wherever the carriers refused and the spans answered; now it is so of pairs
that used to answer with nothing open. The module doc of `curve_pair.rs:80-90` lists what may stand
beside an answer, and this is not on the list.

**MINOR 2. Three docs still say the old order.** BY-INSPECTION.
- `crates/profile/src/meeting.rs:255`: "the carriers before the spans", given as the roads that a wide
  box leaves open. For an ellipse's corner it is now the spans that are tried and gone past.
- `crates/geom-brep/src/curve_pair.rs:407-410`: `took_in` "is filled by `meet` and `InOnePlane::meet`
  … and is empty in an answer that is put together from a refusal". It is now empty also in an answer
  that comes from no refusal. `plane.rs:84-85` says so, and the field's own doc, which tells a reader
  when it may rely on it, does not.
- `plane.rs:620-622`: the title of `closed_or_parted` is the carriers' reading, and the spans' where
  it refuses. The new order is its last paragraph.

**MINOR 3. The unit row's "over a box" is over no box.**
`crates/geom-brep/src/curve_pair/in_one_plane_rows.rs:3094`, `:3149`. BY-INSPECTION.
`a_boxed_corner_of_an_ellipse_arc_is_answered_by_its_spans` builds both lanes by `T::from_f64`, so its
`Interval` lane holds intervals of no width. What it pins is the scalar's `Witness::Exact`, and that
the two orders give one answer at a point. No row in `geom-brep` compares the two answers over
a box that has width. My own run did (claim 2), and they agree.

### NOTE

**NOTE 1. Nothing goes red when `!self.vertices.is_empty()` is dropped** (`plane.rs:656`).
DEMONSTRATED (mutant 3). Nor when the spans are asked a second time after they failed (`plane.rs:697`,
mutant 8). Both look like conditions of cost: I know of no answer that either moves. A row could hold
them only by what is read.

**NOTE 2. The new fuzz judges a crossing only where both lobes are deeper than the escalation.**
`crates/profile/src/boxed_joint_fuzz.rs:702`. BY-INSPECTION. It takes 400 even samples of the chord
at five members. A pair whose second lobe stands between the zero and the escalation is not called
crossing, and the title says "cross nowhere". My oracle bisects to the crossing and found none.

**NOTE 3. The fuzz does not always catch the mutant that it names.** DEMONSTRATED. With the rest of
the second leg not read it went red on 4 seeds of 6 at the default effort, with the first leg's rest
6 of 6, with both 6 of 6, and at effort 5 on all of 3 seeds each. One earlier unseeded run of each
of the first two passed. That is fair for a fuzz; three older rows in `in_one_plane_rows` catch the
first always, and two the second.

**NOTE 4. "At `Dual` nothing moves" holds over `f64` only.** BY-INSPECTION.
`Dual<T>::WITNESS` is `T::WITNESS` (`crates/geom-core/src/dual.rs:831`), so `Dual<Interval>` takes the
new order. The body names `f64` and `Probe`, and so is right; the brief's claim was wider.

**NOTE 5. The README leaves out a condition.** `crates/geom-brep/README.md:735`: "a corner with
an ellipse is put to it before the carriers are read". Two arcs not shown to be of two curves are not.

**NOTE 6. An answer can still depend on which span is named first.** DEMONSTRATED. I drew pairs that
are clear one way round and undecided the other, and some that are a touch one way and an overlap the
other. Each answers the same with the order off, so none of it is this PR's.

**NOTE 7. The `f64` model matters to an oracle.** An ellipse arc is run moved to pass through its
start vertex (`geom::Curve3::ellipse_anchored_at`), so the stored carriers can cross 1e-8 m and more
from a vertex where the arcs as run do not. My first oracle read the stored ones and called three
joints wrong. They were not, and the oracle now takes the nearer of the two, as the author's does.

**NOTE 8. "Some tens to hundreds of times as long" is true of one scalar and not of the other.**
`plane.rs:742-743`. DEMONSTRATED. At `Sym<Interval>`, in sizes that a sketch has, 12 of the 17 pairs
that I timed ran 10 to 310 times faster with the order on, four ran 600 times or more, and one gained
nothing. So the sentence is fair there. At `Interval`, 30,382 pairs took 55.6 s off and 6.3 s on, about
nine times. And the tracker row's own table (release) has the arcs of an oval at 340 to 460 µs for the
carriers and 182 to 193 for the spans, about twice. The doc names neither the scalar nor the build.

## Each claim

**1. No pair is cleared that crosses. HELD.** With the carriers switched off, so that the spans alone
answer, judged by an oracle of my own on drawn members. Joints of an ellipse arc with a line, a
circle's arc, another ellipse arc, a near twin, and a circle stored as an ellipse; smooth, nearly
smooth, sharp and folded back; one end shared and both; ends up to a zero off; boxes of 0, 3e-9,
1e-6, 1e-4, 1e-3, 1e-2 and 1e-1 in place, size, ratio and turn.

| scalar | ε | built | asked first | cleared | wrong |
|---|---|---|---|---|---|
| `Interval` | 1e-6 | 6,428 | 5,741 | 3,239 | 0 |
| `Interval` | 1e-9 | 9,436 | 8,327 | 4,790 | 0 |
| `Interval` | 1.37e-12 | 6,291 | 5,563 | 3,181 | 0 |
| `Sym<Interval>` | 1e-6 | 1,609 | 1,448 | 925 | 0 |
| `Sym<Interval>` | 1e-9 | 2,625 | 2,341 | 1,479 | 0 |
| `Sym<Interval>` | 1.37e-12 | 1,319 | 1,171 | 713 | 0 |

Of those cleared, 2,762 are over a millimetre or more, where the author's slivers were not drawn. The
weakest part is ±0.1: most of those boxes do not build, and few that do are cleared. The oracle can
go red: with the rest of the second leg not read it reports 45 wrong in a minute, and with the
first's 31. It is a sampler, and no proof.

**2. The same answer in both orders. HELD.** The whole `Meetings`, with the order on and off, is
identical in every pair that the spans answered: 30,382 (`Interval`, ε 1e-9), 7,799 (1e-6), 5,706
(1.37e-12), and a dozen at `Sym`. So is `profile`'s answer, and it is also the same wherever the
spans were asked and did not part. `took_in` was never lost: where the spans part, the carriers took
nothing in. *Read only:* `took_in` is read by `profile::meeting::read_whole` alone, where an
end or a touch in it refuses or overlaps, so a caller's answer could turn on it if it were lost.

**3. `shown_two_curves` is enough. HELD on what I drew.** Near twins and circles stored as ellipses,
over boxes whose members are one curve at some and two at others, are in the table above (3,049
asked first) and in the member run: 67,664 boxes that the spans answered at `Interval`, 484,663
members read at `f64` in the order that `f64` takes, and every member gave the same answer. At `Sym`,
341 boxes and 2,466 members. Dropping the condition turns the new unit row red.

**4. Nobody else's answer moves. HELD, by reading.** `f64` and `Probe` are not `Witness::Exact`.
Outside tests `InOnePlane` has two callers: `profile/src/meeting.rs`, which shares ends, and
`geom-brep/src/outline.rs:476`, which shares none and so never meets the new order. `on_record` has no
caller outside tests. `Dual<Interval>` does take the order (NOTE 4).

**5. The record. HELD where it is consumed; the body's sentence is not true in full (MINOR 1).** I ran
the guided replay by itself: a loop is recorded at `f64` and validated over its box under that record,
with the order on and off. Results, refusals and open counts were the same in every loop, and each log
of a loop that validated was its member's.

| scalar, ε | loops that validate | of those with one reading open | differences |
|---|---|---|---|
| `Interval`, 1e-9 | 5,774 | 138 | 0 |
| `Interval`, 1e-6 | 5,090 | 124 | 0 |
| `Interval`, 1.37e-12 | 4,086 | 110 | 0 |
| `Sym<Interval>`, 1e-9 | 140 | 8 | 0 |

Those are with segments taken as their construction's own. An earlier run with them asked, as a raw
table is, gave 10,932 and 124 more, with no difference. No box stood whose member refused.

**6. Cost. No pair found that is much worse; the spike's 22 s for 18 is NOT SETTLED.** A failed try
costs little: at `Interval` the pairs that the spans did not part took 83.6 s on and 80.9 off, about
3 %, and the worst single pair lost 0.04 s. At `Sym` I timed the try by itself: 1.3 s of 94 s over the
five pairs that it did not settle. One `Sym` pair took 50.3 s for 39.4, and when I ran it again 71.3
for 74.9, so that is the machine's noise, and some tenths of a run is well within it. My own two
spikes under a roof took no longer with the order on. I did not run the author's own
spike, and the body already says that an earlier pair of runs took 22 s for 21.

What the change saves is real, and largest where two ellipse arcs share both ends at `Sym`: 0.1 s for
144.8 in one pair.

**7. The tests can go red. HELD but for two conditions.** Rows run: `curve_pair`'s `in_one_plane_rows`,
`beside` and `plane`, `profile`'s library rows, and two slow rows of `boxed_joint_fuzz`.

| mutant | red |
|---|---|
| the order off | the new unit row |
| no shared end asked for | **nothing** |
| two curves not asked for | the new unit row |
| neither scalar nor kind asked for | the new unit row |
| scalar not asked for | the new unit row |
| kind not asked for | the new unit row |
| the spans asked again after they failed | **nothing** |
| one shared vertex of two told | the new unit row |
| the second leg's rest not read | three older rows; the new fuzz on 4 seeds of 6 |
| the first leg's rest not read | two older rows; the new fuzz on 6 of 6 |

## Spec deviations

- Reported: lines and circles keep the old order, and the row stays open for them. No finding.
- Reported: the order is for boxes alone, where the row's plan said a corner over a box, and left
  `f64` unmeasured. It is the narrower choice and owes nothing.
- Not reported: the open readings (MINOR 1).
- Not reported: the row's "To settle before it is built" asks what a corner that the spans do not part
  costs when it is asked twice. It is still unmeasured in the row. My figures are under claim 6.

## Rubric

- **Idiom and structure: 4.** One helper (`at_vertices`) makes the vertices' meetings for both
  readings, and the conditions are named functions; `spans_first` is read a second time for another
  purpose (Style 2).
- **Test quality: 4.** Each condition that moves an answer has a row that goes red, and the fuzz reads
  members; the unit row has no box with width, and the fuzz's crossing is a coarse one.
- **Honesty of docs and comments: 3.** The body says what was not run and what gained nothing. Three
  docs were left at the old order, and one measured claim does not say what it was measured on.

## Style

Questions exercised: Q1 to Q8. Q1's search of the prose over the touched files found one "re-derived"
(`pose.rs:950`), which is not about this. I then looked by hand for repeated literals and for the old
order told in other words. The three that matter most are marked **(most)**.

1. **(most) The old order is told in several places, and only some were changed.** Q4.
   `meeting.rs:255`, `curve_pair.rs:407-410`, `plane.rs:620-622`; the facts are in MINOR 2. Each
   restates an order of reading that it does not hold. This is probably a class: I looked in
   `geom-brep/src/curve_pair*`, `profile/src`, the crate's README and `work/ovoid`, and not in the
   other programs' rows. `sure`
2. **`spans_first` does two jobs.** Q7. `plane.rs:656`, `:697`. It first says which order to take, and
   later, in `spans_first || !(open && …)`, that the spans have already been asked and failed. The
   second sense holds only because the return stands between them, and the condition has to be read
   twice to see it. No test notices when it is dropped there (mutant 8). `likely`
3. **The same empty answer is written out by hand.** Q1. `plane.rs:660-666` and `:703-709` each list
   every field of `Meetings`, three or four of them empty, for "these points and nothing else". A
   field added later has to be thought about in each. I did not count the other places that build
   one, in `curve_pair.rs` and its walks, and would look there. `likely`
4. **(most) A measured claim with nothing that takes it again.** Q6. `plane.rs:742`, "some tens to
   hundreds of times as long"; see NOTE 8. The choice of the condition rests on it, and neither a
   register nor a reason why there is none stands beside it. The row's two tables are measurements of
   the same kind, each with its commit or "one machine". `sure`
5. **(most) The name of a test promises what it does not hold.** Q3, Q5.
   `in_one_plane_rows.rs:3094`, "boxed"; see MINOR 3. The local is called `over`, and its message says
   "over a box". I would look at the other rows of that file that take `Interval` through `from_f64`
   for the same thing. `sure`
6. **The row keeps its question beside its answer.** Q8.
   `work/ovoid/a-corner-is-read-by-its-carriers-before-its-spans.md:34`. "To settle before it is
   built" still says that the spans' clearing "was not fuzzed", and some forty lines below it is
   answered. Who reads from the top meets an open question that is closed for ellipses and open for
   the rest, and nothing says which. `likely`
7. **A paragraph that argues more than the code it defends.** Q2. `plane.rs:81-89` gives the new order
   nine lines of module doc, `closed_or_parted` two more, `spans_are_cheaper` four, and the README
   two. Three of the four give the reason, in different words, and the fourth leaves a condition out
   (NOTE 5). `unsure`
8. **`shown_two_curves` answers false of two lines, and its doc says "not asked".** Q5.
   `pose.rs:4166-4182`. Two lines can be two curves, and the function says that they are not shown to
   be. That is safe today since its caller has asked for an ellipse first. The name invites a caller
   that has not. `likely`

## What I executed, and what I did not

Executed, unoptimised, on a shared machine, with a switch in the source for the order and the mutants
(`probe_MODE`; `plane.rs`, `beside.rs`). The switch and the probes are on this branch and are for the
review only.

- `crates/profile/src/probe_probe.rs`: the soundness, two-orders, guided, member and cost runs above.
- `crates/editor-core/tests/probe_drive.rs`: the driver, 8 leaves allowed, over ±1e-6, ±1e-3 and
  ±0.1, with the order on and off. Five of its twelve first sketches build at the nominal (leaning
  walls, a half ellipse on its chord, two spikes under a roof, a turned roof). Each certifies in one
  leaf both ways, and no `f64` member refuses under a certified leaf. **The other seven do not build at
  the nominal**, both ways alike, so they say nothing. Six of them have a smooth joint and one a tooth
  that stands on the roof; I take it that the joint is what refuses, and did not read the refusal whole.
- The rows named under claim 7, under each mutant. At the head itself, all pass: 76 in `geom-brep`,
  142 in `profile`, and the two slow rows, the new one in 22 s.

Not executed:

- No whole suite of any crate, and no clippy, `fmt` or gate script. CI was not looked at.
- `topo`, `sweep`: read for callers only.
- **Cut short: no drive of mine has two ellipse arcs that share both ends**, which is the body's first
  sketch, nor one that splits, as that one does over ±0.1. Four sketches of that kind with sharp corners
  are written in `probe_drive.rs` ("lens …"), never compiled: I waited 87 minutes for the build slot and
  gave up. Such pairs are covered at the level of a pair and of a guided loop, and not by a drive. So
  the body's "every receipt is the same" is the author's word for those.
- The author's own drive sketches and the spike's 22 s.
- `Dual<Interval>`, `Probe`: read only.
- `Sym` runs are small next to `Interval`'s, since one pair's carriers can take minutes. Two seeds of
  the two-orders run did not finish and were stopped, as was one of its later runs.
- The PR had no comments when I read it, and its body had not changed since the work began.
