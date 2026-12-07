## For Ev

Unchanged except two replacements. The clause wording I would sign stands as in round 1.

- Replace the round-1 "Not a question unless you reopen it: …" item with:
  "**Stored, or decided again at read.** The same row says the joint decision is 'read from the stored rows or decided at a band, as the caller names', and topo's README that `Lift::read` takes no band and 'neither falls back to the other'. I read that as settling it for stored. One parked branch reads it the other way: EMBED's `embed/joint-lift` (`Lift::joints`), the lift's half of the certificate work you approved on PR 7991, decides each joint's incidence again at the reader's band on a lift read from stored rows. Under this recommendation that method keeps its record and loses its band: it reads the stored label. The reason beyond the text is that the element and the side are one decision, and that branch's own item notes a reader's band 'need not be the mint's'."
- Add to "The final state", third bullet: "The lift's answer for a joint is one record (EMBED's `JointWhole`): what the joint is, its corner or corners, and both images' own values there, which a reader working in enclosures still needs. `joint_point` and `exit_point` are readings of that record."

## For the orchestrator

Ran: `git show`, `git log`, `rg`, `sed` on `origin/embed/joint-lift` (`lift.rs` and the lift item). No build, no test. Not read: `joint_kind_rows.rs`, the certificate's row, any PR thread.

**1. One concept, at two resolutions; the recommended final state does not change.**
- `JointKind::Singular` says *that* a joint is on the singular set; my label says *which line* it walks. `JointWhole` is the per-joint accessor my first report left unnamed.
- The one statement: the stored label is the source, and `Lift::joints` builds the record from it. `Singular` carries the line (two at a net's corner). The other kinds (`InRun`, `Corner`, `Reverses`, `Unheld`, `Unjoined`) stay derived from the images' forms and proved rate signs; they take no band and are not stored.
- What goes on the branch:
  - `joints`' `band` parameter, its `singular_at` call and its `Indeterminate` error;
  - `JointWhole::point` being "the entering image's own value" at a `Singular` joint: it becomes the corner on the line, with the arriving side's corner beside it;
  - `JointKind::Singular`'s doc "from the arriving image's exit to the entering image's entry", the self-contradicting sentence from my first premise check.
- What stays from the branch: `arriving` and `entering` (the images' own values), `runs` breaking at `Singular` and `Reverses`, and `Singular` taking precedence over `Corner`. That precedence agrees with mine: a row meeting a column at a decided-singular vertex is a singular joint, not main's meet off the line.
- What goes in mine: nothing in substance. The branch's parenthetical that an `f64` reader "that asks no incidence reads `joint_point`" describes two readings of a joint's point; with the label stored there is nothing to ask, so they are one.

**2. Outside the ratified text as I read it, by spirit more than letter.**
- The letter is about the two constructors, and `joints` is a method, not a fallback. But it takes one joint's decision from both sources at once: the element from the stored row, the incidence at a band.
- Its own doc is sound only at the mint's band ("a joint the walk decided as a turn at `band` reads on it here"). Its item says `trim_rectangle` asks no incidence "since its band (the caller's measurement tol) need not be the mint's". That is the hazard, stated by the branch, and the clearest evidence so far for storing.
- The branch is unmerged, so it is not ratified text. The item reports Ev's approval as "the certificate reads each joint of a loop once, from the lift", which does not choose between a band and a stored label.
- So my answer does need the sentence above. In round 1 I told Ev this was settled by text; with a live branch on the other side, Ev should see the choice and what it does to EMBED's half.

**3. Evidence against, or gaps.**
- A reader that needs the image's own value at a singular joint: the certificate's half, by the record's shape. That is not against the answer, since images do not move and the record keeps both values. It does mean "`joint_point` answers the corner" must not be read as "the image's end is gone". An enclosure reader has to cover both, which makes the stand-off bound I claimed in round 1 (band's zero width + 2ε, over the stretch) matter. That bound is still unverified.
- A kind my label cannot say: `Singular::Collapsed`, a spline net whose whole `u` domain is under the band. The branch reads it as `Singular`. It has no line in the one home: the chain runs along `u` at the joint's own `v`. Neither first report traced it. The label needs a third case for it, a side with no named line whose corners are the images' own values, or the final state must say such a joint is not a side. Unsure which; it should be decided before the label's type is fixed.
- The branch's kind is one bit, so it cannot tell a net's `Along` from `Corner`, or a horn's two copies. Its eventual reader would need the label for those anyway.
- Scope: with no band needed, `trim_rectangle` can read the kinds, so its own step inference has no remaining reason. That confirms the round-1 scope item.

**Sequencing.** `embed/joint-lift` and this fork now both change `lift.rs`'s joint surface. The label should land beneath that branch's record, or the branch be rebased onto it, not two accessors side by side.
