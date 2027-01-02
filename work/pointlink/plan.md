# POINTLINK: the plan

An orchestrator holds the track. Live state is the tail of `work/pointlink/log.md` and the item files beside this plan.

The branch prefix is **`pointlink/`**. The away-channel tag is `(POINTLINK orchestrator)`.

## Read first

- `git show 606c565d19e1bd938270b316c536968483d33789:probe/briefs/design/what-a-point-holds-decision.md`
  (branch `boxfinish/briefs`): the decision and its six steps. The two
  designers' second reports are beside it.
- `crates/topo/src/link/README.md`.

## Slate

Steps 1 and the first half of 2 are on main (PRs 11848, 11877). BOXFINISH
lands the split's half of 3 (PR 11970). PR 11904, for the second half of 2,
closes unmerged, since a boolean divides such a face at its output now (PR
12180), and nothing here waits for it: `arc::common` is on main.
**Start on the P0 row from 11970's next head, without waiting for its
merge.**

1. `a-corner-is-divided-by-a-direction-that-the-kernel-draws` (P0): the
   Boolean's half of step 3, as two PRs, each a dual review under letter H
   (logged by BOXFINISH, 2026-12-28 02:13Z).
   - **The pierce** (a corner against a face). `build_sectors` takes the
     undivided star, and the sides come from `corner_pass::sides_passed`. At
     an apex the split's extremal rulings, lifted to the root, take
     `refine`'s place. It deletes `Around::plane` and the pierce's entries
     that hold a drawn direction. `section_span` with `DividerSection`,
     `bisector_zero_refusal` and `clear_dividers` have readers in vertex
     against vertex too, and go with it. Before the first line of code,
     get the readings of its rows by run: a row that shows no reading stops
     that part.
   - **Vertex against vertex** (`pair_search` corner against corner): one
     record for each shared ray, and the glue `arc::common` for
     `bounds_overlap`. The filters of `Pinches` go only once a drawn count
     shows the same table in both directions. The walk's bisectors and
     quarters go (`star/place.rs`, `Star::walk`, `Star::refine`). Run the six
     seeds of `two-boxes-certify-over-a-member-whose-enters-read-has-another-sign`
     on it, and see whether 617 also needs `face_run`'s pick gone.
   - Its count of readers: 46 rows cross planes, 12 read a side, 33 are
     tangent or riding. A corner's record has to carry the ray and the two
     sides at it (`find_on_record`, `twins` and `recl_edges` key by them).
   - **From the lane that did the split's half** (2026-12-28):
     - No row has its reading by run yet. What stands is by class: with the
       pierce's order turned down, which reading each red row asked for. The
       lists are `probe/pierce/{crossing,tangent-side-read,tangent-riding}.reds`
       at `08f78639c9c` (branch `boxfinish/probe-whole-corners-body`), counted
       on 28a61885dc5 over `topo`, `sweep` and `editor-core`. Of the 12 that
       read a side, 6 are unit rows.
     - How two bent walls part was built for PR 11970 and taken out of it. When
       it comes back, take the plain difference of the two forms, since
       `product / farther` rounds at the square of the bends. Rods of one
       radius with axes 3e-9 to 1e-8 apart must read as crossing.
     - An edge is in the plane over its own length alone. Its bearing at a
       longer reach says too much where the edge is short, and refuses where
       it runs along the plane's line. Ask first whether its end is on that
       line, in the face, and ask a curved wall at every such edge.
     - `arc::line_on` reads side and sweep at one reach, so by reading it can
       only refuse too much. No pose shows it.
2. `a-links-least-is-asked-of-an-edge-alone`, and
   `a-corner-of-a-divided-face-refuses-where-a-solid-meets-it`. Neither waits
   for the P0.
3. Behind the P0: the tilted cut, the edge-face red, and the two boxes.
   `a-blocks-corner-on-a-balls-seam-ends-as-a-kernel-defect-or-loses-a-name`
   (P1) does not wait for the P0's code, but its cause may lie in the cone
   that vertex against vertex replaces. Trace it first, and let the trace say
   whether it goes ahead or behind.
4. Step 4, `a-run-between-two-vertices-at-one-point-is-refused`, is open: the
   row now has a pose with no face that touches itself, two solids of one
   operand with a vertex each at the point. Two pierces there tie, and each
   tie rests on the other. It reads the pierce's runs, so it is built after
   the P0's pierce.
5. Steps 5 and 6: `the-check-at-rest-cuts-a-point-by-directions-of-its-own`
   and `what-two-solids-share-at-a-point-is-recorded-sign-by-sign`.

Each step takes its own part out of DESIGN's *Not yet*.
PR 11988 files `an-arcs-turn-at-a-corner-is-read-over-its-whole-reach` (P1)
here.

## Tail

The P2 to P4 rows. A lane takes them when it is idle.
