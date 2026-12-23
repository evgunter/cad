**Branch:** `ux/part-version`. **Rows**, one PR, in this order. All are under `work/ux/`; if one is not on main yet, it is on `origin/ux/orchestrator`.

1. `an-assembly-opened-after-its-part-changed-says-nothing` (P1)
2. `a-clicked-face-of-an-added-part-is-said-as-not-in-this-document` (P2), with its sibling `work/chrome/a-parts-names-read-at-a-colliding-id-attribute-to-a-host-feature.md` (P2)
3. `a-part-served-from-its-kept-version-is-silent-that-its-file-is-gone` (P2)
4. `an-added-part-is-drawn-partly-outside-the-window` (P3)

**Rows 1 and 3** are one question: what a person is told of a part whose own file no longer says what the assembly draws. Say it where a person looks without having to select anything, in one voice:
- the pinned version is still what is drawn until the person accepts another. That is ratified (`crates/viewer/README.md`, "An instance wears `↻`"), and stays;
- it names the part and how many copies there are, and it carries the button that acts (`Accept updated version …`). One part with four copies is said once;
- find the voice it belongs in: the strip, or the checks (`crates/viewer/src/pane/checks.rs`, the `checks:` badge). README says what each of them is for. A part with a newer version is no fault of the document, so it does not read as one. A part whose file is gone or damaged may be. `ux/requirement-broken` is changing the badge now, and puts broken requirements first: read its branch, and leave its order alone;
- the folder is read at the moments that the README lists. Do not add one without saying so in the PR.

**Row 2.** A click on a face of a copy says the copy first, and then the face in the part's own words, where the part is at hand. The pane shows the copy's own rows and its Delete. The chrome row says the same ids can exist in this document, so the reading has to know whose document a name belongs to, and not look whether an id happens to be found. That is the class: sweep every reader that says a name (hovers, pick lists, refusals, the seat words of a mate) and list each. An instance of an assembly that holds instances of its own is part of it. The chrome row is yours for this: move it with `git mv` into `work/ux/` in your PR (`work/README.md`, "Claiming moves the file").

**Row 4.** Something just added shows whole. The camera moves only if it would not, and then only as far as it must. README has the rules for when the camera may move by itself: read them first, and if one is against this, leave the row and tell me.

`ux/mate-sense` has the placement editor, and the names of the spaces that two added parts stand in. Leave those.
