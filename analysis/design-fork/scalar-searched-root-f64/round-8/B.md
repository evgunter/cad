I sign all four edits. Edit 2 needs one clause fixed (below), and none of the seven body items is wrong.

- **Edit 1: signed.** I checked "today, a monotone piece whose ends read past the band". On main the walk cuts a piece where a share first reads past the band ("the first share definitely past the band answers, and which one answers is where the piece is cut", `walk.rs`). A piece that ends at a span end within the band is the end case, which edit 2's end question handles.
- **Edit 2: signed, with one clause amended.** In "since the curve between the two stays within the band", "the two" points back to the root and the feature, so it reads as the wrong pair.
  - Replacement: "since the curve between the stored number and the root stays within the band, and so cannot pass the feature without meeting it."
  - Why: the same-side argument concerns the stored number and the root, not the root and the feature.
- **Edit 3: signed.**
- **Edit 4: signed.** "Bounds which number was drawn" matches DL5.2's "how far another admissible candidate could lie from it".
- **Not edited: no objection.** I would have added a clause on how two solved corners are compared. It is filed as owed and Ev is told, which is enough.

**Body items: none is wrong.** Two could be stated more precisely:
- **The new refusal zone is right.** The curve passes the edge at the root's distance along the curve times the sine. So the edge reads as a meeting within ε ÷ sine, apart beyond Kε ÷ sine, and refuses in between. Today that gap is ε to Kε for a steep crossing. Ev should get one number: at sine 1e-3 and the default ε, roots 1 to 10 µm from an edge refuse where they read "inside" today.
- **The vertex moves to the meeting: right.** Add the size: up to ε ÷ sine along the curve, which is 0.5 µm on #8145's example at the default ε. The meeting is itself a searched root, under the same "which root" rule.
- **"Feet are not covered": right.** Ev should also know what it leaves in place: #9203's foot keeps its steep/shallow pose and band stretch (the "yes" form) until feet are decided.

I checked the edits against `walk.rs` and DL5.2 on main, and did not re-run anything.
