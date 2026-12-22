**Branch:** `ux/web-files`. **Row (P1):** `work/ux/the-web-viewer-cannot-hand-out-the-file-it-makes.md`.

The browser build cannot save, copy or open a document, so nothing made there can leave the tab.

- Build three doors on wasm32: **Save As…** downloads the document as a `.pncad` file; **Copy document** puts the same text on the clipboard; **Open…** reads a file the person chooses. The native build is unchanged, and the greyed reasons on wasm32 go where a door now exists.
- **What a download holds is yours to settle, and to say on the button.** Find out what a `.pncad` head needs to load on its own, and whether anything it pins is lost without the history beside it. If a head alone loads whole, download the head. If something would be lost, the person is told what before the download, not after. Tell me what you found.
- A downloaded file must open again and be the same document: test the round trip through the real save and load paths, byte for byte where the format promises it.
- A document that uses other files' parts cannot find them in a browser. The refusal says that in words that fit a browser, which also answers `no-file-part-recourse-names-a-save-the-browser-build-lacks` (the chrome program's row: say so in the PR and leave its closing to me).
- An opened file is untrusted input: a wrong or damaged file is refused with the native build's own words, and nothing already open is lost. Opening over unsaved work asks, as the native build does.
- Update `crates/viewer/README.md`'s "known-absent by design" paragraph. Build and test the wasm32 target the way CI does, and drive the built page in the pre-installed Chromium: make a part, download it, open it again.
