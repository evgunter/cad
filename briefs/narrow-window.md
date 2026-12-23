**Branch:** `ux/narrow-window`. **Rows**, one PR, in this order:

1. `work/ux/the-checks-window-clips-its-findings-in-a-narrow-window.md` (P3)
2. `work/ux/a-file-dropped-on-the-browser-page-is-swallowed.md` (P3)
3. `work/ux/the-unit-picker-says-mixed.md` (P3)

Start from main now. PRs 10087, 10098 and 10092 land within the hour, and touch `app.rs`, `pane/properties.rs`, `pane/profile.rs` and `widgets.rs`: merge main once I say that they have.

**Row 1.** The class is a window or a pane that lays its words out at a width it does not have. Drive every floating window, and each pane, at 360, 480 and 760 points wide on a document with long names and with findings, and list what is cut. What is cut and is one rule is fixed by that rule; the README names the homes that exist (`widgets::message`, `floating_window_room`). The product door's button in the row is one of these. A pane that a person has made narrow by hand may scroll or cut a value, but must not hide what a button does.

**Row 2.** A drop is **Open…** by another door, on the page and on the desktop. It asks before it loses work (`app::leave`), and refuses in the same words. Decide what more than one file dropped at once does, and a file that is no document: say it, and never do nothing. While a file is held over the window, a person should see that a drop does something; keep that to one sentence over the picture. The browser half has to be tried on a real page: how `web-files` did it is in PR 9804's body.

**Row 3.** What a person wants to know is which unit each number is in, where they read it. Look at the row in a picture before you choose, and prefer the answer in which nothing has to be hovered. `work/ux/a-landed-path-row-holds-two-units.md` is the neighbour: if the same change closes it, take it, and if not leave it.

This needs one full review.
