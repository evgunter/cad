## For Ev

**Recommendation (likely).** E6's sentence stays: an attempt that answers leaves no escalation. It is made true at the walks. Every reading a walk now "answers past" is asked as the question it actually is, so an answering attempt's record holds no escalation, and the reader door then treats one as a load-bearing check (`unreachable!`). Until the sites are fixed, the PR head's behaviour (keep the escalation, so the leaf bisects or refuses) is the interim. Both designers now agree on this final state. One split remains for you: the wording of E6's first condition (Decision 2 below).

**Terms.**
- *Leaf*: a box of parameter values the document is replayed over.
- *Member*: one value in the box.
- *Band*: a margin below ε is Zero, one above Kε is definite, and between them is the *sliver*.
- *Escalation*: the log entry written when a margin is not definite. The driver reads a node's first escalation either as "bisect", or, when the enclosure lies wholly in the sliver (*terminal*), as a `SliverTerminal` refusal. The second is checked in code: `drive.rs`'s `log_read` → `indeterminate` → `topo::clearance::sliver`.
- *Attempt*: one ray tried by the side reader, which tries several in turn.
- *Record*: the leaf's verdicts and escalations, compared against the nominal build's.

**Where the walks catch readings: three kinds, one cause.** The cause: the classifier logs an escalation the moment a margin comes back undecided, before the code that asked has said what that outcome means to it.
1. **Within the band is the answer** (the edge gap, `edge_gap::Reach`). By `[verdicts]`, a ray within the band of an edge meets it, half a crossing per face. "Within" is decided over a box when the enclosure's upper end lies below Kε. Only an enclosure straddling Kε is undecided, and that one already sets the ray aside.
2. **A one-sided test inside a search.** "Is this piece proved clear?" Yes prunes the piece; anything else halves it or takes the general reading, which holds either way. Sites: `on_carrier::walk_kept`, `curved_edges::passes`, `line_patch::within` and `row_parity` (checked: control-polygon one-side tests, then de Casteljau halving), `spline_face::isolate`, and `first_count_as`'s `before`. This is `[verdicts.consumers]`' lane choice, which "records nothing".
3. **A refusal placed on the ray that the count never reaches.** An undecided vertex or edge end becomes a mark at a point along the ray. The count turns definitely before reaching it, so the answer never reads it.

**The agreed final state.**
- **Kind 1.** A band door returns past / within / unplaced. Past and within are verdicts. Only unplaced (a straddle of Kε) is undecided, and it sets the ray aside.
- **Kind 2.** A one-sided door returns proved / not-proved and records nothing. The search that holds it records its own answer once.
  - I first proposed `k_stats::splice_superseded` for this kind. I withdraw that. Splicing drops the escalation but keeps the route's verdicts on the record, so a leaf whose coarse test failed and a nominal whose test passed would record different verdicts with nothing turned, i.e. `Parted`. That is exactly the route on the record that E6 removed.
- **Kind 3.** The mark carries its undecided margin as a value. It is never logged where it was read. If the count reaches it, the ray is set aside, and the door's own "no attempt answered" escalation covers it.
  - The marks already carry that margin today (`Mark::SetAside(kind, gap)` holds the `Indeterminate`). Only the eager logging changes. Reading the vertex lazily instead would leave the same record; the value form is less code motion.
- **The door.** An answering attempt whose record holds an escalation is `unreachable!` (`[failure.taxonomy]` row 4). That matches your PR 7700 ruling on `Parted`: a panic once the causes are closed, the typed refusal only while P1 rows to retire it are open.

**What this makes true.**
- A certified leaf's record holds each reader's answer and the definite verdicts of what the build did. It holds nothing of a route and no escalation.
- The tilted cut certifies where the drop prototype did (2 and 4 leaves), provided its kept escalations are all of kinds 1–3. That measurement is running.
- A kind-1 leaf (a ray within the band of an edge at every member) certifies. On the head it is refused `SliverTerminal` for good, though `[verdicts]` calls its reading definite. This is predicted, and the needle measurement is running.

**What it leaves possible.**
- A new site inside an attempt that catches an ordinary undecided reading and answers on it compiles, and panics in the first test that reaches it.
- Outside the door, the census gate flags the shape in CI.
- A site that misuses the new doors (reads not-proved as "intersects", or unplaced as within) compiles and is silent. Only the members check and review hold that. This is the same exposure lane choices have today.
- Reversible: restoring the log returns to the head.

**One site neither of us cleared: `curved_edges::fold`.** It reads two near-approaches of one curved edge to the ray (*passages*) as a single meeting unless their spread is decided past the band.
- Where the spread straddles Kε, members on the far side would treat the two passages as definitely apart. The code itself refuses that case (two grazes, the ray set aside), so "one meeting" is not a lane that holds either way.
- It is not a one-sided test. It is a band reading (kind 1) whose unplaced outcome is currently read as "within".
- I cannot show a member with a wrong answer. But it is not sound by reading (unsure). In the final state the spread goes through the band door, and unplaced sets the ray aside, which makes it sound by construction.

