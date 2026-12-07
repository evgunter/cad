## For the orchestrator

Everything below is from reading `origin/embed/joint-lift` @ `42a1aecdf49` with `git show` and `rg`. I ran nothing and read no PR thread. I read the branch's `crates/topo/src/pcurves/lift.rs` (`JointKind`, `JointWhole`, `LiftJoints`, `Lift::joints`, `joints_on`, `kind`), the item's section "2026-12-06: what landed", and the "final state" section of the certificate item. That Ev approved PR 7991 is your report; I did not check it.

**1. The branch does not change my recommended final state, and it sharpens the clause. The stored label and `JointKind::Singular` are one concept.**
- **The one statement is the stored label.** `decide_joint` makes it and the door stores it with the element. `JointKind::Singular` is then built from it rather than decided beside it. It should carry the label, `Singular(locus)`, and not a bare kind.
- **What goes from the branch:**
  - the read-time `singular_at` loop in `Lift::joints`;
  - its `band` parameter and its `Indeterminate` error. A read lift's joints cannot be undecided, because the mint decided them.
  - `JointWhole::point` = "the entering image's own value" at a `Singular` joint. It becomes the meet with the walked line.
- **What stays:** `arriving` and `entering`, each image's own value there. The certificate reads a joint as "one enclosure of the joint's point and of both images' own values there". At a singular joint the gap between point and own value is exactly the standoff that A's (band + 2ε) argument bounds.
- **Nothing goes from my answer.** `joint_point` and `exit_point` stay the f64 readings of the same point, which the certificate item keeps: "`joint_point` stays a point for the readers at `f64`".
- **The clause gains one clause:** the point of a singular joint is the meet with its line, and both images' own values stay readable beside it. Wording I would sign:
  > …elsewhere the image's value there, set onto the joint's line where it walks one; a joint so set keeps both images' own values beside its point.

**2. `Lift::joints` sits inside the letter of the ratified text but outside its spirit.**
- **Letter:** `Lift::read` still takes no band. `joints` is a second method that takes a band on a lift already read from the stored rows.
- **Spirit:** the row says "one joint decision … read from the stored rows *or* decided at a band, as the caller names". A read lift whose joints are re-decided at the caller's band is both at once.
- **The item names the hazard itself.** `trim_rectangle` "asks no incidence, since its band (the caller's measurement tol) need not be the mint's."
- **Yes, my answer needs a sentence:** "`Lift::joints` reads each joint's kind, and the line a singular one walks, from the stored decision; it takes no band." That is still the item's "decided once as the vertex's incidence", made literal.
- The branch's `own()` length check also goes: joints from the lift itself cannot belong to another lift.

**3. Evidence. Nothing argues against storing the label; one thing argues for it, and one reader is already covered.**
- **For: `Lift::joints` disagrees with `decide_joint` on the same band.**
  - It maps `Singular::Sides(_)` to `Singular` even where the joint walks no side. `decide_joint` reads that case through `side_walked` → `SideWalk::Off` as an ordinary joint ("A joint at a collapsed side's point that walks no side is an ordinary one").
  - It maps `Singular::Collapsed` to `Singular`, where `AzimuthRule::of` treats it as `Aperiodic`, again ordinary.
  - A read-time re-derivation of incidence already says something different from the decision it claims to repeat. A stored label cannot drift that way.
  - This is a defect on the unmerged branch, for EMBED's row.
- **A reader that needs the image's own value at a singular joint:** yes, the enclosure certificate. It is served by keeping `arriving` and `entering` (point 1), not by leaving the point off the line.
- **A kind the label cannot say:** none found. `Singular` collapses which locus, horn side, side or corner into a bare bool, so the label strictly refines it. A joint at a side's point that walks no side is labelled none and classified like any other joint: `Corner`, `InRun` and so on.
- **Which item owns it:** EMBED's parked branch and this fork touch the same accessor. Whichever item builds `Lift::joints`'s kinds should read the label, so the label should land first or in the same item. Sequencing is yours.

For Ev unchanged except, after answer A's "What it makes true" bullet, add: "A joint's whole reading (its point, both images' own values there, and its kind, which the embedding certificate reads) takes its kind and the line from the same stored label, at no band; the images' own values stay readable beside the point."
