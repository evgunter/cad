Delta read of c85ca5563 (ec7b98aee..c85ca5563, with the merge read by remerge-diff).

**Verdict: merge after two named fixes, D1 and D2.** Both are small. Everything else I tried held.

Rows: `ux/group-pick-reviewer-tests` @ 007805f4c, one commit on your head. Its three new rows are red there, two for D1 and one for D2.

## To fix
**D1. MAJOR (sure): the camera goes back to a copy that is gone.** `app.rs` `follow_the_edited`. This is the one I sent earlier.
- Group at x = 0.3 m, member open. Set "into:" to the world, which is the road the panel's own words name, then close: the viewport is empty. Deleting the group's copy while the member is open does the same.
- Fix: move the target by where the member is drawn in the new picture less where it was drawn in the old one, and by nothing where the way back no longer draws it.
- Rows: `closing_a_member_taken_out_of_its_group_keeps_it_in_view`, `deleting_the_groups_copy_keeps_its_open_member_in_view`.

**D2. should-fix (sure): "Into" is a button where it breaks the product.** `session.rs` `tried`.
- The placement is in the product and its mate is picked on a body in another space. "Into" is drawn, with "leaves the product reading a body outside the world" under it. After the press the product has a fault (`ProductOutsideWorld`) it did not have before.
- By your ruling this is no button, but a road said in words with its cost. `tried` looks only at nodes that lose their value, and the product is no node.
- Row: `into_is_no_press_where_it_breaks_the_product`.

## Your six
1. **M1: held while the group stands, broken by D1 otherwise.** Moved, turned, nested, and nested and turned: the member's middle is at the same screen point to 1e-14 on opening, and there again after each of three closes and reopens. A member of two groups, picked on the second group's copy, follows from that copy, from Properties and from the Place tool's question. An undo that brings the group back brings the view back. A new document opened meanwhile resets the camera.
2. **M2: held.** I rested on both offers, a "leaves" line, "add a mate", Close and Discard, through a rename and through a deletion that removes part of the "leaves" line. Each stayed under the pointer; only its own words changed. "Into" had no "leaves" line in these scenes, so I did not rest on that one.
3. **Buttons: held but for D2.** For an extrude, a fillet, a body in a union, in a group and in a placed group, and one with a copy already in the world: every button drawn was one state, left nothing held or red, and one undo restored the document exactly.
   - S2: none of the three cases offers "Into" now, and each says its own refusal.
   - A union in the world reading the copy: no "Into", and the words name the union.
   - S3: it now says the mate can be struck out, and gives both refusals. Neither is a false step.
4. **Selection: held.** With a path loop pending in a selected profile, "Place here" landed, and both the selection and the outline stayed. The next undo takes the pending outline first, which is the existing rule. Without an outline, the selection is the same after the press, its undo and its redo, for both offers. `selects_what_it_makes` says so in code and doc; the README does not (N1).
5. **S5 and S6: held.** With two groups the member is drawn and neither group's copy is. A datum mated to the group's copy, picked in the graph, is said and seats nothing.
6. **The reworded rows: yes, all three still answer the fault.** "Leaves nothing in" went with the words it checked. The broken-group row now asserts no button and the exact cost, and then makes the change by hand to show the cost is true. The unquoted label changes nothing.

## Nits
- **N1** (sure). `README.md` ~2420 lists what keeps the selection as the finding's act and Place. "Place here" is a third.
- **N2** (sure). Where nothing can be pressed, S3's panel shows two long refusals, plus the pending line, which nearly repeats the first. The "Into" one advises "place one body into the other's space", and the line below it says that was refused. It is true, but heavy.

## Not run
Full suites and the gate, as you asked. I took the cost figures as given. I did not compare D1 with main. After the fixes I need only see the diff and those three rows green.