### Decisions that are yours
1. **Ratify the final state above:** E6's sentence kept; three doors; a loud door once the P1 rows close. (Both designers agree; likely.)
2. **E6's first condition.** Today: "That is sound on two conditions, each held by the reader's door: an attempt answers only from signs definite over the leaf, so it is by itself a proof of the answer at every member". Both readings agree the clause is wrong somewhere. They want different text:
   - **(a)** Replace "signs definite" with "every reading the answer rests on holds at every member of the leaf". Its argument: "definite sign" and "holds at every member" come apart at kind 1.
   - **(b)** Keep "definite" and fix what is false: "each held by the reader's door". The door cannot hold condition 1. The readings hold it, and the door only checks that an answering attempt's record is empty. Proposed: *"an attempt answers only from readings definite over the leaf, each asked as the question it is (a band reading's 'within' is definite), so it is by itself a proof of the answer at every member; the readings hold this, and the door checks that an answering attempt's record holds no escalation."*
   - I lean (b) (likely). In the final state the kind-1 outcome *is* definite, so "definite" stays true. "Holds at every member" is the consequence the clause already states, and making it the condition would admit answers no code can check.
   - `[verdicts]` needs no change: its ray sentence already states the rule. I withdraw my earlier proposed addition there.
3. **Not asked here.** The general form, that an escalation is the value a node fails with rather than a side effect of classifying, belongs to the two filed rows on the 349 catches outside the door, with this door as its first instance.

## For the orchestrator
- **What moved me:**
  - A on kind 2: `splice_superseded` keeps verdicts. Checked at its doc in `k_stats.rs`: "What stays is everything the run DECIDED: the verdicts…". So my nested-reader / splice answer puts the route on the record outside the side reader. Inside it, the attempt record is dropped, so the two only differ outside, e.g. `Foot::on_carrier`'s `walk_kept`.
  - A on kind 3: the value form, already half-present in `Mark::SetAside`.
  - A on the three f64 results: I had called all three kind 1. A attributes the spline cavity and the revolve kink to the spline reader's subdivision tests (kind 2), which is plausible. Neither of us traced it, so I withdraw "all kind 1".
  - A's off-question defect that `edge_meets` reads the gap before its two filters (checked: `Reach::of(decide_magnitude(...))` precedes `edge_gap::start` and the span checks).
- **What did not move me:** A's re-wording of condition 1 (above), and A's classing of `fold` as kind 2.
- **Per item 1–6:**
  1. Differ in final state; I move to A's.
  2. Same record either way; I take A's form.
  3. Differ in text; stated for Ev.
  4. Neither cleared it. My reading is "not sound by reading, sound by construction once the spread is a band reading"; A's one-sided classing does not fit, since its "otherwise" is not a general lane.
  5. Agreed: `unreachable!` final, typed interim.
     - PR 9088 is open as "[ev] E6: a parted leaf says what parted (one signature line)". I did not read its body. I see no interaction beyond the interim refusal's naming.
  6. Agreed kind 2, checked at `row_parity`.
- **Checked against `653fe28eb3`:**
  - `read_in_turn` keeps an answering attempt's escalations.
  - `log_read` makes the first escalation speak, and terminal → `Sliver`.
  - `Reach::escalated` sorts by `in_band`, so an enclosure straddling ε is unplaced (both reports: a loss, not unsound).
  - `fold`'s `decide_magnitude(order, hi−lo) == Positive` test.
  - `vertex`'s `SetAside` carries the diag.
  - `row_parity`'s shape.
  - A's provenance commit `f4eac1033b` exists and is titled as A says. My earlier "shallow, not run" is superseded: Ev's 12-05 words are a conditional approval of agent-written text.
- **Not checked:** `isolate`'s body; `side_reader.rs` whole; the needle's actual readings.
- **Measurements:** my recommendation does not wait on either.
  - **Tilted cut.** If a kept escalation turns out to be a straddle caught and answered on (none of kinds 1–3), that is a site to repair before the door goes loud; the design stands. The result that *would* change it: a kind-1 reading, wholly within the band, whose members disagree on the side. The half-crossing rule would then not be a fact, and both the band door and the E6 text need rethinking.
  - **Needle.** If it bisects or certifies instead of refusing `SliverTerminal`, one argument against the head goes and nothing else changes.
- **Off-question, still open:** `edge_gap::Reach::escalated`'s straddle-ε loss, which the band door removes. `first_count_as`'s `before` catch is not in the `nested` pins (A found it; it is in `ray_walk.rs`).
