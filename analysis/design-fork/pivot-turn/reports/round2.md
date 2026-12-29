# Round 2: what is refused, and what is reported

You each reported apart. All three first reports are here: `A-1.md`, `B-1.md`, `C-1.md`, in the folder of this file. Read the two that are not yours in full.

**Where you met.** Once the axis is held, a second pair of flats says a turn, by the way it faces, and how far it stands from the axis is never read. A pivot so finished is a frame, an axis so finished is a flag, and a flag with an axis is a frame. No other mate, no measured `spin`.

**Where you did not.**

1. **What becomes of the part of a second pair that the one mate does not hold?** A and B keep the check that a finer mate is written only where it holds both pairs, and make the flats a pair that claims less (a direction). C drops the check: the first pair is held, the second is read for what is open, and the rest is shown on the row. So they answer differently for: flats whose angles to the axis differ as they are picked; a flag and then a hole at another distance from the side; and a plane mate that is given as such, from Python or picked first.
2. **What the document says of the second pose.** A direction (a plane's normal by its role), or a plane that a construction reads for the way it faces. Is that a difference in the document's meaning, or only in spelling?
3. **One construction or two.** A cut that also takes a direction, or a second construction beside the cut.
4. **Which of the two turns a new pair opens in**: by each flat's signed distance from the axis (A, B), or by the editor's present rule for a second pair (C). B says the present rule puts a D-shaped shaft in its hub half a turn wrong. That rule since PR 11297 is `level_is_inside` in `crates/viewer/src/placement/pairs.rs`: level, unless level would make the two faces share area, that is, put one part in the other. Check which of you is right.

C also reports that the tree refuses, as a pair is made, a state that it accepts and reports when an edit brings it about, and that no ruling of Ev's stands behind the check. Check both against the tree and PR 10787 before you lean on them.

Weigh each answer for the final state, for a person who picks and for one who writes Python. Say what you now recommend on each of the four, what moved you and what did not, and for anything still split, the strongest argument on each side in two or three sentences. Where another's wording of the DESIGN clause is better than yours, say whose you would take, and give the wording whole.

The rules of the first round hold: change and build nothing in the tree, read nothing under `analysis/`, name no model. At most 80 lines. Your final message is the whole report.
