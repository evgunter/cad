# Running the viewer

```sh
cargo run -p viewer --features app -- [document.pncad]
```

With no path it opens on an empty untitled document, what **New…**
gives — except that New… names it, and the toolbar shows that name
until a save gives the document a file. The optional path is opened at startup through the same typed `Open`
operation the dialog feeds — and it is the only way to open a document
on a system with no file-chooser backend (below).

**Two documents share this page.** Everything down to *Architecture* is
about RUNNING the viewer — mouse bindings, the file-chooser and font
prerequisites a Linux or WSL desktop needs, headless operation, the
browser spike — and it is the tenth of the page a user wants.
*Architecture* and everything after it is the crate's implementation
record: what the code does and why it is arranged this way, for changing
it rather than using it. The ratified plan that record answers to is
[`GUI-DESIGN.md`](GUI-DESIGN.md) beside it.

## Mouse bindings

| Gesture | Action |
| --- | --- |
| Middle drag | orbit |
| Alt + left drag | orbit |
| Right drag | pan |
| Shift + middle drag | pan |
| Scroll | zoom |
| Pinch | zoom |
| Left click | select what is under the pointer |
| Hover | highlight what is under the pointer |

The running viewer shows this table from the toolbar's **Controls**
button. Both are the rows of `InputMap::DEFAULT.bindings`
(`src/input.rs`), the table the input mapper itself reads: the window
draws them, and `tests/controls_guide.rs` holds this page's copy to
them, so neither can name a binding the viewport does not honour.

Selecting picks a face, edge or vertex, or a profile by its drawn
outline, and feeds the placement editor's picks. A modifier key a row does not
name does not change what its gesture does (`input::Held::met_by`), and
of two rows a drag fits, the one naming more keys is the one it means.

**The wheel's modifiers are not in the table.** The toolkit adapter
decides them before the table is asked (`pane/viewport.rs`,
`configure_input` and `scroll_event`, with the rows beside them that
hold it): a wheel turned with ctrl, ⌘ or alt held reaches the table as
a plain scroll, and one turned with shift held is a sideways scroll,
which is no gesture here.

**A pinch zooms** with the model's apparent size following the
fingers: a trackpad pinch where the
platform reports one as a gesture (macOS and iOS through winit, and a
browser through the web backend), and a touchscreen pinch. A platform
that turns a pinch into a ctrl+wheel instead hands the viewer a scroll,
which zooms at the scroll rate — by that mechanism, what a Windows
precision touchpad's pinch would be.

A drag no row names moves nothing. Moving a body's space is not a
viewport drag either: the free-move probe is the typed
x/y/z fields in the selected body's display section of the Properties
panel (display-only, in the working length unit).

**The working notation.** A value nobody wrote — a driven slot's
`= value`, a measure's row, both numbers of an assertion's verdict, the
camera readout, the display δ and the free-move probe — reads in one
per-person length unit and angle unit, metres and `pi rad` until you
pick others. The creation forms' unit pickers set it, and it is kept in
the preferences file as `[notation] length` and `angle`, by unit
symbol; it is never written into a document. A literal you wrote reads
in the unit it was written in.

A value typed at a slot — a number, or a written quantity like
`5 mm` — gives the slot a new variable of its own, whatever it read
before. When other variables of the same kind hold the same value, the
slot's doors line says `same value as` beside a menu naming each one,
so the offer moves no row. A lone `0` is the constant zero, not a
variable: typing it draws no offer, and a default `0` is never the one
offered (GUI-DESIGN G4). Clicking a named
one makes the slot read it, as one undoable edit. Clicking an unnamed
one opens an empty name field instead, because a variable two slots
share has a name. Typing a name and pressing **Name** or Enter names the
variable and makes the slot read it, as one undo step. **keep
separate** keeps the typed value distinct. A slot reading a shared
variable is driven by it: a drag there is refused, naming the
variable, and a value typed there makes it its own again. A
slot whose variable has no name has **name…** behind its `…`, which
opens an empty field, which takes the keyboard as it opens; nothing is
stored until you type a name and press **Name** or Enter. Text a slot's
field refuses stays in the field, with why said under it — an unknown
unit names the units the value takes — until the next entry lands or
Escape puts back the value the document holds.

In the Variables pane, every named variable, and every index named
or not, is a row of the document-variables list, and the row is where
it is edited:
`[ t = 20 ] [ length ] [ mm ]` — its value field, its dimension and the
unit its value is written in — with its `range…` door behind its `…`. A
defined variable's field says its formula and what it reads,
`[ w = 2 * t = 40 mm ]`, and takes a new formula or a value; an index's
row is its count, `[ count of k = 3 ]`. A variable's dimension is fixed
when it is declared, so the dimension picker shows every other
dimension disabled, saying why. A click into a row's field selects its
variable, which lights what it moves in the viewport. An **edit t**
door under a slot driven by `t` scrolls to `t`'s row and puts the
cursor in its field; it does not change the selection. A slot reading
a variable the document no longer declares says so in place of the
door.

The list ends with **New variable…**, which opens the add-variable
form (name + dimension), saying under it what **Create variable**
still waits for. The variable is created at zero, in the working
notation's unit, and its row takes the cursor for the value. An
expression that names an undeclared variable refuses typed, and the
refusal offers to create it — the form opened and prefilled, with the
dimension left as your pick.

Each surface has one scope. A one-line menu bar under
the toolbar (**Add**, **Combine**, **Reshape**, **Assemble**,
**Require**) lists everything that can be made, always, and never
wraps. An entry that cannot apply now is greyed and its hover says
what it waits for: **Extrude** and **Revolve** wait for a selected
profile with a loop.

**The Properties pane edits one thing at a time.** A click in the
picture or the graph has one reader. While a tool is open the tool reads
it, and the tool is what the pane edits; with no tool open the selection
is. What the pane edits is one value, derived from the open tool and the
selection and never stored, and the pane draws by matching on it, so two
editors have nowhere to be drawn. Today's means: with a tool open the
pane draws the tool alone (its prompt, its picks, its values, Commit
where it has one, and its way out), and the form that draws a profile on
a face is such a tool. The one thing drawn under it is a failure: where
the selected node failed, its name and its whole failure, with the
offers that failure carries, because this pane is the only place a
failure is read in full (GUI-DESIGN G6). Closing a tool leaves the
selection as it stands, and a commit selects what it made. An editor
left while it holds an unfinished draft lets the draft go and says so.

With no tool open the pane is the selected node's, top to bottom: its
name, renamed in place, its status and **Delete**; the acts that take it
(**Extrude**, **Revolve**, **Add to the product**), enabled only while they would
produce something and reading the same admission as the menu bar; the
node's own values; then, folded, **Reads / read by** and **Display**
(shown, the free-move probe). What edits a node is one value,
`EditSurface` (`Slots`, `Profile`, `Placement` or `Nothing`), which the
inspector draws by matching on; `Nothing` is the only arm that says
the node carries no parameters. The document's variables are the
**Variables** pane, docked under the inspector with its own scroll and
sized to its rows up to a cap, as the recipe graph's pane is; it does
not move when the selection changes.

A value is one row, `distance [10 mm] …`: the unit is part of what the
field shows and takes. Its doors (name its variable, set a range, pick
a unit) sit behind the `…`, which a right-click on the field also
opens. A door that has not been used draws nothing; one that has
shows its state on the row (`= t`, `5..20 mm`). A profile's path is
one row per step, `☰ 1  line to  [10 mm] [0 mm]`. The verb is the
viewer's phrase for it at that row's tip (one exhaustive match on
`profile::Verb`; `at` reads "start at" only where it starts the chain),
and the verb menu shows each verb's sentence beside it. The handle
drags the step to another row, or opens a menu: insert a step after,
remove it, move it a place earlier or later, and each field's doors.
A move is greyed, with why, exactly when the moved path would build
fewer of its steps than the path does: a move that repairs an order is
offered, and one past the path's first refused step cannot be judged
and is offered too. Moves are judged one at a time, so a reorder that
passes through a worse order on its way to a better one is greyed at
that move; remove the step and insert it where it goes instead.

A row shown as written has no step of its own to replay: its lowered
form depends on the pen of the rows before it. A move touching it, or
any row after it, is left to the draft's own refusal. A move before it
is judged in two halves. What the path builds now is read off the
landed run, which replays the whole path: the step its evaluation
refuses, capped by what the rows before the written one build as an
open path. Reading it replays nothing. While the draft is ahead of its
run (an edit not landed yet, or a run owed), it counts no steps, so no
such move is greyed until the run lands. What the moved path builds is
the open replay of the moved rows before the written one. That count
is never less than what the whole moved path builds:
- a refusal the open replay raises before its last row is the whole
  path's too;
- a step left pending on the rows after them is counted taken (a
  fillet whose arrival the written row ends);
- so is a geometric refusal raised by their last row, which the row
  after may settle (a cusp's leg, doubling back until the next leg
  takes it off).

So a greyed move always builds less than the path does: what the moved
path builds ≤ its open count < what the path builds now. The moves let
through that still break the path are the breaks the open replay
cannot see:
- at or past the written row;
- at a fillet the rows from the written one on decide;
- at a refusal the written row or a later step raises, though it names
  an earlier step;
- at or past where the rows before already stop;
- at the last row before the written one, where its own geometric
  refusal is one the open replay cannot tell from one the written row
  settles. Measured once, at `b6cc8740d`, over the corpus of
  `reviewer5_every_let_through_before_a_written_row_is_a_disclosed_class`:
  2 of 55,309 moves, each a `line to` doubling straight back over the
  leg before it.

Each step's number
is drawn in the viewport at its own point; clicking a segment of the
edited profile opens that step's row with the keyboard in its first
field, and the step being edited, or the row under the pointer, is
lit over its segments. A chain refused part-way is numbered only where
the steps it draws can be mapped, and a click elsewhere on it opens no
row. A profile with a step that runs against a trace or a written
coordinate is drawn by its evaluation, not by the editor, so none of
its loops is numbered or opens a row from a click. One `written in` row heads the editor and says what a bare number
typed there is read as.

**Extrude** and **Revolve** each insert their node at default values,
labelled "Extrude N" or "Revolve N", and select it, so its values in
the inspector are where its distance, or its axis point, heading and
angle, are written — as a number or as a formula over variables. A
revolve's default axis runs along the profile's +y, at least one
profile-width clear of its left side and rounded outward to a round
number in the working unit, so every profile with loops revolves into
a ring. The axis is read off the profile as the current document
evaluates it: while that evaluation is outstanding, or for a profile
with no loops, **Revolve** is disabled and its hover says why. A value
written later that makes the revolve refuse shows on its badge. The
toolbar's **Cancel drag** and **Cancel free-move** are there only
while their gesture is in flight.

In the recipe graph, an instance whose part's file holds another
version than the one it pins wears `↻` and says **its file holds
another version** on hover,
and its status in the Properties pane offers **Accept updated
version**: every instance of that
part moves onto that version, as one undoable edit. The session reads
the document's folder when it opens or saves the document, when the
Add part chooser opens and at its **Rescan**, at the **Re-evaluate**
offered after a canceled run, and each time an instance is added or
an accept is made: a new instance pins the version its file holds
then, and an accept moves onto it. A change made to a part while the
assembly is open shows at the next of those, or as soon as an
evaluation finds a part's file disagreeing with the read, which reads
the folder again. Results are
kept per reference, not per file, so until the accept the session
goes on drawing the version an instance pins.

## Troubleshooting

**Open…/Save As… need a file-chooser backend.** The dialogs go through
`rfd`, whose Linux backends are the XDG desktop portal
(`xdg-desktop-portal` plus a frontend for your desktop) or a `zenity`
binary. WSL distros ship neither. The app probes at startup: with
confidently none (no `zenity` on PATH, no D-Bus session bus) the
Open/Save As buttons, and Save for a document with no file yet, are
disabled with the reason as their tooltip.
`apt install zenity` (or a portal) fixes it, and the command-line
document argument needs no dialog at all. The probe's portal arm is only
a hint: a session bus *without* a working portal frontend still makes an
attempted dialog return the same silent nothing a cancel does (`rfd`
cannot tell the two apart), so a plausibly-present backend that never
shows a dialog reads as quiet cancels — install `zenity`.

**Where the dialogs open.** Open…, Save As…, and Save for a document
with no file yet, start at the first of
three directories that still exists: the current document's, the one
the last dialog returned a path in (kept in the preferences file as
`[files] last_dir`), and the directory the viewer was launched from
(`frame::dialog_dir`). The portal is handed that directory; `rfd`'s
zenity fallback is not, and opens at the launch directory, its own
default. `xdg-desktop-portal` 1.6 honours the directory for Save As…
but shows its "Recent" view for Open….

**Dialog opens but every character is a box with tiny hex digits.**
Pango cannot shape the font fontconfig matched. Diagnose with
`fc-match sans` — if it names a `.pfb` (a PostScript Type 1 font, e.g.
Nimbus Sans L from the legacy URW set), Pango dropped Type 1 support and
renders hex boxes with no warning. On aged WSL images the usual root
cause is that the DejaVu files are MISSING ON DISK while dpkg still
claims `fonts-dejavu-core` is installed (plain `apt install` refuses with
"already installed"):

```sh
sudo apt install --reinstall fonts-dejavu-core && fc-cache -f
```

then verify `fc-match sans` answers DejaVu Sans. A stale
`~/.cache/fontconfig` can also pin an old match —
`rm -rf ~/.cache/fontconfig && fc-cache -f` is the no-sudo variant to try
first. The viewer itself is unaffected; egui bundles its own fonts, and
only the GTK/zenity dialog needs the system set.

**Window won't resize horizontally under WSLg.** WSLg presents Wayland
windows through an RDP RAIL shell whose client-side-decoration
negotiation breaks horizontal resizing. The viewer detects WSL
(`WSL_DISTRO_NAME`/`WSL_INTEROP`) and prefers the X11/XWayland backend
automatically; non-WSL environments are untouched. On a build without
that preference the manual equivalent is:

```sh
WAYLAND_DISPLAY= cargo run -p viewer --features app
```

## Driving it by label (scripted)

`viewer::app::drive::Driver` is the whole app in an egui context with
no window and no graphics device: it clicks, types, drags and presses
keys the way a person at the window does, finds a control by the
label painted on it, and reads the screen back as the text each frame
painted and where. Everything but pixel painting is the real app —
the viewport pane still folds the pointer into camera operations and
ray picks — and `Driver::picture` paints too when asked: it renders
the last frame offscreen, chrome and viewport, on a device the caller
hands it (`drive::picture_device` opens the one the app would get).
The `drive` example runs it from a script:

```sh
cargo run --release -p viewer --features app --example drive -- script.txt
```

```text
click "Add feature"
click "New profile"
click "Add rectangle loop"
dump
picture shot.png
```

The command set is in the example's header. Two doors are not the
window's: a driven app has no file dialog (Open… and Save As… are
disabled as on a box with no chooser), so the script's `open` and
`save` perform what those buttons end in; and it reads and writes a
preferences file of its own, never the preferences of the person
running it. It sits behind the crate's `test-support` feature, which
`tests/` and the examples have and the shipped binary does not.

## Driving it with no display (headless)

The whole application runs on a virtual X server with a software Vulkan
rasteriser — window, dialog, GPU picking and all. `tests/` is where the
interaction layer belongs and this is not a substitute for it; what only
this can do is **look at what the app actually draws** and **run two
builds of the app in one environment**.

```sh
apt-get install -y libxkbcommon-x11-0 mesa-vulkan-drivers libegl1 \
                   libgl1-mesa-dri zenity xdotool imagemagick xvfb

Xvfb :99 -screen 0 1400x900x24 &
export DISPLAY=:99
cargo run --release -p viewer --features app -- document.pncad
import -window root shot.png            # -crop WxH+X+Y +repage to trim
xdotool mousemove 95 11 click 1         # read coordinates off a screenshot
```

Each package earns its line. Without `libxkbcommon-x11-0` winit panics
before the window exists (`Library libxkbcommon-x11.so could not be
loaded`). `mesa-vulkan-drivers` supplies lavapipe, the software ICD wgpu
lands on — **`WGPU_BACKEND=gl` is a dead end**, refusing with
`CreateSurfaceError(Hal(FailedToCreateSurfaceForAnyBackend({})))`, while
Vulkan needs no environment variable once the ICD is installed. Without
`zenity` the chooser probe reports `Absent` and disables Open…/Save As…
(and Save for a document with no file), so everything but the dialog still works. The `libEGL warning: DRI3
error` lines on stderr are noise.

**Build `--release`.** In a debug build tessellation and BVH index build
take minutes, which is indistinguishable from a hang.

Interaction notes:

- **`pkill -f 'target/release/viewer'` kills the invoking shell**, whose
  own command line contains that string. Use `pkill -x viewer`.
- The file dialog is a separate window and is slow to appear; a fixed
  `sleep` before typing races it. Poll for the window instead.
- In the dialog, `ctrl+l` then a path NAVIGATES, and Return on a
  directory navigates rather than confirming — click the file row, then
  OK.
- While the dialog is up the app is genuinely frozen: `rfd`'s blocking
  call stalls the frame loop mid-`ui()`. Expected, not a bug.
- An apparent hang is worth a `gdb -p <pid> -batch -ex "thread apply all
  bt"` early. `top` reporting 0% CPU is an artifact of a single-sample
  read and is not evidence of blocking.

To TIME an interaction reproducibly, hash a crop of the region that will
change and poll it, jiggling the pointer to force a repaint:

```sh
BASE=$(import -window root -crop 300x40+845+45 png:- | md5sum)
```

**What it is not good for.** Rendering is on the CPU, so wall-clock
readings mean something for the CPU-bound work (evaluation,
tessellation, index build) and mislead for anything GPU-bound. And it is
not CI: the packages are an install, and the timings are noisy.

## Running it in a browser (spike — compile/link only)

```sh
cargo install wasm-bindgen-cli --version "$(awk '/^name = "wasm-bindgen"$/ { getline; gsub(/[",]/, ""); print $3; exit }' Cargo.lock)"
rustup target add wasm32-unknown-unknown
local-scripts/serve-wasm.sh          # prints the URL to open on the phone
```

The single-threaded browser lane — the *named fallback* to the
threaded web lane (GUI-5, banked). Nothing here needs a nightly
toolchain, `-Zbuild-std`, `wasm-bindgen-rayon`, or cross-origin
isolation; the pinned stable toolchain builds it as it stands.

**It has been built and linked, and nothing beyond that is verified** —
no first light on real hardware. The per-PR gate does not link it:
ci.yml's viewer row runs wasm32 clippy, which type-checks the entry
point and stops there, so a dependency bump can break the link with
every PR check green.

**A hosted copy** is published to GitHub Pages once a day by
`.github/workflows/pages.yml`, built from main with the same command as
`local-scripts/serve-wasm.sh`, at <https://evgunter.github.io/cad/>. That workflow is
the one place the browser build is linked in CI, so a link break turns
it red rather than the nightly. Pages serves over https, which is a
secure context, so a browser with WebGPU gets the WebGPU path there,
where the script's plain-http LAN server only ever reaches WebGL2.

Four things are known-absent by design:

- **No folder.** The browser build links no `rfd` and keeps nothing
  between visits, so a document has no file beside it: files are HANDED
  over instead (*Files in a browser*, below). What only a folder can
  hold is absent: parts of other documents (`Refusal::NoFile`, in
  `platform::Folders::None`'s words), the undo history a native save
  keeps, and the saved view positions. A store the browser keeps
  (OPFS) is the story GUI-5 owns.
- **No touch orbit or pan.** A pinch zooms — a touchscreen's, and a
  trackpad's the browser reports as a gesture, through
  `ViewportEvent::Pinch` — but every drag row of the table
  (`input::Binding::Drag`) names a mouse button, and a phone has none. egui delivers the touch events and `Context::multi_touch`
  is there, but only its zoom is consumed, so orbiting and panning are
  unreachable on a phone until a touch vocabulary for them lands.
  `InputMap::map` is a pure `ViewportEvent → CameraOp` function, so
  that work is headless-testable.
- **No phone layout.** `initial_layout` splits viewport-beside-panels
  horizontally at a 1280×800 design size. On a ~390 px viewport the
  four-pane dock is unusable; the panes scroll, which is not the same as
  fitting.
- **No id-pass cross-check.** The GPU id pass reads its answer back
  by waiting on the device, and a browser's WebGPU cannot be waited
  on, so every query came back unanswered and its fault flickered the
  toolbar's status line on every pointer move. The browser build asks
  it nothing (`gpu::ID_PASS_ASKED`). Picking is the ray path's either
  way; only the check that the GPU agrees with it is gone.

**Files in a browser.** Where a page hands files over
(`ViewerApp::page`, a `page::PageFiles`; `app::page::of_this_build` answers
it on wasm32 and nothing elsewhere), four controls differ from the
desktop's. That page is the one answer to "is this a browser?":
`ViewerApp::go_through` is its only writer and gives the session the
matching `platform::Folders`, so a part is refused in the browser's words
exactly where the controls are the browser's.

- **Save As…** and **Save** download the document as `.pncad`: the text
  a save writes as the document's file (`docio::text`), byte for byte.
  That file loads whole by itself (GQ3: a head never depends on its
  history). The undo history and the view's free moves are not in it, and
  the button's hover says so before the click, naming only the ones the
  document has. A browser reports only that it took the download, not
  that the person has the file, so the document is then held as
  `session::Kept::Handed` for as long as the download is its only copy.
  Whatever would replace it asks each time, in softer words, that the
  person look in their downloads: an answer to that question keeps or
  replaces the document, and says nothing of whether the file arrived.
- **Copy document**, which the desktop does not draw, puts the same text
  on the clipboard, and does not count as a save. A browser gives a page
  the clipboard only in a secure context, so over plain http it is
  disabled with that reason.
- **Open…** reads a file the person chooses, up to
  `page::LARGEST_FILE`, through the loader a file on disk goes through
  (`docio::read_handed`), so a damaged one is refused in the same words
  and the open document stands, with any question about an earlier
  choice. One whose name no document may have (`CON.pncad`) opens untitled
  and says why.

The acts run after the frame's operations, so a field the click
committed is in the file.

**Work is never lost without the person being asked first.** `loss::losses`
says what would be lost if the document went away, and everything that
takes it away reads that. Every operation that replaces the document
(`SessionOp::replaces_the_document`: **Open…**, **New…**, the part
chooser's button that opens a listed document, **Reopen <file>** after a
refused save), and closing the window, goes through one state
(`app::leave::Leaving`), which goes ahead where nothing would be lost
and asks in a window that names each loss where something would. A file
is read before anything is asked, on both builds, and one that does not
open is refused with no question. What opens is what the file holds when
it opens, so a file at a path is read again then; one a browser handed
over is held as it was read.
Cancel, Escape and the window's × leave everything as it was: the form
or the chooser that asked closes when the new document arrives, and the
question takes the Escape before the frame, so that nothing else closes
on it.

A request to close the window is judged on what stands once the frame's
input is taken: in `eframe::App::logic`, which is all eframe runs while
the window is minimized or covered, and again after the frame's
operations, where it does nothing for a close already asked about or
agreed to. Where something would be lost the close is taken back, and a
window that is away is brought up to ask. Quit from macOS's menu is
believed not to ask.

Closing or reloading a browser's tab asks through `beforeunload` while
there is anything to lose. The browser words that question itself, and
asks it only once the person has clicked or typed in the page. The
window and the tab take more with them than another document
does (`loss::Goes`): what a create form's fields hold stays for the next
document. The View pane's line on a document with no file reads the same
answer. Text typed in a field counts wherever it was typed:
`Drafts::typed_texts` names every draft as a text or not, so a new one
does not compile until it is sorted, and `widgets::text_in_the_field`
answers for every value field, whose text is the field's own.

On the desktop a committed change counts as kept only if opening the file
now would bring it back, by Undo or Redo alone. That is asked of the
disk, since another writer or another window can have changed it: where
something is about to take the document away, the session looks at the
version the file holds and at its folder's history, the nodes and the
states a reopen would step through
(`DocSession::look_at_the_file`), and `DocSession::kept` answers from
what it found, for the question and the View pane alike. Nothing is read
while a pane draws. A file or a folder that cannot be read keeps nothing.
Yes looks again, and where something has come to be lost that the
question did not name, it is asked again.

The question says how to keep the changes only by a control that works
as things stand (`ViewerApp::keeping`): after another writer's save, by
the choice the refused save offers (`HeadChoice`), and nothing where
Save As… can put up no dialog.

While the pointer is on the question's window the room for its sentences
keeps its height, so a press that commits a field, and so rewords the
question, does not move the button from under it.

What is deliberately not asked about: work undone and not redone; the
picks and numbers of a tool that has made nothing yet; and display state,
a way of looking and not work (G3, DI5): the camera, what is hidden,
where things were moved to in the view, the display δ, and the text the
graph is searched for.

`web/round-trip.mjs` runs the browser's own half over a built page: it
gives the page a document, saves it, and compares the bytes. `pages.yml`
runs it before a page is deployed.

**Evaluation runs on the main thread.** The seam takes
`evalseam::InlineEvaluator` here instead of `ThreadEvaluator`, so a
rebuild blocks the frame that submitted it and the tab stops painting
until the kernel returns. The busy indicator cannot help — that needs an
in-op yield point, which v1 rules absent (GQ2, below).

**No WebGPU over plain http.** WebGPU requires a secure context and
`http://<lan-ip>` is not one, so `navigator.gpu` is absent whatever the
browser version and wgpu falls back to WebGL2. That works only because
the `egui-wgpu` edge takes default features, which include
`wgpu/webgl` — `default-features = false` on that edge would leave the
phone with no adapter. The page prints `secureContext` / `navigator.gpu`
/ `webgl2` in its error box so this diagnoses itself rather than
presenting as a blank screen.

### What serving it exposes

`serve-wasm.sh` runs an **unauthenticated** static server bound to
`0.0.0.0`, so anyone on the same network can fetch the build for as long
as it runs. The directory it serves holds only the wasm-bindgen output
files — but a `--release` build of this workspace keeps
`debug-assertions` on (the root `Cargo.toml` says why), so the binary
carries assertion strings and local source paths. Treat it as handing
the LAN a copy of an unreleased kernel: fine on a home network, not on
café or conference Wi-Fi. It is a foreground process; Ctrl-C ends the
exposure.

The WSL port-forward the script prints is the sharper edge, because both
halves **outlive the script**: a `netsh portproxy` entry survives
reboots, and a firewall rule with no `-Profile` re-opens the port on
every network the machine later joins. The printed commands scope the
rule to `Private` and are followed by the two lines that undo them; run
those when the demo is over.

# Architecture

This is the GUI/editor architecture (the GUI-DESIGN clauses G1–G7 and
the GQ answers) and the toolkit decision, stated as they stand. The
viewer is layer 3; `docs/DESIGN.md` D1–D9 bind everything below it and
are never overridden here.

## Where in the code

A file may appear under more than one decision; each row lists only
that decision's members of it, not the file's whole inventory (so
`src/camera.rs` is under G1 layer 3 for `Camera`, `CameraOp` and
`camera::apply`, and under GQ7 for `camera::cursor_projection`).

| Decision | Modules |
|---|---|
| G1 layer 2 (document as a value, `DocEdit` + pure `apply`, evaluation service, hit-testing) | `crates/editor-core` (`crates/editor-core/README.md`) |
| G1 layer 3 values and operations | `src/camera.rs` (`Camera`, `CameraOp`, `camera::apply`), `src/g1.rs` (`Slot`, the preview/commit rules both gestures obey), `src/session.rs` (`DocSession`, `DocSession::perform`, the operation doors) and its vocabularies `session::{select, refuse, op, author, delete, range}` (Module boundaries, below) with the product's door in `session::product`, `src/world.rs` (which bodies are drawn, and where each stands) and `src/group.rs` (which bodies are mated together, and what holds them in the world), `src/history.rs` (tree-shaped undo), `src/input.rs` (`ViewportEvent`), `src/tools.rs` and the per-tool modules |
| G3 free-move and hiding as display state | `src/display.rs` |
| G3 mate definition | `src/placement.rs`, `src/one_mate.rs` (the one mate offered for two refused together) |
| Recipe graph, property panel, open/save, evaluation seam, scene | `src/graph.rs`, `src/graph_layout.rs`, `src/tree.rs`, `src/props.rs`, `src/docio.rs`, `src/evalseam.rs` (every seam and every worker) with `src/generation.rs` (`Generation`, the counter every seam keys its answers by), `src/scene.rs` |
| Where a body stands, in words | `src/spaces.rs` |
| Colour, themes, preferences | `src/theme.rs`, `src/prefs.rs`, `tests/theme.rs` |
| GQ7 picking | `src/pickindex.rs` (the index and every query over it, up to what a pick MEANS — `PickIndex`, `IdMap`, `EDGE_PICK_RADIUS_PX`, `PickKinds`, `Aim`, `op_for`, `hovered_for`), `src/marks.rs` (what a frame marks over a built index — `highlight`, `edge_overlay`, `compose` with the `Held` picks and `drawn_patch`, `focus`), `src/pickcache.rs` (the index's lifecycle — `IndexInputs`, `PickCache`, `NotIndexed`), `crates/bvh` (`Bvh::ray`) and `camera::cursor_projection` (the id pass's 1×1 target transform, which is projection algebra rather than a mark) |
| GQ6 toolkit, viewport, docking | `src/app.rs` (the frame loop and `ViewerApp`) with `src/pane/*` (the pane bodies), `src/widgets.rs` and `src/gpu.rs`, all behind the `app` feature; `Cargo.toml`. `src/frame.rs`, `src/platform.rs`, `src/page.rs` and `src/idpass.rs` are vocabularies and are built unconditionally. The authoring vocabularies the panels offer are `src/forms.rs` and `src/drafts.rs`, which name no toolkit type and are behind the feature only because the panels are |

## Module boundaries

Two files in this crate hold most of it — the session's state machine
and the toolkit adaptation — and both accreted one titled section per
unit until neither could be read whole. The boundary below is the rule
that keeps them readable; it is a rule rather than a map because a map
is out of date after the next unit and a rule is not.

**Every module in this crate is a VOCABULARY or a DRIVER, and its
`use` block says which.**

- A **vocabulary** module holds values, their wording, and pure
  functions over them. It names no driver type and no toolkit type: no
  `DocSession`, no `ViewerApp`, no `egui`. It can be read, and tested,
  without a session or a window existing.
- A **driver** owns mutable state and dispatches. There are exactly
  two: `session` (owns `DocSession`, dispatches `SessionOp`) and `app`
  (owns `ViewerApp`, drives the frame). A driver may name any
  vocabulary; no vocabulary may name a driver.

The rule is mechanically checkable — read the `use` block — which is
the property that makes it survive contact with the next unit. It is
also what was already true of the good modules here (`camera`,
`frame`, `input`, `display`) and false of the two that grew: both
files are one driver plus a pile of vocabulary that never left.

**`scripts/gates/viewer-module-kinds.sh` is the machine that reads
it**, on both halves of CI, in the job that carries no tier condition —
its inputs are this file and `Cargo.toml`, and a change set of only
those is TIER=docs, on which every build-gated job is skipped. Each
module declares its own kind, once, in its own doc header —

```rust
//! Module kind: **vocabulary** — …
//! Module kind: **driver** …
```

— because the subject of the rule is a module's `use` block and the
declaration belongs beside it: an author changing a module's role
meets the contradiction in the file they are editing, and a new module
cannot land without answering the question.

**The gate's rosters and its needles are read out of the documents
they enforce, not restated.** The driver roster is the table below;
the vocabulary roster is the two vocabulary tables; and what a
vocabulary may not name is `Cargo.toml`'s `app` feature — *every*
`dep:` in it. That last one is the right population rather than a
curated list of toolkit crates, and the manifest already says why:
every entry there is optional and reached only through `app`, so a
vocabulary — which is compiled in a default-feature build — naming one
is naming something that is not there. A hand-kept version of that
list got it wrong in both directions on its first day.

The gate refuses a module that declares neither kind or both, refuses
a `driver` declaration on a module the driver table does not list, and
reads every vocabulary's code — not only its `use` lines, since a
fully-qualified name evades an import check, and not only single
lines, since `use crate::{app::x, camera::Camera};` hides the driver
inside a brace group. What it does not decide is a module's ROLE: it
reads what a module NAMES, so a module that owns state and dispatches
while importing nothing forbidden still passes as a vocabulary. The
gate's own header states the rest of its blind spots.

### The drivers

**Two drivers, seventeen modules — and the table counts MODULES.** The
rule above ratifies two drivers, `session` and `app`; the app driver is
split for size across fifteen of the rows below (*The app driver, split for
size*) and the session driver across two, so the roster is seventeen rows
long. A reader who
takes the two as a count over this table meets a contradiction, and the
count that answers to it is **seventeen**.

**This table is the roster**, not a summary of one:
`viewer-module-kinds.sh` reads it, requires every module in it to
declare `driver` in its own header, and refuses a `driver` declaration
on a module the table does not list. The rule that re-derives the number is the other
side of that pairing — the modules that declare the kind:

    rg --files-with-matches '^//! Module kind: \*\*driver\*\*' crates/viewer/src | wc -l

which prints **16**, one per row below; drop the `| wc -l` and it names
them. That pairing is exactly what the gate holds the two sides to. So a new module OF the app driver is a row
here plus its own header; a third DRIVER is an amendment to the rule
above as well, and neither is a header edit alone.

| Module | Is |
|---|---|
| `session` | the session driver: owns `DocSession`, dispatches `SessionOp` |
| `session::product` | the product's door: every act that brings a body into the product or takes one out, and whether an act answers the fault it is offered for |
| `app` | the app driver: owns `ViewerApp`, drives the frame |
| `app::drive` | the scripted driver: the whole app in a context with no window, driven by label (behind `test-support`) |
| `app::leave` | leaving the open document: the one way Open…, New… and closing the window take it away, and the question asked before they lose work (*Files in a browser*, above) |
| `app::page` | the file controls of a build that runs in a page: what Open…, Save, Save As… and Copy document do there, the question before the tab closes, and the browser's own side of it |
| `pane` | the pane bodies' parent |
| `pane::create` | the create pane |
| `pane::graph` | the Recipe graph pane |
| `pane::hold` | the property pane's hold: what arrives or leaves in it moves no row under the pointer |
| `pane::profile` | the profile editor, opened on a profile from the Properties pane |
| `pane::properties` | the property pane |
| `pane::status` | a node's status section, at the top of the property pane: the one place a failure is said in words |
| `pane::view` | the view pane |
| `pane::captions` | the captions the viewport paints under the bodies of each space that is not the world |
| `pane::viewport` | the viewport pane |
| `widgets` | the free helpers over `egui::Ui` the chrome shares — mostly the panes; `widgets::message` is also `app.rs`'s and `app/leave.rs`'s (Where a MESSAGE wraps, below, and the row that holds that roster) |
| `widgets::escape` | every read of the Escape key: who of egui's takers and this crate's readers claims a frame's Escape, and whether the floating windows get it |
| `gpu` | the wgpu viewport renderer |

`session` is a driver **and** the parent of six vocabularies, so
`crate::session::SessionOp` in a vocabulary is the rule working, not a
violation. The gate reads that off the vocabulary tables below rather
than carving it out by hand: a driver that hosts a tabulated
vocabulary is not a forbidden import path.

### The session's vocabularies

| Module | Holds |
|---|---|
| `session::select` | `Selection`, `FaceSelection`, `EdgeSelection`, `Hovered`, `Standing` — what is selected and whether it still denotes anything |
| `session::refuse` | **every refusal vocabulary a session door raises**, each with its `Display`, the payloads and predicates that decide it, and the recourse text it spends — the rule, so that the next one sorts itself. Today that is two: `Refusal`, with its `rank`/`preferred` ladder, the composers `affordance_said`/`exists_wording`/`offer_wording` and the constructors that decide a refusal before its door runs (`self_instance`, `nothing_to_step`, `new_document_name`, `kind_fixed`), plus the `NodeKindWanted` payload and its predicates `admits`/`admits_read` and the `Step` payload `nothing_to_step` reads; and `GestureFrameFault`, why a gesture's frame — a split's plane, a pattern's picked direction or axis — could not be made from its numbers or its pick. Beside them is `SaveChoice`, the two saves a save beside the original offers, which `recourse` reads off the refusal |
| `session::op` | `SessionOp` and `OpOutcome`, with the gesture names `SessionOp` is keyed by — `ValueGestureName`, `FreeMoveName`, `GestureName` — `CancelDoor`, `Kept` (who holds the committed document as it stands) and `Unnamed` (a file's name no document may have); already the crate's shared vocabulary, named across the crate — drivers, panes and tool modules alike (`rg -l -e SessionOp -e OpOutcome crates/viewer/src` lists them) |
| `session::author` | `BooleanSpec`, `PatternRuleSpec` and its `PatternDirection` (a target axis or a picked edge or face, never typed components), `PartSelectSpec` — the authoring specs and their lowering to nodes, which hold no session state at all |
| `session::delete` | `DeleteAffordance` and `kind_census` — the delete's wording |
| `session::range` | `RangeTarget`, `RangeReading` and the words of a `range?` run's reading |

`session` itself keeps `DocSession`, its `Gesture`, `perform` and the
operation doors, plus the three values the session states about itself
— `Landing`, `AtRestBadge` and `Outstanding`. None of them can leave:
every door returns a `Refusal` and mutates the session, and `perform`'s
dispatch is the one place an operation becomes state.

**This page is the one home for the argument below.** The types
themselves carry their invariant and a pointer here; the reasoning is
written once.

`Outstanding` is the third of those values and the one with a rule
attached. The session answers two questions about work — is the picture
older than the document (`busy`), and does the seam have work
(`running`) — and each is useful alone, so both stay. **Read together
they are one three-state fact, and a consumer is handed that fact and
never the pair.** Two adjacent `bool`s that mean different things
transpose silently: the swap type-checks, the chrome it produces is
plausible, and a row that covers the consumer by repeating the same
positional convention agrees with a transposed call site rather than
contradicting it. So `DocSession::outstanding` reads the two by name —
there is no argument list for them to be positions in — and
`frame::progress` takes the folded value beside the index seam's own,
`pickcache::IndexSeam`, two arguments of different types that no call
site can transpose. The fold itself is covered by driving a session into each of
the three states (`tests/eval_seam.rs`), because a row that names the
states says nothing about which session state produces which.
`frame::Progress` spells two of its states with `Outstanding`'s names
because they are the same facts; its doc argues that against
`frame::RankedVerdict`, which was split because one spelling carried
two meanings.

**What the types stop is a `bool` in the value's place, and only
that.** `Outstanding`'s and `IndexSeam`'s variants are public — the
rows plant them — so a call site can still hand a consumer a variant
it built itself, and nothing in the type says which door the value came
from. That half is held by rows that drive the call sites: the session
fold above, and for the index seam the whole-app click and the
toolbar's drawing in `app.rs`'s tests.

`platform`'s `Zenity` and `SessionBus` are the same rule one module
over: two independent environment readings that `ChooserBackend`
ranks, named so the pair cannot be transposed either. That is the whole
population of adjacent same-typed `bool` parameters in this crate;
`work/view/adjacent-same-typed-arguments-are-the-same-swap.md` carries
the wider class, where the types are not `bool`.

**Every "is work outstanding" answer comes from whichever of the two
records can be wrong about it, and there are only two.** There are
three seams — evaluation, the pick index and the display fit — and
each has a consumer that reports whether work is owed. The seam knows
that it is busy; a consumer that keeps its own record knows WHAT it is
busy with, and where they can disagree the consumer's record is the
one that decides.

- `DocSession::running` is `EvalService::busy` directly. The session's
  own record (`DocSession::busy`, its two generations) answers a
  different question — is the picture older than the document — and
  the two differ after a cancel, which is the whole of
  `Outstanding::Canceled`.
- `PickCache::indexing` is the cache's own record alone. The seam
  cannot tell an orphan from a live build: `PickCache::forget` drops
  the attempt when the picture stops existing, and a build already
  destined to be discarded (`IndexLanding::Stale`) must not go on
  lighting the indicator while the seam finishes it. In the other
  direction they cannot disagree — an attempt is recorded in the step
  that submits it and the seam holds the request until the answer
  `pump` takes straight to `land`.
- The fit's reads are `FitService::busy` directly; there is no second
  record to consult.

**The index seam is the one fact two of those records answer
together.** `ViewerApp::sync_scene` hands `PickCache::sync` no δ while
the fit is busy, so a busy fit delays the build for the picture on
screen whatever the fit is for — and while it waits the cache holds no
attempt, and its record reads idle through a wait the build is already
part of. That is why the fit's `busy` is consulted where the index
seam's is not: the index seam can be busy with an orphan, and the fit
cannot be busy without holding the build back. `PickCache::index_seam`
reads both; the toolbar's progress state and a refused pick
(`pickcache::unindexed`) are each handed its value from `ViewerApp`,
and neither takes a `bool` a consumer could fill from the cache's
record alone.

**A seam that has stopped answering is no longer one of the states any
of this covers.** It used to be: reporting the cache's record alone
left the toolbar spinning on `indexing…` for the life of the window,
repainting every frame to collect a result nobody would send, and
refusing every click with *the picture is still being indexed*, of a
picture nobody was indexing. What closed that is the panic below and
not a second read — a seam whose worker has gone ends the process
where it finds out, so no consumer has to describe one.

**A worker that CRASHED is no longer one of the states this rule
covers, and the change is deliberate** (Ev, in-chat, 2026-09-17:
*"isn't a worker dying an infra thing that should show up as a
panic?"*, then *"panic on crash is good"*). A seam's two endings used
to be answered identically — a failed `send` and a `Disconnected`
receive both just cleared the flags — so a crashed seam and an idle one
became indistinguishable everywhere above the boundary, permanently and
in silence. They are told apart now by the one thing that separates
them: `Coalescing::close` takes the request channel and is called from
`Drop` alone, so a detection that still holds the channel is a crash
and nothing else. Shutdown forgets its work quietly; a crash panics on
the UI thread, at the point of detection, naming the seam.

That panic is not a hole in D9. The workspace's no-panic family is
scoped to INPUT, and nothing a document contains and nothing a reader
does can stop a worker; this is the bug-the-code-observes class that
clause already hands to `unreachable!`, taking `panic!` instead
because it is genuinely reachable. What makes the announcement worth
anything is that it terminates: `egui`, `eframe`, `egui-winit` and
`egui-wgpu` 0.36.1 contain no `catch_unwind`, and `winit` 0.30.13 has
none on the linux backends, catching only on macOS and Windows where
both paths re-raise. `tests/eval_seam.rs`'s
`a_panic_inside_an_egui_frame_is_not_swallowed` executes the layer
nearest the panic against eframe's own per-frame door, so a toolkit
upgrade that added a catch would red rather than quietly make the
loudest thing this crate does a no-op.

### What the session knows because of the document is one value

`DocSession` holds a `Derived`: what is selected, what is hovered,
what a drag previews over the document, what the last run said about
it (`LandedRun`), and what a `range?` run proved in it. `Open` and
`NewDocument` install a different document under a live session, and
all five of those are statements about the document that was there
before — left in place they answer about the previous model until the
first run lands. Both doors therefore reset the whole block by
construction (`Derived::none`) rather than field by field, and the
constructor writes that same value, which makes it the one spelling of
"nothing is known yet". A field added to `Derived` does not become
correct on its own: `Derived::none` stops compiling until someone
writes its cleared value, at one site, by hand. That is the whole
mechanism — one site to update instead of three, and a compiler error
instead of a silent omission.

`LandedRun` is the same rule one level down. Its eight fields — the
evaluation, the resolver it ran through, the document it answers, its
generation, the gather's outcome, the advisory report, the part files
the resolver could name and the certified clearance answers — are
statements about one (document, evaluation) pair. A landing may owe
answers that settle later: the coincidence door's, which the advisory
report reads pending, and the certifying scalar's for a clearance
requirement, which reads certifying. Each runs at rest on its own seam,
keyed by the landing's generation and cancelled by the next request,
and settles into this same value (`DocSession::settle`,
`DocSession::certified`); an answer for a landing since replaced is
dropped. A certify job evaluates what the clearance assertions read and
nothing else, and starts from the last certify job that finished, so an
edit to nothing they read costs it no node that built; one that failed
runs again at every job. A canceled job keeps nothing, and the next
starts where it did; a landing whose document states no clearance drops
what was kept. Its parts are the ones the landing's run read
(`Evaluation::parts_as_read`), so its answer is about the picture beside
it, whatever has become of a part's file. Everything else is taken in the pair's single `land`. As one
value they cannot come from different runs, which is the property
`landed_pair` needs: it returns two of the eight, and the two it
returns are the pair a single run answered. The gather's outcome is
one `Result`, the refusal or what the gather left (the at-rest badge
and the body); `LandedRun`'s doc says what that shape does and does not
rule out.

The body is the one thing a landing keeps with a cost on the other
side of the ledger. It is kept so that the
display fit does not gather the same product a second time — 87 ms
against an `Arc` clone, on a 165-body, 990-face document — and the
price is that the session retains one gathered aggregate for the life
of a landing, beside the `Doc` and `Evaluation` it already holds. One
at a time: the next landing replaces it, and `Open` drops it with the
rest of `Derived`. It is absent when the gather refused. `range` sits in
`Derived` but is discarded on a stricter rule than the block's: every
submit drops it and stops its run (`request_eval`), because a range is
a statement about one document and a commit or an undo already
invalidates it. Both
doors consequently drop it twice, which is redundant on purpose — the
walk names every field it invalidates rather than leaving one to a
route its reader cannot see.

Three neighbours stay outside `Derived`, and the reasons are the
interesting part. `DisplayState` is `clear`ed rather than rebuilt,
since its revision counter is the chrome's rebuild key and must not go
backwards; its own `clear` closes the same hazard inside it. `gesture`
is cleared by nothing and must not be, and the refusal runs the other
way round from the sentence one reaches for: while a value drag is in
flight the DOOR is refused (`Open` and `NewDocument` are two of the
rows `permitted_during_value_gesture` says no to, checked once in
`perform`) and the drag is left untouched, because a gesture
dissolved under the pointer is the half-acted state that refusal
exists to prevent. So the precondition is established before either
door writes anything, and the reset re-checks nothing — a check there
could only fire with the session already half-replaced. `backing` and
`resolver` are facts about the backing file rather than about the
document, and are the part of the two doors that genuinely differs:
`Open` makes `backing` the opened `File` and binds a resolver to its
folder; `NewDocument` makes it `Named`, with the name New… was given
and no file, and drops the resolver. `Backing` is one of untitled,
that name, or a file, so the document's name and its path cannot
disagree.

**That table governs value gestures only, and there is a second.** The
free-move drag `DisplayState` owns is a different value with a
different owner, so it has its own row list
(`SessionOp::permitted_during_free_move`) rather than a widened one:
the two drags refuse different sets, and one table could serve both
only by refusing the union. A value gesture refuses every operation
that moves the document, because it previews against a snapshot of it;
a free move does not, because a commit landing under a probe is pruned
against the new document, and again against its evaluation when that
lands, and REPORTED, which is a better answer than a refusal.

**What the two tables agree on is exactly these two doors.** `Open` and
`NewDocument` REPLACE the document rather than moving it, and
`clear_for_new_document` then drops the whole display state — so a
prune has nothing to report against and the drag would go under the
pointer holding it. Both are refused while either drag is open, and
neither is ever dissolved in silence
(`no_operation_dissolves_an_in_flight_free_move_in_silence`). The
free-move refusal is `DisplayFault::FreeMoveInFlight` — *"finish the
free-move first"*, which names a door the user has — and not
`Refusal::GestureInFlight`, which names the other drag.

**The dump is held to the same declaration.** This paragraph is the one
home for the rule; the four walks that follow it state their own `_`
arms and point here rather than restating it.

`Debug` for `DocSession`, for `Derived` and for `LandedRun`
destructures its own value exhaustively, so a new field stops the
rendering compiling. The error is E0027, pattern-does-not-mention-field
— a *different* error from `Derived::none`'s, which is a struct literal
and so raises E0063, missing-field-in-initializer. The property is the
same at both sites and the two errors are not, which is worth saying
because a reader looking for one and finding the other concludes the
mechanism is not there. `DocSession` renders `Derived` as one field
rather than reaching through it, so those members travel with their
declaration instead of being listed a second time.

**A field the walk will not carry is bound to `_` rather than left out
of the pattern**, which is what makes the omission a decision a reader
can see, and those `_` arms are precisely what a `finish_non_exhaustive`
here stands for — one reason each, never a blanket one:

| walk | `_` arms | why |
|---|---|---|
| `LandedRun` | `evaluation`, `doc` | the result DAG and the recipe DAG it answers |
| `DocSession` | `tol` | `Tol(())`, a ZST with no content |
| | `eval` | a `dyn` service implementing no `Debug` |
| | `requested_doc` | a whole recipe DAG |
| | `display` | not derived from the document, as large as its hidden and moved sets, and reachable through `DocSession::display` |
| `PickCache` | `seam` | a `dyn` service implementing no `Debug` |
| `Derived` | — | none, so it `finish`es |

**A carried field may be summarised, and several are.** `states` is the
history's length and `checks` is its two counts (`ChecksReport` is a
`Vec` per finding with no bound, and a dump that inlined it would be
the thing these walks exist to keep readable); `scratch`, `body`,
`gesture` and `resolver` are their presence, rendered as the elisions
`Some(<Doc>)`, `Some(<Body>)`, `Some(<Gesture>)` and
`Some(<DirResolver>)`; `index` is the generation it describes
inside one, `Some(<PickIndex for Generation(4)>)`; and `seeded` is
the generation it is for. Summarising is what
a `#[derive(Debug)]` cannot do at all, which is the reason these are
written out rather than derived; the recipe and result DAGs are what
makes that reason bite.

**A summarised field renders as a summary**, so the marker only ever
has to answer the question it can answer. A count, a pair of counts and
an elision are each something no value of the field's own type renders
as, which is the property being bought: `scratch: false` was a `bool` a
reader who knows `std` and not this page could take for the whole of a
`Doc`, and `index: Some(Generation(4))` was an `Option<Generation>`
this cache does not have. `finish`/`finish_non_exhaustive` says whether
every FIELD is shown; whether the value shown is the whole field is
answered at the field, which is the only place a two-valued marker
could not have said it. **The sweep behind that list**, and it is a
reading of four `fmt` bodies rather than a grep: in each of the four
walks — `Derived`, `LandedRun` and `DocSession` in `session`,
`PickCache` in `pickcache` — read every `.field(…)` call, **30 of
them**, and take the ones whose value argument is not the destructured
binding itself. **Ten calls, eight fields**: `checks` and `index`
each spend two arms, and the absent arm renders `None`, which is the
whole field. `viewer`'s `tests/debug_dumps.rs` holds seven of them to
their spellings — all but `seeded` — and is the
only reader of these dumps in the tree. What holds the NEXT summarised
field to the rule is not a check: the destructuring makes the compiler
send whoever adds a field to the walk, the rule is stated here and in
each impl's own doc comment for them to read when they arrive, and no
PRODUCTION path computes on a dump — the only reader is that suite, and
what it reads a dump for is these spellings — so a lapse costs a reader
a misreading and can never cost an answer.

`PickCache::forget` takes the same destructuring for the same reason
one seam further, and is a row of the table below: it clears the three
fields that describe a picture — `index`, `attempt`, `error` — and must
not miss a fourth, since a missed `attempt` is what lets a late build
install an index of a document nobody is looking at.

**The rule is a field census, not a `Debug` rule.** A CENSUS is a walk
whose correctness argument is that its list IS the value's fields —
*forget everything*, *drop every pick*, *every number equality is on*,
*this sentence is the value's whole account*. Every census in this
crate destructures the value instead of listing its fields by hand, so
the list cannot fall behind the declaration; which trait the census
sits in decides only what a missed field COSTS, and the sharpest cost
is not a dump's.

**The rule that produces the table below**, stated here because a
population certified in prose is where the next defect hides. The
mechanical half is every line under `crates/viewer/src` that opens a
destructuring `let`, and the command IS the answer rather than
something to read an answer off:

    rg -n --no-heading 'let\s+&?([a-z_]\w*::)*[A-Z]\w*\s*\{' crates/viewer/src | wc -l

which prints **25**. Drop the `| wc -l` and it prints one line per
bind, and no hit is in a comment. The reading half sorts those 25, and
every member is named so the sort can be argued with rather than
trusted:

- **Four are `Debug` dumps**, the walks above: `Derived`, `LandedRun`
  and `DocSession` (`session`), `PickCache` (`pickcache`).
- **Four bind a parameter or a returned vocabulary struct to name its
  parts**, and claim nothing about completeness:
  `widgets::drag_gesture_ops` over `GestureVocabulary`,
  `widgets::value_field_ops` over `FieldShowing`, and the two
  `ProbeOps` unpacks in `pane::properties` and `widgets`.
- **Two destructure a TOOLKIT type at the chrome boundary** and are
  not rows: `pane::viewport`'s `viewer_modifiers` over
  `egui::Modifiers` and `scroll_event` over `egui::Vec2`. Each carries
  a completeness argument of its own and each is worth having, but the
  declaration they are held to is the toolkit's rather than this
  crate's — a field arriving there is a version bump's news, which is
  the upgrade hold `scroll_event`'s own doc calls nominal, and not a
  value of ours whose account has fallen behind it.
- **The remaining fifteen binds are the fourteen censuses below.**
  `PartialEq for Camera` spends two of them, the second over
  `Point3`'s coordinates, which is the one place a census here reaches
  past this crate's own fields.

What that rule cannot see, said rather than left: a census
destructuring in a `match` arm or a function's parameter pattern
instead of in a `let`, and one over a value reached through an
accessor. Neither exists under `src/` today and both would be members
if one did — so the table is the population of record and this
paragraph is how a reader re-takes it, not a claim that no other shape
could hold a census. The qualified-path arm of the pattern is there
because leaving it out is how the two toolkit binds above went unseen
by an earlier taking of this rule, which then reported a smaller
population with nothing to say it was short.

Fourteen censuses, none of them a dump:

| census | costs, if it misses a field |
|---|---|
| `PartialEq for Camera` | equality answers **wrong**. `camera::fold` is checked against sequential `apply` by comparing whole cameras, so a coordinate outside `eq` is a coordinate that property does not check |
| `DisplayState::clear` | display state survives into a different document — the stale-across-`Open` defect the `Derived` walk closed |
| `BlendTool::clear` | a pick survives `Clear picks`, so the tool is not the fresh tool the button promises and the next click is judged against something the panel says it is not holding |
| `Display for StoreError` | a store's failure carries a fact the sentence does not say |
| `Display for Message` | **nothing, by design** — this account is deliberately partial, and that is exactly why the tie is worth having: it makes the NEXT field's omission a decision someone made rather than one nobody noticed |
| `Display for Withdrawal` | a field joins a value whose whole job is to word itself and goes unworded |
| `frame::outcome_notices` | a field of `OpOutcome` reaches the chrome and is never worded — an edit's consequence the door reported and the one client never shows, which is what DM7's report exists to end |
| `Withdrawal::all` | a KIND of withdrawal reaches the chrome's notices and is never worded — the fan-out from a `PruneReport` that three hand-written `extend` calls in `app`-gated code used to do, where no row could execute it |
| `Say for Disagreement` | the doc above it argues both halves are load-bearing; a third field left out would falsify that sentence silently |
| `Say for DrawnBody` | a refusal names a scope narrower than the target it refused on |
| `PruneReport::is_empty` | a fourth kind of withdrawal leaves the revision where it was, which is the chrome not rebuilding a picture that changed |
| `PickCache::forget` | a fourth thing describing the picture outlives the picture — a missed `attempt` is what lets a late build install an index of a document nobody is looking at |
| `Display for Unusable` | the one sentence a refused preferences store shows says less than the value holds |
| `Unusable::refusal` | the refusal the `save` door returns and the sentence the read composes drift apart, which is the divergence the type exists to prevent |

`Camera`'s census reaches one type further out: `target` is a
`Point3<f64>` expanded coordinate by coordinate, so a second pattern
names `x`, `y` and `z` rather than reading them — the boundary is where
a census of this crate's fields would otherwise stop. It reads the
fields and not the six public accessors beside it for the same reason
it destructures at all: an accessor call is a field READ, so a census
assembled from accessors is a hand list again and a seventh field
would leave it silently short.

Four of the fourteen name a field the walk deliberately does not
spend. `PickCache::forget` binds `seam: _` and must: the seam is the
service, not the picture, so forgetting it would drop the worker along
with the answer it is holding. `DisplayState::clear` binds `revision`
and does not clear it: the
counter is the chrome's rebuild key, it is bumped when the reset was
visible, and a counter that went backwards would name a picture the
chrome has already drawn. `Display for Message` binds `subject: _` — a
bare `_`, with the argument in the doc above the impl rather than at
the arm — because the subject ROUTES the message: it is what retires
it (`frame::StatusUpdate::Expire`) and what a joined rank-2 line takes
as its own subject. It does not RANK; `frame::frame_status` ranks by
SOURCE, and beside a refusal by `frame::Retold`, which the same impl
binds to `_` because it is about the line's future, which the line has
no words for. A line that printed its own routing would say to the
user what the chrome says to itself. `frame::outcome_notices` binds
four of `OpOutcome`'s six fields to `_`: the committed and previewed
edits are the act itself, the minted ids are what a form reads back,
and the refusal is ranked by `frame::frame_status` on its own, ahead
of the notices.

**A `match` is exhaustive over VARIANTS, not over a variant's FIELDS.**
The six `Display`s above are the struct half of a population of 41
`Display` impls under `src/` — `rg 'impl.*fmt::Display for '
crates/viewer/src | wc -l` prints that 41, and no hit of it is in a
comment — and the other 35 are over enums, where
being a `match` settles nothing about their fields. Sweeping those 35
for a
pattern that drops a field of the variant it renders — `{ .. }` or
`, ..}` in a pattern, a catch-all `_ =>` or bare-binding arm over the
subject enum, and a tuple variant matched at less than its arity —
finds **no catch-all over a subject enum, no tuple-arity drop, and
exactly three `..`**: `CameraOp::Frame` drops both its fields and
reads as the button's name, "zoom to fit";
`CameraError::Unfittable`'s two arms drop `required` and
`max_distance` and say the cause — a field of view too narrow, or the
viewport's shape, as a rounded ratio only where one reads — with its
remedy; and
`PlacementEvent::PickLost` drops `resolution`. All three stay dropped —
rendering any would change what the chrome says — and each carries
the argument for the drop, `PlacementEvent`'s at its impl (the payload
stays typed and full in the value; the sentence is what a person
reads) and the camera's two at their arms. That is the property this rule is
after: an omission that is a decision someone made. The arm
that words a withdrawal's count beside it matches an `Option`
exhaustively — the two kinds that are over a SET carry a plural and the
kind that is over the one gesture in flight carries `None` — so a
plural no constructor can reach is never worded.

**What was swept for the writing hat, and what it could not see.**
Every `fn` under `src/` naming two or more distinct `self.<field>`
assignments, `.clear()`s or `.take()`s, each hit read against its
struct's declaration: **not one of them is a census**. A converted
census does not match the rule at all — it has no `self.<field>` write
left — so a clean sweep is the receipt. The hits are bookkeeping, where
the field list comes from the walk's INPUTS rather than from the
declaration and a new field has no claim on it: `ViewerApp::sync_scene`
installs a rebuild's eleven outputs, `BlendTool::load_all_edges` seats
a computed pick set, `PickCache::sync` and `land` install a landing's
fate, and `evalseam`'s one `Coalescing::close` closes a channel and
leaves the language's own drop glue to be exhaustive.

**This sweep carries no number, and that is the finding rather than an
omission.** It said *23 hits* for a while. Two later takings of the
same words read **24** and **28**, and the second pair was over ONE
tree — so the disagreement is not drift. The rule as stated does not
determine which `fn` a `self.<field>` write belongs to: a closure
inside a `fn`, a `Drop` body in an `impl` block and a macro expansion
are each counted or not by the instrument rather than by the rule, and
three instruments gave three answers. What the sweep is FOR survives
that completely, because it is a claim about the population and not
about its size: every hit is bookkeeping and none is a census, and a
reader who re-takes the rule with their own instrument can check that
against whatever set it hands them.
`DocSession::clear_for_new_document` is the case the rule matches and
the design answers: its two statements are `Derived::none()` and
`display.clear()`, and its doc says so — the census is collapsed into
one value rebuilt from nothing rather than a field-by-field walk each
door has to remember. What neither rule can see: a census spelled
through accessors rather than fields (no grep for `self.` finds one), a
census over a value that is not `self`, and an impl written by a macro
— `vocab.rs` holds the crate's only `macro_rules!` and it generates
neither.

### The app's vocabularies

| Module | Holds |
|---|---|
| `forms` | What the panels offer for authoring, and how a typed field behaves. The vocabularies — `ShapeKind` (the profile editor's add-loop templates), `PatternLayoutChoice` — mirror a kernel or session enum, and the MIRROR is what is hand-maintained: the two enums declare themselves and their `ALL` in one declaration (**Closed vocabularies are declared once**, below), so no membership list here can fall behind its own enum (the placement editor's `MATE_KINDS`, a deliberately partial mirror of `VarKind`, lives beside the tool in `placement`). A kernel vocabulary this crate offers WHOLE is not mirrored at all: the boolean form draws one button per entry of `topo::BooleanOp::ALL` and writes only the labels, at an exhaustive match, a body seat holding a split picked in the graph does the same over `select::SplitHalf::ALL` (`split_half_label`, declared in `tree` because an empty half's readout names the half with the same word), and the profile editor's step list does the same over `profile::Verb::ALL` (its phrase for each, `sketch::verb_phrase`, an exhaustive match), `profile::ArcMode::ALL` and `profile::TargetKind::ALL`, editing the kernel's own `Step` rather than a copy of it. `FieldWriting` — how one field is written: the unit `props::rendering_unit` gives a dimension in a notation, at `props::drag_tick`'s tick for it — mirrors nothing and is a product decision on its own (how much of a unit one pixel of drag is worth). Both are decisions the toolkit does not make, which is what puts them here rather than in `app` |
| `spaces` | Where a body stands, in words: `Stands`, and the line per copy the Properties list (Where a body stands is said one way, below) |
| `drafts` | `Drafts`, `ProfileEdit`, `RowEdit` and `CommitFault`: the in-flight form state (`ProfileEdit` is a committed profile's program held as written, which the profile editor's step lists edit through each step's view at plain numbers, and `RowEdit` a change to the shape of one of its step lists), its defaults and the editor's loop templates, and its lowering of typed field values to `Expr`, `LoopProgram` and the profile-on-a-face form's `SessionOp` — the same layer as `session::author`, and today the larger half of it |
| `loss` | What would be lost if the open document went away (`losses`, each a `Loss` with its sentence): changes no file holds, a download that is the only copy, what the profile or placement editor holds and has not landed, and text typed in a field that the document did not take. Every question before a document goes reads it, and so does the View pane's line on a document with no path (`standing`), so no two of them can disagree. It is handed `session::Kept`, the session's half of the answer |
| `frame` | The per-frame policies the viewport runs, as values: hand one the values a frame holds and it answers the same way every time, with no window, no session and no process around it — which is what makes a rule about the chrome testable at all, and why the frame loop still decides WHEN to call one and no longer decides what it MEANS. What the chrome has to say and which of its two channels says it (`Subject`, `Message`, `StatusUpdate`, `RankedVerdict`, `Badge`, the doors that build one and the two that spend one — `deliver` for a policy's `StatusUpdate`, `apply` for the ranking's `RankedVerdict`, each taking only its own type, so the compiler rejects a policy's verdict at the ranked door — though a hand-built `RankedVerdict::Show` still passes, which is `work/vnews/the-status-field-is-lent-bare-so-a-pane-can-write-around-both-doors.md`), `frame_status`'s ranking over a frame's news, the badge family including `product_badge`, the draft a refused batch leaves behind (`retype_draft`), the Checks window's rows (`check_rows`, each with its finding's offers), what a folded event stream amounts to (`folded_is_a_camera_event`, `fold_status`), and what a frame says about work outstanding (`progress`). **The charter's exclusions are the half that was missing**: a concern that reads ambient process state is a function of the machine and lives in `platform`; a concern that carries state across frames is not a function of one frame and lives in `idpass`. Both are consumed here (`cursor_status` takes an `idpass::IdStep`) and neither is decided here. This row used to say the charter argues for taking each concern out of `app` and **not** for their being one module — `work/view/frame-module-has-eight-concerns-and-no-holds-row.md` owned the split that sentence deferred, and the split is taken: the charter above is now true of what is here, so the row covers the module rather than confessing that it cannot |
| `recourse` | **What a failure offers** — the one map from a failure to the acts its recourse names that this viewer can take (`offers`, DESIGN `[one-way.places]`, "A refusal's recourse"), by exhaustive matches over every failure kind with no catch-all arm (a lint error in the module): a check's finding, a product fault and a node's own failure, each a `Ran` only `session::Current` hands out, and only while its run is the committed document's; a refused batch; and a cancel. What it answers is `Offers`: the acts drawn beside the failure — a `Commit` (one click, one undo, its op filled from what the failure carries, so a coincidence's is `SessionOp::AssertQuieting` over the kernel's own `Quieting`), a `Lead` (the form its act is authored in, filled with what the failure determines: the assertion tool seated with an interference's pair, a refused bundle's placement editor) or an `Unoffered` act no door here takes, said in words (the tolerance, read off any run by `node_words`) — and the `Heard` leads a refusal opens as it is heard (the add-variable form on a name, a held target's placement editor). `widgets::offer_controls` is the one drawer, `Drafts::take_lead` and `take_heard` the one taker each, and `ViewerApp::perform_batch` drops a drawn offer an earlier op of its frame outran |
| `platform` | What the environment the process was started in offers the shell, read once before the first frame. Each value here — the chooser-backend verdict (`ChooserBackend`, whose `unusable` answers the reason a dialog the environment cannot put up gives for being disabled; `chooser_backend`; `chooser_backend_of` over `Zenity` and `SessionBus`), whether a document can have a folder at all (`Folders`, `folders`), the XDG preferences path (`prefs_path`, `prefs_path_in`) and the WSL probe (`running_under_wsl`) — takes the environment as its ARGUMENT, so none is a function of anything this crate holds and none can be replayed from a value a test builds. That is why they are not `frame`'s and why they are one module: `scripts/gates/no-ambient-env.sh` ratifies that the viewer's runtime environment reads have ONE home and allowlists this file as that home, and its argument against the gate's four rows is an argument about exactly these probes. A module that exists FOR the door is what makes that entry a door rather than a region inside something else |
| `page` | Files a web page hands over, as values: a file the person chose (`HandedFile`, bounded by `LARGEST_FILE`), what the browser refused (`PageFault`), what comes back later (`PageAnswer`), the seam they cross (`PageFiles`) and whether closing the page asks first, with its recorder for tests (`RecordedPage`). The browser itself is `app::page`'s |
| `idpass` | The GPU id pass's bookkeeping: what query is outstanding, what it was asked about, how its reply travels back, and what that reply is worth when it comes (`IdQueryLog`, `IdSubject`, `IdStep`, `IdChannel`, `IdReply`, `ReadbackFault`, `IdAnswer`, `Disagreement`, `IdNews`, `compare`). The id pass is a round trip — one frame issues a query, a later frame reads the answer, and in between the cursor can move, the picture can be rebuilt and the index can be replaced — so the only thing that can say whether an answer still describes its question is state carried ACROSS frames. That is what puts it here rather than in `frame`, whose policies are values precisely so they can be replayed: everything in this module REMEMBERS, or carries what is remembered from the frame that asked to the frame that reads. That includes the reply's failure, `ReadbackFault`: `gpu` raises it, but the frame reads it and `gpu` is `app`-only, so it is named here, carrying the device's words as text and no driver type. The failure it remembers against is an answer outliving its question, which does not look like a fault — it reports as *the two picking paths disagree* |

### Two axes: which channel, and what retires it

The chrome has two channels for something it has to say, and a fact is
sorted twice. **The two sorts are independent, and both get stated.**

**Which channel.** A `frame::Badge` is a **read of held state a reader
consults**; a `frame::Message` on the status line is the **outcome of
something that just happened**. A badge therefore outlives the frame
that raised it and the line carries one frame's news — the lifetime is
the consequence of the test, not the test.

**The channel is decided by PROVENANCE** — what caused the sentence to
exist — and not by what it is about (Ev, 2026-09-06). Every refusal is
about something and caused by something, so both are coherent axes;
provenance wins because it is the only one a reader can SEE, in whether
the sentence exists on a frame where nobody acted.

**"Held state" is the mechanical shadow of that, a strong indicator and
not a decision procedure**, and the sweep that sorted the writers
on this rule needed the three ways it falls short. It is a property of the FACT and not of a
signature — `frame::unindexed_refusal` takes a `&NotIndexed`, and what
makes it an outcome is that `pickcache::unindexed` raises it for a `Select`
and nothing else. Tracing to the raiser does not settle it either:
`idpass::Disagreement` reads only held state and is recomputed every
frame the cursor holds still, and what sorts it onto the line is *a
reader **consults** a badge*, because a claim about where the pointer
is this instant is something a reader is told rather than something
they keep open and act against. And whether a fact is held at all is a
choice the author makes — `ViewerApp`'s `scene_fault` and
`projection_fault` did not exist until the badges that read them did,
and any outcome can be made a read by storing it. The mechanical form
constrains the answer and never supplies it.

**What retires it.** Both channels carry a `frame::Subject`: the
recurring event stream whose next event makes the thing the wrong
answer, named by that stream rather than by who wrote the sentence —
the camera (the next camera event, issued by `frame::fold_status` on
every clean fold), the cursor (the next cursor move, issued by
`frame::cursor_status` off the id pass's own bookkeeping), the document
(the next act the document accepts), the picture drawn from it, and the
viewer's preferences. Carrying a subject never decided which channel a
fact goes to: the projection refusal is a **badge** that has the
subject **camera**, and the pick index's refused click is a **line
message** that has the subject **display**.

What differs between the channels is the ENFORCEMENT. A message is
stored as a message, so retiring it is the chrome's own bookkeeping:
`frame::StatusUpdate::Expire` retires one subject and
`frame::RankedVerdict::Clear` sweeps the whole line, belonging to the
acting batch alone because an act the document accepted makes every
held complaint stale — which is why no policy's `StatusUpdate` can
spell it. `frame::deliver` is where a policy's retirement reaches the
field and `frame::apply` is where the ranking's answer does. **No
such machinery touches a badge** — its subject names the event that
changes the state it reads, and the badge goes because the read does. The state itself may
still be bookkept by hand (`ViewerApp` clears `scene_fault` where a
rebuild lands, `pane::viewport` clears `projection_fault` where a
matrix forms); that is work about the seam, not about the chrome, and
no writer decides the fate of anyone else's sentence.

**A refusal on the line is a sentence made once, and the next accepted
act retires it.** The nodes it names are spoken (DESIGN.md Band 1,
"Node labels") when the batch that raised it ends: `frame::batch_refusal`
speaks the batch's refusal again from the committed document the batch
leaves (`Refusal::respoken`), unless the batch replaced the document,
so a rename later in the same batch is the label it says. After that
the line holds text, and the label it says stays fresh only because
every op that changes a label answers `frame::acts` true: the frame
that renames a node is an acting batch, and its `RankedVerdict::Clear`
retires the sentence that said the old label. An op that changed a
label without acting would leave a stale label on the line.
Every re-spoken refusal, `Refusal::Edit` (`EditError::respoken`)
among them, follows one rule (`SpokenNode::respoken`): a node the
batch's document holds is said as it holds it now; a node it does not
hold (the one a refused insert was minting, one deleted since), or one
the refusal said by its tag because it was not there then, is said as
the refusal said it. A sentence about the state the refusal saw stays as
raised: `EditError::LabelUnchanged` (the label the node had), the arms
that say a node is not live, and `AdmissionFault::NoSuchNode`.

**The pick path's refusals hold bare ids and are spoken where they are
drawn.** The pick index, its edge names, the id pass and the blend
tool's loads are built from the landed run alone, so `PickIndexError`,
`UndrawnBody`, `IdMapError`, `EdgeNameFault`, `EdgeNamesRefused`, `PickError`,
`DrawnBody`, `BlendEvent`, `PatchNameFault`, `idpass::IdAnswer` and
`idpass::Disagreement` carry no document and implement `Say`; their
`Display` is plain text as the viewer writes it (`tree::display_said`),
where a node no document says is words (`a node not in this
document`), its tag on the hover of a drawn sentence (GUI-DESIGN G4).
VR2 reads an unnamed variable "as a hex tag in diagnostics, as a node
does", which defers to the node's rule: the kernel keeps the hex, and
the viewer, following G4, says an unnamed variable by its reader or as
"an unnamed variable", its id on hover. The frame that draws one speaks
it from the landed document (`DocSession::landed_pair`), the one whose
ids it is spelled in: `frame::pick_refusal`, `frame::index_badge`,
`frame::held_edges_badge`, `frame::tool_notice` (through
`ToolNotice::said`), `Disagreement::notice`, the blend panel's target
line and the profile-on-a-face tool's latch readouts. A value carried past the frame
that made it keeps the document it is spelled in (`frame::Spelled`),
and is said in words from any other, its tags on hover: the held-edge refusal the
viewport leaves for the next frame's toolbar is one, since an `Open`
between the two lands another document. `BlendEvent::TargetLost`
names its node by the last label the document gave it, since no later
document holds it.

**The selection's verdict is spoken from the landed document too.**
`DocSession::standing` asks a picked entity's resolution of the run
that answers the shown document (`DocSession::name_run`: the landed
run, or a takeover's seeded one), or keeps its last verdict while none
does, so `pane::properties::standing_verdict` says its `ResolveError`,
and the node its `ResolveIndeterminate` waits on
(`session::Standing::said`), from the landed run's document, and says
whether a node is still in the document against the one the verdict
was asked over (`DocSession::standing_doc`). A node that
document no longer holds is said as the last document that held it
spoke it (`DocSession::selection_said`, through `Speaker::or_held`),
and so is a selected node deleted since, in the pane's heading: the
selection speaks its nodes when it is made and again from the shown
document after every operation, so a deleted node keeps the last label
it had. The open tool keeps its own for each node it holds, since its
picks outlive the selection (`ViewerApp::respeak_held`
after every operation): a seat's drop, the blend tool's lost target,
and the placement editor's drop say a node the document no longer holds by the
last label it had. A label the tool kept is used only for a node the
landed document no longer holds: the placement editor's same-copy refusal,
like its panel line, says a node the landed document still holds by
that document's label, even while a rename has not landed.

**Which text speaks the landed document.** Text that names a node the
picture shows — the recipe graph, the viewport's readouts, the
property pane's headings, a tool's panel line and its refusals and
drops, a form's held picks — speaks the landed document, the one the
picture is drawn from; text about what is being authored — a form's
create button, the profile pane's own heading, a batch's refusal —
speaks the shown or committed document it acts on. A
document that replaces this one drops what both hold
(`ViewerApp::document_replaced`): their ids are the old document's.
So is the Checks window: its report is the landed run's, and
`ViewerApp::checks_window` hands `frame::check_rows` that run's
document, from which each finding's body is said on its button and its
copies in its sentence. The report refuses another document, but a document's id
survives every edit, so handing it the committed version is the
call site's mistake to avoid, and the window's test holds it.

The landed document lags the committed one by a run. A sentence spoken
from it says the label the landed run was read under, so a rename that
has not landed yet reaches a badge at the next landing, and a line
message (made once) at the next act or the next time it is said. The
`frame::acts` argument above covers sentences spoken from the committed
document only.

**Every writer that can put a sentence on the line but one now comes
through the ranking.** Before the ranking sweep every one of them
reached the field without it — field assignments, one struct-literal
initializer at startup, and `frame::fold_status`, which answers in the
vocabulary and applied its verdict at `pane::viewport` without asking.
Each named its subject — `Message` is the only spelling there is — but
naming a subject is not asking the ranking. The rest now push onto the
frame's `notices`, which is why `ViewerBehavior` carries that field.
The writers are every write to `ViewerApp`'s `notices` under `src/`, a
grep rather than a type, so no number is kept here and no row counts
them (`frame`'s module header says why a counting row would guard the
wrong thing).

**The one exception is the startup initializer**, `app::ViewerApp::new`'s
`status: frame::startup_notices(…)`: the preferences file's complaints,
and the launch directory's when it cannot be read, written into the
field before the first frame, where the session's
first accepted act silently deletes them. Joining the notices is not
the fix — a complaint about the file as it stands is a read of held
state, so it wants a badge, and badging it means holding it and
deciding what retires it. That is
`work/vseam/startup-notices-need-holding-to-badge.md`.

**Delivering a retirement outside the ranking is not the same as
writing a sentence**, and the difference is what the count turns on. A retirement has
nothing to say and must NOT be ranked: `frame::cursor_status` returns
only `Keep` or `Expire`, so it can never put a sentence on the line and
was never one of these writers. `frame::deliver` is the door that
splits the two: news to the notices, retirement to the field. It is
the only door a policy's `StatusUpdate` fits — `frame::apply` takes
the ranking's `RankedVerdict` and nothing else — so a `Show` a policy
grows later joins the notices without its call site changing, and
handing a policy's verdict to the wrong door does not build.

**A missing file-chooser backend is not on the line at all**, and the
provenance rule above is why rather than a reachability accident. It is
probed once at startup and true for the whole run, so it is held state
a reader consults — and the read is the disabled Open…/Save As…
(and path-less Save) control with `platform::ChooserBackend::unusable`'s words as its
`on_disabled_hover_text`. A status route beside it once carried the
same sentence as a `frame::Message` with `Subject::Document`, i.e. on
the OUTCOME channel; no click could reach it, because one copy of
`ViewerApp::chooser` both gated the button and fed the policy. Ev ruled
the arm MISCLASSIFIED rather than merely unreachable (2026-09-09): a
whole-run environmental fact has no correct sentence on a line that
carries one frame's news, so the arm and its policy are gone and the
hover text is the whole surface. An empty-handed dialog under a
plausibly-present backend is a genuine cancel and was always silent.
**The sweep rule is over the FACT, not over the string.** The sentence
is composed on the value — `platform::ChooserBackend::unusable` answers
the gate and the reason as one `Option<&'static str>` — so a reader of
the sentence is a reader of the value; but a future route could still build
its own `Message` from `chooser.unusable()`, and a rule ranging over
readers of the sentence would stay green under it. So the population is
*every read of `ViewerApp::chooser`, this crate's only value of type
`platform::ChooserBackend`*: one, in `ViewerApp::toolbar_ui`, consumed
by the Open…, Save and Save As… controls, each a `match` on `no_chooser`
(Save's beside the session's path, since a Save with a path puts up no
dialog) that draws the control disabled with the `Some`'s words as its
reason or live on `None`, and nowhere else. (A build in a page draws
those controls from `ViewerApp::page` first and reaches none of them.) No
reader builds a `Message`, a `Badge` or a notice from it. What the rule
cannot see is a route that re-probes the environment instead of reading
the field — `platform::chooser_backend()` has one caller (the
constructor, `ViewerApp::assemble`), which is the fact that makes the
field the whole population rather than a sample. **This is the
argument's one full copy**: `ChooserBackend::unusable`'s own doc and
the toolbar comment at the two controls point here rather than
restating it. That each control is live exactly on `None` and shows
these words exactly on `Some` is held by `app.rs`'s
`a_dialog_with_no_backend_to_open_it_says_why_on_its_own_control`, not
by the type: a call site can still gate on one answer and explain with
another.

**A store that keeps no preferences is on the toolbar too**, by that
same rule and with the opposite answer at the control. Whether a
`prefs::PrefsStore` can hold anything is settled when the store is
built and true for the whole run — `prefs::Absent` always keeps
nothing, and the native `file::FileStore` keeps nothing where
`platform::prefs_path` found no config directory — so it is held state a
reader consults and `frame::prefs_badge` is that read, with
`Subject::Preferences` and `Tone::Advisory`. A write that was attempted
and failed is the other channel's (`frame::store_refusal`), which is
why the subject wears both. **The control is ANNOTATED rather than
disabled**, and that is where this parts company with the chooser: a
file dialog with no backend can do nothing, while the palette picker
applies the theme to the screen on the frame it is chosen and loses
only the memory of it, so disabling it would cost a reader the half
that works to protect the half that does not.

**The store is the party that words the condition**, as
`prefs::Unusable`, and the chrome renders its words rather than
composing its own; the crate carried two hand-written refusals for
this condition and no sentence for the reader before that. What is
mechanically held is that the two renderings cannot **diverge** —
`Unusable::refusal` and the badge are asserted equal — and not that
the condition has a single spelling: an identical literal written back
at a `save` is green, which was measured rather than assumed.
**The sweep rule is over the FIELD, not over the string, the name or
the target**: the population is every read of `app::ViewerApp::store`,
this crate's only `PrefsStore` value — three, all in `app.rs`:
`store.unusable()` at the guard in `remember_prefs` and again at the
badge beside the picker, and the `store.save` that guard stands in
front of. `store.load()` in the constructor is not one of them — it
reads the LOCAL binding, before the struct literal that makes the
field exist — and counting it is how this sentence first said four.
The population is complete because the field is private to `app` and
`prefs_store` has that one caller, and the count is held by
`frame_policy.rs`'s `the_readme_counts_its_two_populations_correctly`
rather than by this sentence. **Nothing here keys on `target_family`**: the
`cfg` alias at `app.rs` decides only which store answers, both answers
can be `Some`, and a browser build given a `web_sys::Storage` store
would leave the class on its own.

**The badges.** A `frame::Badge` carries its subject, a `frame::Tone`
(`Advisory` for a report, `Actionable` for a verdict a reader may need
to act on — the rule that a poisoned row stays `Advisory` is STATED by
`tree::RowStatus::tone`, a row's whole loudness, a violated assertion's
included, by `tree::TreeRow::tone`, and `pane::graph` and
`pane::status` read that value rather than arguing it at their draw),
an optional hover detail,
and a `frame::Affordance`: `Read`
for a label, `Opens` for a control,
which the advisory-checks badge is because a tooltip is the wrong home
for text a reader keeps open while acting on it. There is one member
per read — the at-rest verdict, the advisory checks, the nodes the
landed run failed, the product fault, the standing product, the budget's δ, the store that keeps no preferences, the
committed profiles this view cannot draw, the
held edges the index cannot name, and
the three display seams that hold a refusal (scene, pick index,
projection) — each a function of the typed value it reads, so each
one's SILENCE is a row a test can write. The checks badge is the one
member that is never silent: it is always drawn, in the advisory tone,
counting the findings by severity (`frame::CheckSeverity`, `unused` the
lowest) — `checks: clear`, `checks: 1 warning, 2 notes` — so whether
any check is flagging anything reads at a glance without reading as a
failure, which only a node that failed to evaluate does; a registry
that was run and refused reads `checks: refused`, its own words on
hover and in the window, never `not run`. The standing product
(`frame::product_entry`) is silent only while the product fault stands
in its place. The at-rest badge is
advisory for the same reason, whatever it counts. The profiles and held-edges
reads are the two members that HOLD nothing: each writer
re-takes its read every frame and the application zeroes it whether or
not the viewport drew, so it says what the last frame found. The toolbar draws
before the panes, so it trails the view it describes by one frame and
no more — a bounded lag, where a latch with no sweeper is unbounded. **The population is every
`frame` function returning a `Badge`, the most of them an `Option<Badge>`** — twelve — and that rule
ranges over the property rather than over the `_badge` naming
convention it happens to agree with today; it is complete because
`Badge`'s fields and its three constructors are private to `frame`, so
no badge can be built anywhere else. The count is held by
`frame_policy.rs`'s `the_readme_counts_its_two_populations_correctly`,
which scans the return types rather than the names. A door answers
the subject from the refusal TYPE it was handed, and where one seam's
refusal arrives as two types both name one constant, so its two
channels move together. `app::draw_badge` is the single draw and
`app::toned` the single tone-to-chrome mapping, read by that draw and
by a graph box's status indicator and a node status's badge, so what
`Advisory` looks like is
changed in one place or nowhere; what a click on a control means stays
at the call site, which is why the draw hands the response back and
names no window. `tree::RowStatus::badge`
is the same shape at the row rather than the toolbar.

**A failure is one value, and every surface that shows it draws that
value, never words of its own** (GUI-DESIGN G4, G6). The kernel writes
a failure's story once per decision, as a headline (one line, in its
lever's terms) and an account (the mechanism); its site is a mention the `Speaker` says
as the editor shows it; its numbers are told quantities in the
failure's notation (geom-core README, "A number told to a person");
its lever is data the viewer turns into offers: a sized lever leads
to its field with the bound beside it, and an act the failure fully
determines is one click. The viewport draws
the headline at its site: a callout anchored on the lit entity names the
failed node as a link and carries the headline and its offers, and the
stand-in body is captioned with the node it shows in place of the
failed one. The callouts together leave most of the picture free
(`CALLOUT_SHARE`), and the failures left out are said in one row in the
viewport's top right corner, whose place only the viewport's size decides
and whose hover names them all. Which failures are tried for a callout is
decided by whether their site has a point on the model, those that have
one first, and never by the camera. The order callouts dock in at the top
edge is its own: those with no point on the model first, then those whose
point has left the view, so a callout that loses its point never pushes a
standing one. The status section at the top of the Properties pane
(`pane::status::status_ui`) draws a selected node's whole row: its
badge or what its value says, a failure's headline and account, the refusals they
carry, its site (with `marks::say_unlit`'s word on each entry the
picture lights nothing of), the link to the node to repair, the
pointer at the node a poisoned one is downstream of, why an assertion
has no verdict, an instance's standing, and the acts the failure
offers. A status arriving or leaving there moves no row under the
pointer, on any frame, and nor does anything else the pane keys as a
block arriving, leaving or changing height above the pointer: each
part of what is said about the selection (its header, each piece of
its status keyed by what it is and each of its offers on a line of its
own, the display heading and toggle apart, why there is no free-move
probe and the probe or its recourse apart, the product's sentence and
its button apart, each placement offer's sentence and its button apart,
the sweep forms), a profile row's fields, the
refused sentence under a profile row or a slot row (the doors under it
in no block), a `Close loop` offer, and the profile editor's verdict
(`pane::hold`). Nothing a person can point at sits under a changing
part of its own block, and a control others can arrive ahead of has a
line of its own; where a block holds several pointables they change
together, as one thing (a profile row's fields, a status's pointers,
the selection's header). A press that changes what the pane edits is
not pressed twice (`pane::hold::judge`): a second one within egui's
click distance of where it landed, and within its double-click time of
its release, never reaches the pane, so a double click on a tool's
**Close** is not one on the **Delete** that comes to stand there; nor
does one within them reach what was behind a menu the first press closed.
Every other press is taken. While the pointer is on the pane's
rows, room a block above it gives up is left reserved, and room it
takes comes from that reserve and then from a scroll, drawn again
before the frame is shown. The reserve and the scroll are given back
when the pointer leaves the pane, when it rests past the end or beside
the widest of what the pane draws, and when the selection changes. The
tool forms at the pane's top are not held. The node's recipe graph box keeps its status as a glyph at
its tone, a link that selects the node and so opens its status, and
draws none of the words. The toolbar's `frame::failed_badge`
names every node whose row is `Failed` (`tree::failed_rows`, the
rows' own reading) as a link to it, loud,
and says where and never what; a row the failure merely reached is
`Poisoned`, quiet, and is not named. Every other surface a failure
reaches is quiet and points at the node carrying the cause: a held
selection that no longer resolves is a state and never an error
(`session::Standing::said`, drawn quiet by
`pane::properties::standing_verdict`), saying `this face waits on
"Intersect 1", which failed` with the node a link, and a pick whose
node is gone reads as not in the document; the pick is kept, and
resolves again when its node does. `tree_badges`'
`every_surface_names_the_row_the_tree_names_for_a_chained_node` pins
what it can reach headless: of the rows only the failed one is
loud, the failed badge is loud and names exactly the failed rows, the
product badge is silent, and the held face's words name the failed
row; `pane::properties`' `verdict_tests` pin that every verdict is
drawn quiet. `pane::status`' `a_failure_is_said_once_in_its_status`
fails if the status paints one of a failed row's words other than
once, `pane::graph`'s `every_box_is_named_and_no_failure_is_said` if
a box paints any, and `scripts/gates/viewer-rosters.sh`'s
`failure-read` census marks the production code that reads them. **A link followed is navigation, not a pick**: every
mention, pointer, badge and offer link hands the frame
`SessionOp::Follow`, which the session performs as a select and
`tools::Tools::feed` passes over, so only a viewport pick or a
click on a graph box seats an open tool. `scripts/gates/viewer-rosters.sh`'s
`select-pick` census holds every production `SessionOp::Select`, each
marked at its site as a pick.

Notices — a tool's declined pick, a survival drop, a
`frame::Withdrawal`, an accepted edit's `Maintenance` row (a name
stranded or rewritten in place; a placement's dropped values, said once
per placement by `Maintenance::values_dropped`) — are
typed values with `Display`, joined into rank
2 by `frame_status` with one separator. None of them composes prose
about another value's failure: the failure renders itself, and what the
chrome adds is its own subject. A refusal outranks them, and the ones
nothing will ever say again (`frame::Retold::Never`) ride beside it on
the same line rather than under it. `frame_status`'s `# The ranking`
states that rule once; which notices it admits is answered by each
door that makes one, since `Message::new` has no default.

**The line is composed at two levels and they are two marks.**
`frame::NOTICE_SEPARATOR` goes between two of a frame's notices;
`frame::LIST_SEPARATOR` goes between the items of a list ONE notice
carries — a `Withdrawal`'s causes, which its counted preamble
introduces. One spelling served both until a frame could hold two
notices, and then a reader could not tell a boundary from the notice
talking, because a notice is free to write the mark inside its own
sentence and two of them do. The boundary is
`frame::NOTICE_MARK`, and `frame::Message::new` — the only door, the
fields being private — takes that mark out of every text that reaches
it, while the one constructor that writes it takes `Message`s rather
than strings, so the only way to a boundary mark is to have had two
notices and `line.split(NOTICE_SEPARATOR)` returns exactly the ones
that went in. **The enforcement is at the door and not at the join**: "no
notice contains the separator" is a claim about strings that no
signature carries, and the door is the one place where making it true
costs nothing a reader sees — no producer writes a bullet, and a door
that refused one would be reachable from the keyboard through the δ
field's echo of what was typed.

**One level in, the same claim is held by the ELEMENT TYPE, because
there is no mark left to take.** `Display for Withdrawal` joins a
withdrawal's causes with `LIST_SEPARATOR` and joins them flat, so a
cause whose own sentence writes one reads as an item more than it is.
Every mark still available there is punctuation a sentence is entitled
to, and a door that rewrote one would show a reader words its author
did not write — so what the crate holds instead is the population the
claim ranges over. `display::AdmissionFault` is what the two admission
tests answer and what `Withdrawn::cause` stores, so the sentences that
must not carry the mark are its arms', another cannot arrive without an
arm there, and `DisplayFault::NonRigidFrame` — which writes a
`LIST_SEPARATOR` inside one sentence — is outside the type the join
can reach. The claim over that population is
`a_withdrawn_cause_never_carries_the_list_mark`, and the join's
invertibility is `a_withdrawals_cause_list_splits_back_into_its_causes`
(`crates/viewer/tests/frame_policy.rs`).

**The third consumer was the second level misread.** The preferences
file's startup notices were joined with `LIST_SEPARATOR` as though they
were one notice's list. They are not: nothing counts them and no
preamble introduces them, so there is no enclosing sentence for them to
be the items of — an unknown key, an unresolved theme name and an
unresolved preset name are separate pieces of news that happen to share
a subject. Neither hold above was available to them either. A notice
may write a `LIST_SEPARATOR` inside one sentence (`Notice::UnknownTheme`
does), so no claim about the sentences holds; and a `prefs::Notice`
echoes what the user's file said — a key, a theme or preset name, a
unit symbol — where a TOML key or string may contain any character, so
no second mark could have been out of band. So
`frame::startup_notices` builds one `frame::Message` per notice and
joins them with `frame::Message::joined`, which puts the startup line
under the same hold as a frame's: the boundary is the bullet, the door
takes it out of every text that reaches it, and the line splits back
into the notices it was made from. The claim is
`a_startup_line_splits_back_into_the_preferences_notices_it_was_made_from`
and `a_startup_notice_echoing_a_key_that_holds_the_boundary_mark_still_splits_back`
(`crates/viewer/tests/frame_policy.rs`). The door takes
`frame::StartupNotice`, one arm per source — `prefs::Notice`, which is
what both the file's own complaints and the theme, preset and unit
resolutions produce, `prefs::PrefsError`, `prefs::StoreError` and the
unreadable launch directory — each rendered by its own `Display`. That
bounds where a startup sentence comes from, not who may build one: the
arms are public over public types, and `Notice::UnknownKey` takes any
text. The separator guarantee does not rest on that type either: what
holds the line is the door each notice passes through, not the arm it
arrived as.

**What is NOT a consumer, and the test rather than the list.** Sharing
the spelling is not membership: `LIST_SEPARATOR` is `"; "`, two
characters any sentence may use. A site is a consumer only if the mark
separates the items of a list ONE `frame::Message` carries, introduced
by a counted preamble — the test the third consumer failed on, applied
forwards. One site in `crates/viewer/src` writes those two characters
between items of its own and is NOT a consumer by it, because it
reaches no `frame::Message` and nothing counts or introduces its items:
`seats::picks_line`, which composes the seated panels' held-picks
line — every seated panel reaches it through
`seats::seat_line` and the boolean panel's member list through
`BooleanTool::line`; the blend panel's held-picks line is drawn in its
own panel and lists nothing, and a mate row's seats are drawn a side at
a time (`PlacementEditor::seats`). Its doc comment carries
the argument, and why the mark earns no constant of its own either.
**The list is disposed, not swept**, and deliberately. Neither
available pattern is the property:

    rg -n '"; "' crates/viewer/src

prints the constant, `picks_line`'s join and the doc comment that
argues about it, and would miss a second composition whose mark sat
inside a format string; while

    rg -n '"[^"]*; ' crates/viewer/src

prints every sentence in the crate that uses a semicolon. Between the
two there is no pattern for *joins its own items*, so what this section
holds is the test, run against the site it has been run against.

### The app driver, split for size

`app` is a driver, and a driver too large to read is still a driver.
`app.rs` keeps `ViewerApp`, `ViewerBehavior`, the frame loop,
`perform_batch`, `sync_scene`, `apply_status`, `Pane`,
`initial_layout` and the entry points; `pane::{viewport, features,
graph, properties, create, view}` hold the `*_ui` functions that draw each
pane, one module per pane, and `pane::captions` the viewport's captions of
spaces; `widgets` holds the free helpers over
`egui::Ui` that those panes share, and the one `app.rs` shares with them
(`widgets::message`, below); and `gpu` holds the wgpu viewport
renderer, which names `eframe::wgpu` and could not be a vocabulary
under any reading; `app::leave` asks before the document goes;
`app::page` holds the file controls of a build that
runs in a page; and `app::drive` holds the whole app in a context
with no window, fed pointer and key events and read back as the text
it painted, for `tests/` and the `drive` example. The table above is where that roster is kept.

**Splitting a driver across modules does not make the pieces
vocabularies.** The test is a module's ROLE, not its size or its file:
each of these names `egui`, and `widgets::delete_button` takes a
`&DocSession` because the wording it draws is the session's own
answer. That is the driver side of the rule behaving normally. Reading
the `use` block still decides it — the check says what a module IS,
not merely whether it is a vocabulary.

`app.rs`'s header claim — *toolkit adaptation, and nothing else* — is
true of the file rather than a claim it has outgrown.

**Where a MESSAGE wraps is a question about the region, so it has one
home**: `widgets::message`, with `widgets::message_link` and
`widgets::message_toned` beside it. `egui::Ui::wrap_mode` answers from
the `Ui`'s own `egui::Style::wrap_mode` if something set one, else
`Extend` inside a grid, else the layout's — and nothing in this chrome
sets a style wrap mode, so a label's wrap is decided by the layout it
happens to be in. A whole sentence — a refusal, a fault, a check
finding, the status line — is not what either of the layout's two
answers is for: in an ordinary horizontal row it is laid out at
infinite width and drawn past the region's right-hand edge, and in a
wrapping row every line after the first is placed at the region's left
edge rather than under the sentence's first.
`widgets::message` lays the sentence out at the region's own width and
hands it over already laid out, which is the one path egui neither
extends nor re-places; it asks for the wrap explicitly, so a future
context-wide `Style::wrap_mode` would move every other label in the
chrome and leave a message where it is. `widgets::message_toned` adds
the voice, through `app::toned`, so what `Advisory` looks like stays
decided in one place.

A kernel `Sentence` — a refusal, a finding, a notice, a relation entry,
a heading that names a node — is drawn by `widgets::sentence`, on the
same wrap: one galley, one section per run, so it breaks where its text
would. Each mention `relations::link` answers for the document on
screen (its id spelled in that document, and the document still
holding it) wears the chrome's one link look (`widgets::message_link`
wears it too), and a click on its characters selects it; any other
mention is drawn as words. The sentence is a label over its galley, so
it selects and copies as any message does. A `frame::Message`
holds its `Sentence`, never its text, so the status line keeps its
mentions; a refusal is said by the document it was raised in
(`frame::refusal_speaker`), and a door that says one in no document is
named so (`frame::frame_status_untargeted`,
`frame::refusal_message_untargeted`).

The region is taken down to a floor and no further:
`widgets::message_floor` is the widest number `readout::number`
returns (`widgets::widest_number`, over `readout::widest_render`) and
one space after it. Below the floor a message stops narrowing and the
pane's `ScrollArea::both()` scrolls — and a line never breaks
inside a number `readout` renders. The toolbar is the exception that
does not wrap at all: its two rows, the controls and under them the
reads followed by the status line, are each one line of a fixed height
(`app`'s `toolbar_ui`, `fixed_row`). The floor is the toolbar's width
contract too: at or above it the controls a row cannot hold fold into
a menu at its end, the least used first, so every control is in the
panel; below it the toolbar is laid out at the floor and scrolls
sideways as one unit (`sideways`, which has no scroll bar to take a
click and draws a cue at a clipped edge). The second row is laid out
at unbounded width and scrolls on its own, so a badge, the canceled
line or the status runs on along its row rather than making the
toolbar taller. `widgets::message`'s doc says why the space
is there and what the floor does not cover, and states the rule for
which texts are bounded by characters and which by their region.

Its call sites are `app.rs`, `app/leave.rs`, `pane/create.rs`, `pane/profile.rs`,
`pane/properties.rs`, `pane/status.rs` and `pane/view.rs` — a roster
this page states twice (here and in the module table above) and
therefore does not keep by hand:
`widgets::roster_tests::the_message_roster_is_what_the_crate_actually_calls`
re-derives it from the crate's own source.
`widgets::message_tests` holds the measurements — that the sentence
fills the region it is in rather than a width of its own, across three
region widths; that below the floor it stops narrowing and never breaks
inside a rendered number; that egui's own scroll container hands its content the
visible width rather than an infinite one, so a pane that scrolls both
ways still wraps its sentences instead of answering with a scrollbar —
and `app`'s `the_toolbars_status_line_is_one_line_at_every_width`
measures the status line in the real toolbar, with
`the_toolbars_status_line_is_drawn_inside_the_panel_at_every_width` and
`a_status_line_wider_than_its_region_scrolls_to_the_rest` beside it.

**Startup is split by what it needs, and the two context-wide styles
are on the deviceless side.** `ViewerApp::new` takes an
`eframe::CreationContext` and does one thing with the device — building
the viewport renderer into the frame's render state — and
`ViewerApp::assemble` is everything else: the document, its evaluation
and tessellation, the camera, the preferences, and the two styles those
preferences set on the `egui::Context`. The resolved palette's polarity
is stated before anything is drawn, so a window cannot open on one
ground and turn over to the other a frame later; the chrome's numeric
rule goes onto the context's styles, so a field that never reached
`widgets::number_field` still says what it holds. **Each is held by a
row of `app`'s own** —
`startup_states_the_resolved_polarity_on_the_context` and
`startup_installs_the_number_rule_onto_both_of_the_contexts_styles`
— reading the context after `assemble` and before any frame, which is
where the installs claim to be in force. Both reads
are behavioural: a `NumberFormatter` compares by `Arc::ptr_eq`, and a
polarity is read as the preference the context states and the
`dark_mode` a first frame would paint. **The population is two because
the context reaches nothing else** — `assemble`'s `egui::Context`
parameter is used at those two calls and at no third — so the sweep
that would find a third install is a grep for that parameter. What the
device half installs is held by nothing here and cannot be: a render
state wants an adapter, which is the same wall
`gpu`'s `every_pass_builds_on_a_real_device` stands at.

Two items move out of `app` to modules that already own their
subject rather than to new ones: `view_of` to `screen`, and
`heading` to `sketch` — both are geometry over values the receiving
module already defines, and neither names `egui`.

### What a vocabulary reads, it is handed

`pickcache` and `parts` each took a `&DocSession` as a read-only argument —
`PickCache::sync`, `PartChooser::opened` and `PartChooser::rescan` —
which made the rule above false of the tree at five sites, and false
before `viewer-module-kinds.sh` existed to find them. Ev ruled
(`#1883`) to **hoist the read**, not to widen the rule: the session
mints `pickcache::IndexInputs` (the landed pair, its generation, ε) and
`parts::PartCensus` (the directory scanned and what the scan answered),
and the two vocabularies take those. *No vocabulary may name a driver*
stays unqualified.

**The reason generalises and is worth more than the answer, and this
is its one home** — the values point here rather than restating it.
The two branches are not symmetric in reversibility. Hoisting keeps widening
available: if the values turn out to be a bad trade, the rule can still
be widened. Widening first does not keep hoisting available — the
clause gets relied on, and by the time anyone wants it back there is a
set of sites written against it. *"Easy to switch to b later and hard
to do the reverse"* is the test for any fork between a strict rule and
a rule with a clause, and this is its worked instance.

What it costs is a value per reader and the derivation moving into the
driver, which is the direction the boundary already allows: a driver
may name a vocabulary. What it buys, besides the rule, is that the
reads are now stated — `IndexInputs`'s four fields are read together
because they are SET together, which the old three-accessor
destructuring spelled out by hand at the call site.

The gate's exception machinery stays, empty. An entry is
`FILE|NEEDLE|COUNT` and is site-granular, so it cannot outlive its
reason: fixing a site without lowering the count reds, which is how
these two retired in the same PR as the seam they described. That
granularity was offered as evidence to `work/code-quality/D103.md`
(*"the allowlist is file-granular while its justifications are
per-seam, so later bounds inherit ratification"*). **D103 is unruled**,
and the entries retiring is more for it to weigh rather than a
withdrawal of the offer: a per-seam entry ended when its seam did, in
the same change, which a file-granular one would not have. That
argument is made where the entries were deleted, in
`scripts/gates/viewer-module-kinds.sh`.

### The seam modules are a chain; the crate is not acyclic

The rule above is about what a module NAMES and says nothing about
cycles between vocabularies, so a cycle here breaks no clause — and
`evalseam` and `pickcache` held one anyway, because the index seam's payload
and the policy that drives the seam were the same file. **Neither of
the obvious repairs reaches it**: a third module for the index seam
relocates the cycle (`IndexDone` carries a `PickIndex`), and hoisting
the seam's request and answer types does the same. What the cycle is a
symptom of is that one file held two layers with the seam running
between them.

So the modules are a chain, each naming only what is below it:

    generation  ←  pickindex  ←  evalseam  ←  pickcache

- `generation` is `Generation` and the memos keyed by it, depending on
  nothing. A `Generation` is a request counter, not part of either seam's
  machinery, and six modules compare one;
- `pickindex` is the index and every query over it — the structure a
  build produces;
- `evalseam` keeps EVERY seam and therefore **every one of its
  threads**,
  which is the property that made this shape win: *the one place in
  this crate that owns a thread* stays one sentence;
- `pickcache` is the index's LIFECYCLE over the seam — what a build is
  handed, when one is asked for, and what a pick means while there is
  none.

The two moves only work together. `Generation` alone leaves
`PickIndex` beside `PickCache`, so `evalseam → pickcache → evalseam`
survives on the seam types; the split alone leaves `pickindex` needing
`Generation` from `evalseam`, which needs `pickindex`. (Ev, 2026-09-06.)

**The chain above is four modules, and the crate around them still
holds a ring** — said here because a picture of a chain is exactly the
sentence that stops the next reader looking:

    pickcache.rs:61   use crate::pickindex::{PickIndex, PickIndexError}
    pickindex.rs:81   use crate::session::{…, SessionOp}
    session.rs:78     use crate::pickcache       (for `IndexInputs`)

`pickcache → pickindex → session → pickcache` is live, it predates the
seam split — at that split's merge base the same ring was two modules
long, this file naming `session` and `session` naming it — and it is
held open **on purpose**, by the hoist argued for in *What a vocabulary reads, it is
handed* below: the session mints `pickcache::IndexInputs` so that the
vocabulary names no driver, and the price of not widening the rule is
that the driver's own module names the vocabulary back.

So the two rings are different diagnoses and only the first is fixed
here. `evalseam ↔ pickcache` was **one file holding two layers** with a seam
running between them, which no placement of the seam could repair —
that is what this section is about. `pickcache ↔ session` is **a vocabulary
and its driver trading a minted value**, which is the boundary rule
working rather than failing. Nothing in this section generalises to the
second, and `work/view/seam-split-leaves-a-cycle-through-the-session`
is where the question of whether it should be broken at all is kept.

### The Recipe graph pane

`pane::graph` draws `DocSession::recipe_graph`: `graph::RecipeGraph`
over the landed pair, each box wearing its node's row
(`DocSession::tree_rows`, `DocSession::node_row` and the graph read
one pair and share one dressing), so a box and its node's status say
the same. It stands above the Properties pane in the starting layout
(`app::initial_layout`), and like the viewport it is drawn outside the
chrome's scroll container: it pans and zooms its own canvas. Its tile
is given what the graph needs (the height it would draw in at zoom 1,
`GraphClicks::wanted`) up to a modest cap, `app::GRAPH_SHARE_CAP` of
the stack, about what a four-row feature tree took at the real
window's size (`ViewerApp::fit_graph_share`). The two panes are read
together and Properties is where the work is typed, so Properties keeps
that room, and a larger graph is fitted, zoomed out, into the strip it
has. A divider the user drags is theirs, and the sizing stops. While
nothing has moved the camera, a canvas the sizing resizes is fitted
again. A document opened or created starts the pane afresh, fitted.

**Where the boxes go is a function of structure.**
`RecipeGraph::layout_input` hands `graph_layout::layout` one size for
every box (`graph::BOX`) and each arrow between two boxes, weighed by
`graph::ArrowClass::weight` and keyed by its place among its reader's
reads. A name or readout longer than the box is elided where it is
drawn, never widening it, so a value edit moves no box
(`tests/recipe_graph.rs`'
`a_value_edit_leaves_every_box_size_and_the_layout`). The pane's
`GraphView` keeps the layout beside the input it was laid out from and
lays it out again when the graph's input differs: it is current or
absent.

**A box** draws, on its first line, its status indicator, its kind
glyph (`graph::kind_glyph`) and its name (`tree::headline`); on its
second, its readout (a measure's value, an assertion's or a
clearance's verdict in its tone, an empty value's part) and its
badges: the placed badge (`»`, with the count of placements past one),
and `↻` on an instance whose
part's file holds another version, whose words the box says on hover.
A box nothing uses is drawn faded. **The indicator is a glyph, never
a word**: filled for a node with a value, crossed for one whose own
operation failed, half filled for one poisoned upstream, hollow for
one never run. The shape says which; the row's tone, through
`app::toned`, says how loud, so a failed node's is also the actionable
colour. Its words
are the status section's (`pane::status`), and
`scripts/gates/viewer-rosters.sh`'s `failure-read` census admits the
pane's one read of a failure, the glyph's, and holds the badge word to
`pane::status`.

**An arrow** is drawn solid for a read of material or shape, dashed
for a reference seat's, dotted for an observed read
(`pane::graph::Line::of`), with a head at its reader.

**What a click does.** A click on a box hands the frame
`SessionOp::Select` of its node, a pick, which an open tool takes; a click on its indicator hands
`SessionOp::Follow`, a link followed, which opens a node's status in
Properties and seats nothing: a failed node's own, and a poisoned
node's cause's, the node its status points at (G4). The pointer over a box writes
`ViewerBehavior::row_hovered`, the slot the viewport lights a
clearance's witness by. The
first frame fits the whole graph, as the pane's **Fit** button does; a
drag pans and the wheel (at the viewport's rate per notch) or a pinch
zooms about the pointer, unless a window or popup covers it. A
selection made outside the pane brings its node's box into view by the
least pan (`Camera::brought_into_view`): none when the box is already
wholly on the canvas, and otherwise only as far as its nearer edge
needs. One made by a click in the pane does not pan, so a box clicked
stays under the pointer, and the find field centres the box it finds.

**The keyboard and a screen reader reach every box.** Each box is a
focusable widget whose `WidgetInfo` says its node's name and status
word, so AccessKit reads the status the box draws only as a glyph.
A box off the canvas is still registered, though not drawn, with a
rectangle cut to the canvas so no pointer lands on it. Tab reaches it,
and focus on a box brings it into view by the same least pan, a frame
later.

**The label driver reaches the boxes** as it reaches any row: each
name, readout and glyph is a painted galley, which
`app::drive::landed_in` reads off the frame, and a click at a name
lands inside its box. A galley keeps the whole text it was laid out
from, so a name the box elides is still found by the full name. A box
off the canvas is not drawn and is not found.

### Zoom to fit frames what is drawn

Every fit — the toolbar's **Zoom to fit**, and the fits that startup
and a replaced document book through `pending_fit` — frames the **drawn extent**:
the world box around what the viewport hands the GPU as geometry on
that frame. That is the scene's drawn corners (`SceneMesh::bounds`),
every committed profile's loops and every drawn preview's loops
(`marks::LegLane::extent`), joined by `pane::viewport`'s
`drawn_extent`. All three are one rule, `narrowing::drawn_box`: the
box of the `f32` corners that crossed the display seam, widened back.
A preview with a loop that draws nothing (none of its sides has both
its ends written) draws nothing and frames nothing; a loop of one
vertex frames its point. The previews' step marks are not in it, nor is
anything else sized by the view: a fit that framed them would depend on
the camera it is choosing. Nor is a preview's
construction — the two sides each fused fillet step's fit was handed,
whole, each with a heading mark at its anchor, and the fillet circle
the fit found (`sketch::drawn`, out of the preview's own replay),
drawn in their own lane under the kept pieces, and drawn when the
step's fit refuses too: a carrier is a whole circle, and one large
enough to fillet against would frame the profile as a speck. So a
frame builds the
geometry lanes, derives the extent, fits, folds the pointer's events,
and only then sizes the marks against the camera that settled — one
pure function, `pane::viewport::frame_camera`, whose order a row
holds. The fit reads
drawn positions and nothing else — no placement, product or document —
so it holds over whatever the viewport composes.

**Absence is a value.** The extent is an `Option<Aabb>`, and `None`
means nothing is drawn; a hidden part is not drawn and does not frame.
What that frames is the camera's (`Camera::fitted`): no extent frames
the world origin, and an extent too small to hold a zoom band (a lone
point) frames its centre, both at `camera::DEFAULT_FRAME_RADIUS`. The
orientation is kept, as in every fit, and a clean default fit says
nothing. `CameraError::DegenerateScene` is left to `Camera::new`
handed a non-positive radius, where refusing is right.

### A pick id is one index's word

`PickIndex` holds an `IdMap` keyed by a `PictureKey` — the landed
generation, the δ its copies were tessellated at, and the bodies the
author's toggles show (`world::Shown`), one value because it is one
question — and every id in the drawn mesh's per-corner `ids`
was minted by the id map of the index that built it. So an id is only a name in the alphabet of the
index that minted it, and reading one through another index resolves it
to whatever that index happens to keep at the same number.

**The index in hand is not always the index on screen.**
`ViewerApp::sync_scene` keys the scene to an index's `PictureKey`
only on a successful rebuild; a refused one draws nothing and leaves the
scene with no key, so a landed index over a refused rebuild is a newer
index beside a picture no index minted, and nothing retries it while
the display revision and the focus set hold still. The startup mesh is the same
shape from the other end: `scene::scene_of` builds it before any index
exists and every corner carries `IdMap::NOTHING`.

**An index covers the bodies it drew, and a refused one draws
nothing.** `PickIndex::build` walks every drawn body
(`world::Picture::showing`, over the key's shows); a node whose build refuses (no value, no
body, a tessellation or indexing refusal) is held in
`PickIndex::undrawn` with its reason and gets no part, no ids and no
window, so the id map stays one-to-one over the drawn bodies and a
failure takes away its own picture and no other.
`frame::index_badge` says an undrawn body, `Actionable` and by name,
only where no `Failed` or `Poisoned` row stands for it
(`tree::cause_row`): that row, worn by its graph box and said by its
status, is the notice for a body with no value.
The index refuses as a whole only for a fault of its own (`Ids`,
`DrawnTwice`, `Names`), and `sync_scene` then puts
`SceneMesh::nothing` on screen with no `PictureKey`, under the badge,
as it does under a refused scene rebuild. An older picture stays only
while a build is in flight, or after a canceled evaluation, which the
toolbar says (`app::CANCELED_LINE`).

**So a pane sorts its reads of the index by what they are about**, and
the sorting is a rule about currency rather than about which fields
happen to be in hand:

- A read about the **document** — what is under this cursor, what does
  a click mean — takes the index with the session's evaluation, because
  that is what resolves a ray into a face — `PickIndex::op_under` in
  the viewport, `BlendTool::load_all_edges` behind the create pane's
  all-edges button.
- A read about the **picture** — an id the id pass produced, or a mark
  the shader composites against the drawn corners — goes through
  `drawn_index`, which answers `None` unless the index in hand is the
  one whose id map minted those corners. The whole key is asked,
  through `PickIndex::current_for`, which takes a `PictureKey` and
  nothing smaller: a δ typed while the document stands rebuilds the
  index at the same generation over a different tessellation, so
  generations alone would read as co-identity while checking something
  else — and a door that takes one value cannot be handed one half of
  it.
- A read of the index's **identity alone** — `PickIndex::generation` as
  half the id query's key — resolves nothing and needs neither. It is
  the one read that wants less than a picture, and it says so by
  reaching past `PickIndex::key` for a named half rather than by
  comparing one.

**The pick asks `drawn_index` too, and for a different reason.** The
sorting above is about currency, and nothing about a pick is false by
construction across two pictures: a click resolves a ray through the
index and the evaluation with no id and no mesh in sight, and would
answer correctly about the document. What it would answer about is
geometry the screen is not showing, and a selection the user cannot see
is a worse outcome than a click that says why it did nothing — so **a
pick over a picture the index in hand did not draw is refused** (Ev,
2026-09-15). The predicate is the picture-side one, unchanged; what
differs is what happens on `None`. A picture-side read skips silently,
because a mark nobody can draw is nothing to say. The pick path refuses
**typed**, on the status line, because a click is an act the user made
and got nothing for — `pickcache::NotIndexed::AnotherPicture`, the one
arm of that vocabulary that is not about an absence, beside the two
that are. The create pane's all-edges button is NOT covered: it is a
button in a panel rather than a cursor over the picture, so the ruling's
premise — an answer about what the screen is not showing — is not made
there.

**What retires that refusal is a scene rebuild**, where the other two
arms wait on an index build. Both seams sit under `Subject::Display`,
so the subject `frame::unindexed_refusal` reads off the type is right
for all three arms; the arm's own doc says which event it is waiting
for, so a later split of that subject has the fact it would need.

**The id query's key is the picture AND the index**, which is the same
rule met from the other side. `idpass::IdQueryLog` holds a query open
while its answer still describes the cursor, and that answer is an id
the GPU read out of one picture, resolved through one index's id map —
so `idpass::IdSubject` carries both halves, `ViewerApp::revision` for the
picture and the index's generation for the alphabet. **Neither half
subsumes the other.** `sync_scene` rebuilds on a display-revision or
focus-set change at a standing generation, so hiding a part draws ids
the generation cannot distinguish from the ones before it; and a rebuild
`sync_scene` REFUSES does not bump the revision, so an index that landed
over one is a new generation beside the picture already on screen. A key
carrying one half holds a question that should be re-asked, and a held
query keeps the last answer MATCHED — so `idpass::compare` finds a
fresh ray answer against a GPU answer about a different picture and
reports it as *the two picking paths disagree*, which issue #1097 §4
tells an operator to read as an `R32Uint` clear fault.

**What produced the rule.** The population is *a site that uses the
`&PickIndex` a pane was handed*, and there are **eight**: five about the
picture, two about the document, one the identity. It is derived in two
steps, because neither alone produces it. `ViewerBehavior::index` is a
field, so `self.index` finds every place a pane takes one — four
bindings, in `pane::viewport` and `pane::create`, and a pane that grew a
fifth would appear there. It does **not** find the uses: the five
picture-side ones read a binding called `on_screen`, and a name is not
a pattern, so each binding's scope is read in order instead.

### `Refusal`'s delegation discipline

`Refusal` has two kinds of arm and the rule is where the failure's
*owner* is:

- **A delegating arm** (`Edit`, `Dimension`, `Parse`, `Io`, `Display`,
  `SlotUnit`, `Workspace`) exists where a module below layer 3 already
  owns the failure and its wording. Layer 3 adds nothing but the
  ranking, so it stores the payload and forwards the text.
- **A flat arm** exists where layer 3 is the only place the fact
  exists: there is no gesture in flight, this instance is itself, the
  seat wanted a different node kind.

Each of those examples names a fact `apply` has been read for and does
not hold — `edit.rs` has no self-instance arm, and `DocEdit::InsertNode`
checks a seat's input for EXISTENCE and not for KIND. That reading is what puts an arm in this list; a fact that
merely feels like layer 3's is how the list acquires a member the door
already refuses.

`rank` stays a separate axis, and names every `Refusal` arm (*A
policy over an enum names every variant*, below). It does so one level
down too, on the one arm whose rank is a per-payload decision: `Display`
walks `DisplayFault` arm by arm and walks the admission family inside
it. `Edit` and `SlotUnit` forward whole vocabularies at one rank each and
that IS a default, argued at the arm. The remaining cost — an arm
ranked wrongly — is accepted, because the alternative of deriving a
rank from the arm's shape would make the ordering unstateable, and the
ordering is the part users see.

**A flat arm must not restate a refusal a door already gives.** That is
where the rule bites, and `delete_node` already states it in the code:
*an id the document does not hold takes the single-edit path so the
typed refusal comes from the door rather than from here.* Pre-checking
in layer 3 what `apply` refuses is two spellings of one rule, and the
delegating arm exists to carry the door's answer unchanged.

**A lookup is not a pre-check.** Opening a gesture on a variable needs
its dimension; that looks
the variable up whether or not an edit ever follows, so a flat arm is
the honest answer when the lookup fails — `NoSuchVariable` for an id
the document does not hold. What separates the two cases
is whether an edit is about to be committed that would refuse on its
own.

### The G1 machine is held once

Two gestures implement G1's preview/commit shape — the value drag
`DocSession` owns over a slot or a document variable, and the
free-move probe `DisplayState` owns over a shown space's frame — and
their three transition rules are one value, `g1::Slot`:

- a **begin** refuses when one is already in flight, and validates its
  target only once the slot is known free;
- a **preview** REPLACES the value in flight rather than composing with
  it, and refuses when nothing is in flight or when the operation names
  another gesture;
- a **commit** lands exactly one value, and a gesture that never
  previewed lands nothing.

**They are not one type and this is not a step toward making them
one.** They own different value kinds (a `SlotValue` against a
`Frame`), different validation (a slot's driver and dimension against a
rigid-motion check on a shown space's frame) and different side
effects (a scratch `Doc` and an evaluation request against a display
revision). What is shared is the transitions, and a generic over the
rest would be a type nobody has a use for. DI5
(`crates/editor-core/IDENTITY.md`) keeps a probe's commit a `moves`
entry, keyed by the space's `Space` variable, and writes nothing to the
document.

**What the shape makes impossible**: `g1::Slot`'s in-flight state is
private to its module, so no caller can read it, take it or replace it
except through `begin`, `preview`, `commit`, `cancel` and `discard`. A
rule about the transitions cannot be spelled anywhere else, so one
cannot be fixed in one gesture and left broken in the other. **What it
does not do** is make a NEW shared rule land there rather than in both
callers: the closures each door takes are the caller's own, and a rule
written inside one of those is written for one gesture.

**The vocabularies stay apart, and are declared once each.**
`session::gesture_words` says `NoGesture` / `GestureInFlight` /
`WrongGesture` and `display::free_move_words` says `NoFreeMove` /
`FreeMoveInFlight` / `WrongFreeMove`; `g1::Refusals` is the struct they
are handed in as, named rather than positional because three arguments
of one type sit one transposition away from a door that says *finish
the drag first* where it means *no drag is in progress*. They are
different vocabularies about different subjects and holding the rules
once is not a reason to merge them.

The precedent is `widgets::drag_ops`, one layer up: one mapping from a
`DragValue` to the four operations, over both vocabularies, and its own
doc says what the two hand-written copies before it cost. This layer
had the same two copies and no such guard;
`tests/gesture_table.rs`'s `the_value_drag_answers_the_three_shared_rules`
and `the_free_move_probe_answers_the_three_shared_rules` drive one
script through both.

### Gesture safety is data

The mid-gesture policy is one value,
`SessionOp::permitted_during_value_gesture`, checked once in `perform`
before dispatch: 29 operations refuse while a value gesture is open and
17 are permitted. It names every operation (*A policy over an enum
names every variant*, below), and the whole policy is readable in one
place rather than inferred from every dispatch target.

**What the table does not decide is rule 1.** A begin that arrives
under an open gesture is refused by that gesture's own door —
`g1::Slot::begin`, reached through `DocSession::start` for the value
drag and `DisplayState::begin_free_move` for the probe — so
`BeginGesture` and `BeginVariableGesture` are permitted by this table and
refused anyway, one layer down, with the same `GestureInFlight` a row
here would raise off the same state. A row would be a second spelling
of one answer and would leave the door's own arm unreachable through
`perform`. The set of operations a value drag refuses is therefore this
table plus that one rule, and the rule is held once for both drags
rather than per gesture and per table.

It says nothing about the free-move gesture, which is a different value
with a different owner (`display::DisplayState`) and has a table of its
own, `SessionOp::permitted_during_free_move`. The name carries that
limit: a predicate reading as a general guarantee would be a table that
looks complete and is not. The two fields are spelled apart for the
same reason — `DocSession` holds `gesture` and `DisplayState` holds
`free_move` — so a reader who greps `self.gesture` gets one concept
back. What the value table's four `*FreeMove` rows permit, and the
identity that makes the overlap sound, is stated at
`permitted_during_value_gesture` itself, DI5's spaces included.

**The second table refuses two rows and has a name for them**:
`Open` and `NewDocument`, the operations that REPLACE the document
rather than move it. The asymmetry with the first table is the point —
a commit that lands under a probe is pruned and reported (at the edit,
and at its landing), and only a
replacement drops the display state whole with no document left to
report against (`DisplayState::clear` carries that argument). So the
free-move table is checked against the property
(`SessionOp::replaces_the_document`, in `session/op.rs`) rather than
against a second copy of its rows (`tests/gesture_table.rs`), and `perform` consults both
tables in turn, value gesture first.

`BeginFreeMove` is permitted by both tables and refused anyway, one
layer down: `DisplayState::begin_free_move` answers a second begin off
its own state with the same `FreeMoveInFlight`, through `g1::Slot`'s
first rule. A row in the table
would be a second spelling of one answer, and the test that exercises
the doors says so rather than smoothing it over. The value table's two
begins say the same about the other drag, so this is one rule about
rule 1 rather than one table's exception.

The table records behaviour rather than deciding it — `save` is
permitted mid-gesture and `open` is refused, which is what the code did
before the table existed. Whether that asymmetry is right is a separate
question with its own item.

### A driving operation names its own gesture

`PreviewGesture`, `CommitGesture`, `PreviewVariableGesture`,
`CommitVariableGesture`, `PreviewFreeMove` and `CommitFreeMove` each carry
the target they are driving, and each is refused when that is not the
gesture in flight — `Refusal::WrongGesture` for the value drag,
`DisplayFault::WrongFreeMove` for the probe, raised where the gesture's
own state lives.

The chrome emits a drag as a triple (`widgets::drag_gesture_ops`) and a
second drag's BEGIN is the only member of it the mid-gesture tables
refuse: the other two drive the gesture and a table that refused them
would leave every drag with no way to end. So without the target in the
payload, a field whose begin was refused still previews and still
commits — into whichever gesture happens to be open, with the new
field's number. The subject of a driving operation is the field the
user has hold of, and naming it is what makes the mismatch refusable.

**The probe's target is the node it was opened on, and that is the same
rule rather than a coarser one.** `PreviewFreeMove` names the node the
probe was opened on because at most one probe is in flight and it was
opened on one body drawn in its space, the way `PreviewGesture` names a slot because
a slot has exactly one drag. Each names the SUBJECT whose
gesture it drives, and how fine that subject is follows from what state
exists, not from how finely a chrome cuts the subject up: the three
boxes the panel draws are one chrome's decomposition of one
frame, and the op takes any rigid `Frame`. Mapped a triple per box
those boxes are three gestures over one probe and the payload cannot
separate them, both naming the same node: the second box's begin is
refused `FreeMoveInFlight`, its preview then overwrites the first's
frame, and its commit lands it and CLOSES the probe the pointer is
still holding — a refusal describing a state its own batch destroyed.
The keyboard is what reaches that second box while the pointer holds
the first, because a `DragValue` enters edit mode the frame it takes
focus. So the row is mapped ONCE, as a row (`widgets::vec3_row_ops`),
and a keystroke on a sibling box is another hand on the open gesture
rather than a second gesture.

**The two cancels are the exception and name nothing**: their subject
is the session's state, because the state they exist for is a drag
whose field is no longer drawn (the cancel-door section below).

**A target, not a token — so a second DRIVER on one subject is not
refused, in either drag.** A gesture could instead be named by a handle
its begin mints, and the difference shows wherever a gesture outlives
the field it is being driven from. The reader's recovery there is to
drive that field again, which is a whole begin/preview/commit batch on
a gesture that is already open: the begin is refused, and the preview
and the commit are not, because they name the gesture that IS open. So
they land the value the user drove it to and end it. A token minted per
begin would refuse them and strand the reader a second time. Each drag
has its row.

For the value drag the undrawn field is a stranded drag's own
(`the_open_drags_own_field_dragged_again_lands_its_number`). The
identity that matters is *which field*, and nothing that moves the
document is permitted mid-drag, so the second drag's base document is
the first's.

For the probe it is the SELECTION that takes the field away
(`the_open_probes_own_instance_driven_again_lands_its_frame`), not an
evaluation: `SessionOp::Select` is permitted mid-probe and
`pane::properties`' `display_ui` draws the probe row for
`selection().node()` alone, so selecting another feature under an open
probe leaves the drag live with nothing drawing it. The hand that
reaches it is the one that reaches a sibling box — a recipe graph
box is a click-sensed `ui.interact(…).clicked()` (`pane::graph`'s
`draw_box`), and egui answers `clicked()` for a focused widget's Space/Enter and
for an AccessKit `Action::Click` with no pointer anywhere. Select the
node again and drag a box, and the batch lands the frame and ends
the probe.

**One gesture per subject, driven by whoever names it**, is therefore
the rule the target spells, not a gap left in it. A door that refused a
second driver would need driver identity, which is the token — and the
token is what these two rows refuse.

**The table says what it says.** `permitted_during_value_gesture` is a
function of the operation alone, so it cannot answer a question about a
payload; the name check is `g1::Slot`'s, run against a predicate each of the
four doors — `DocSession::preview_gesture` / `commit_gesture` and
`DisplayState::preview_free_move` / `commit_free_move` — supplies for
its own subject, and the refusals are spelled apart from
`GestureInFlight` so the table's answer stays readable from the
outcome.

### Every gesture has a cancel door

A gesture's ordinary exit is the release event on the field that opened
it, and that exit exists only on a frame the field is drawn. The panel
is handed no slot row for a selection whose standing is not live, so a
slot drag whose own preview lands an evaluation its picked face does
not survive loses its only door under the pointer still holding it:
nothing reports the release, the drag stays open with no pointer behind
it, and `Refusal::GestureInFlight` then answers every operation that
moves the document. It names the toolbar's *Cancel drag*
(`refuse::CANCEL_DRAG`, the door's own label), because a refusal naming
a remedy that does not exist is the honesty rule inverted, and that was
once the state of both gestures: `SessionOp::CancelGesture` and
`SessionOp::CancelFreeMove` each had an arm in `perform` and no emitter
anywhere in the crate.

**Every operation that cancels a gesture is a control in the toolbar.**
The population is the operations that cancel a GESTURE, not the
variants spelled `Cancel`: `CancelEvaluation` cancels a run and its
control is the one beside the spinner that reports the run. So the
sweep rule is a match over `SessionOp` the compiler completes —
`gesture_table.rs`'s `cancels_a_gesture`, checked against
`DocSession::cancel_doors` in both directions — and a third gesture
cannot join the enum with no door. What that rule cannot see is whether
the toolbar's read of `cancel_doors` is REACHED, because the control is
an `egui` closure: the emitter count is held against returning to zero
by `the_cancel_doors_have_a_reader_in_the_chrome`, not by a row that
draws the button.

**The doors are in the toolbar and not on the field**, which is the one
siting that answers the defect: the field is what can stop being drawn,
so a cancel beside it would vanish with the exit it replaces. And **a
door is drawn exactly while its own gesture is in flight**, whatever the
selection, the standing and the evaluation are: a cancel belongs where
its gesture is in flight, and one standing on the toolbar at rest is a
control with nothing to do that a reader has to read past. Whether it
is in flight is `CancelDoor::blocked` — the refusal the door's own
operation gives with no gesture open, a `Refusal` read off the
operation rather than a second test beside it, following
`pane::create`'s catalogue entry (*carrying the op's own refusal, read
off the entry, not minted here*). That the two cannot come to disagree
is held by `gesture_table.rs`'s
`a_door_is_closed_exactly_when_its_own_operation_refuses`, which
performs each door's operation with no gesture open and compares both
the rendering and the variant. **The controls that stand at rest keep
the other posture** — disabled rather than absent, saying their
refusal: Undo and Redo (`Refusal::nothing_to_step`), Open…, Save and
Save As… with no chooser backend, **Add part…** before the document's
first save, and a part-chooser entry that cannot be picked (a document
whose product is empty, or whose file does not load). **And reachable at every window width**:
the cancel doors never fold into the toolbar's menu, and a window
narrower than the floor scrolls the toolbar into reach rather than
clipping it — a clipped control is not small, it is gone, and for these
two that would mean no exit from the gesture at all. The row does not
wrap either: a second line would move the viewport under the pointer,
and the toolbar's height is one number
(`the_toolbar_is_the_same_height_whatever_it_holds`).
`ViewerApp::toolbar_ui`'s rows hold the halves: that the controls do not
fit a narrow window, so the folding is answering something
(`the_toolbar_asks_for_more_width_than_a_narrow_window_gives`); that
every painted part lies inside its row and the first row is whole at or
above the floor (`every_painted_toolbar_rect_lies_inside_its_row`); that
a plain wheel scrolls the toolbar below the floor
(`below_the_floor_a_plain_wheel_scrolls_the_toolbar_into_reach`); and
that a control in an overflowing row takes its click
(`a_control_in_an_overflowing_row_takes_its_click`).

**The door cannot be reached during a live pointer drag**, which is the
half of the defect it does not answer: it is a toolbar control, and
pressing a toolbar button costs the pointer release that lands the
value. Enabled and unreachable is the state a drag under the pointer
leaves it in, so the door is the STRANDED drag's exit and not the held
drag's.

**The held drag's exit is Escape, and it is read rather than bound.**
`egui` aborts a drag on Escape and on nothing else, by clearing the
dragged widget — so the abort arrives at `widgets::drag_gesture_ops` as
an ordinary `drag_stopped` frame, and the chrome that does not read the
key reports an abandonment as a release. That branch decides which of
the two things the toolkit already did is being reported, and it is
read directly from the key rather than inferred from the absence of a
pointer release, because a long touch also ends a drag with no release
and means something else. It is one of the crate's readers of Escape,
all of which are `widgets::escape`'s: refused text put back is
another, and the floating windows close on an Escape none of them, and
none of egui's own takers, took. None of it is a key→operation
vocabulary a preset could change (`input::PRESETS` states what one
would have to decide first).

A drag has two ends and they mean opposite things, so the emitted
operation is a parameter of the mapping beside the commit — and a
`SessionOp` rather than an `Option`, because every gesture vocabulary
has a cancel and `every_gesture_cancel_has_a_chrome_door`, which names
every `SessionOp`, keeps it so. Both drags the panel maps run
through that one function, so both ends are the same rule at the slot
field, the variable field and the free-move probe; the stake is
largest at the first two, where a commit reaches the document and costs
an undo step.

### A create gesture commits the node

Every node kind has one implementation of authoring it (Ev,
2026-11-01): **a create gesture inserts the node, and the node's edit
surface takes it from there.**

A create gesture asks for two things and nothing else:

- **which kind of node.** The button pressed says it. A choice that
  decides the node's kind, or which nodes exist, is a button and not a
  field: union, intersect or subtract; fillet or chamfer; a pattern's
  rule and whether its copies are fused. An assertion's bound shape
  (at least, at most, exactly, between) is not one: it decides neither
  the node's kind nor which nodes exist, so it is a row on the
  requirement, and the create gesture inserts at least.
- **what the node reads**: the selection, or the tool's picks. These
  are the profile an extrude or revolve sweeps, a boolean's members, a
  split's target and the plane it cuts along (any plane the document
  can read: a planar face, or a plane already defined), a blend's edge
  set, and the face a profile is drawn on. A live node's reads change only by the slot door or
  `SetMembers` (DM6, `crates/editor-core/REFERENCES.md`), so they are
  stated at insert. A selection reads one body (DM3): entities picked
  on a drawn member of a family are selected in that member,
  `pattern[1]`, by the member's own names.

It inserts the node with default values and selects the node its noun
names (the pattern, not the pattern's placement;
`SessionOp::selects_what_it_makes`). **A selection the program makes
never drops work a person has not finished**: where the editor on the
selected profile holds changes the document does not, the selection
stays (`Drafts::leaving_loses`), and the status line says what was made
and what stays open (`offer::Stayed`). **Undo takes back the whole press, its
selection included, and redo puts it back**: an undo that leaves the
selection on what the document no longer holds goes back to what the
press replaced, and its redo selects what the press made again, unless
something has been selected since the last undo or redo. The session keeps this with the
step, in memory (`OpOutcome::selects`). An act a finding offers
(`SessionOp::AssertQuieting`) is no create gesture and keeps the
selection, as does "Place <body> here and mate to that copy", whose copy
is made for the placement being edited. A default is the
smallest sensible value, worked out from the reads where it can be
(Ev, 2026-12-10: things should not have defaults unless people are
likely to keep them): a revolve's axis lies off its profile's extent;
an extrude's depth is a quarter of its profile's longer side
(`pane::create`'s `extrude_distance`); a blend's size is a quarter of
the shortest edge of the body it blends (`blend::default_size`); a
loop added to a profile sits inside what the profile draws. Each is
written at one figure in the working unit, and the one value of an
extrude or a blend is focused on its row (`Drafts::slot_focus`), so
the person types over it. Where nothing is drawn to read a size off,
it is `sketch::NOTHING_DRAWN`, a centimetre. A pattern inserts with
default values, which its placement and count rows edit.

Every value is edited afterwards on the node's one edit surface: its
Properties slot rows, the profile editor, or the placement editor.
That covers a number or formula, a unit, a label, and a profile's
loops. A value the insert writes into a variable it mints for the
node, which that node alone reads, is edited from the node's own
rows. No create path holds a value field, stages an evaluation, or
previews a node that is not yet inserted; the node's own evaluation
is its preview.

- **Undo reaches what was done while creating, and edits land live**
  (Ev, on the PR that wrote this section). The insert is one undo step
  and every later edit is another. The profile and placement editors
  commit each change as the person makes it, when the edited program or
  bundle passes the document's edit door: a field when it is committed
  (Enter, focus leaving it, a drag released), a row added, removed or
  re-ordered. A change the door refuses is not applied. The editor
  keeps it as a draft over the document, shows the door's refusal, and
  commits the draft whole on the first later change that makes it pass.
  So an unclosed chain is a draft that waits, never a document state,
  and nothing waits on an Apply button. The door judges only what no
  values make valid (DESIGN `[recipe.doors]`), so a circle typed
  across the outline before its radius lands, and the profile shows
  its failure (a failed profile stands in as its loops, below) until
  a later change clears it, in whichever order the values are typed.
  **Undo takes back the editor's changes one at a time**, a pending
  one as surely as one that landed (`ProfileEdit::take_back`): a change the door has not taken is the
  draft's to undo, and the reload after the history undoes a landed
  one reopens the draft as it stood before it (`ProfileEdit::resume`),
  so a chain written one row at a time unwinds one row at a time
  while it is still open.
- **No node is "awaiting values".** A default is a value. A default
  that refuses shows its refusal on the node's badge, like any other.
- **New profile** inserts a profile with no loops and opens the
  profile editor on it; **New profile on a face** does the same on a
  latched face's chart (`Recording::draw_on_face`), and with a second
  face latched to trace, its one chain runs onto that face's trace and
  along it. Its form is a tool like the others
  (`tools::ToolKind::ProfileOnFace`, `onface::OnFaceTool`), so opening
  it closes the tool that was open and one click reaches one of them.
  While it is open, a flat face picked in the viewport is the face
  drawn on, re-pointed by each later pick (`OnFaceTool::pick`), as is a
  flat face selected when it opens, which it says. A curved face is let
  go of, said, once a run says it is curved. The trace's button takes
  the face it latches back from the face drawn on. The form draws on a datum too
  (`OnFaceTool::latch_datum`): a datum selected when it opens ("drawing
  on the selected datum"), or selected or picked while it is open, is
  latched in place of a face, and the `on` row's button reads **use the
  picked datum** while one is selected. A datum latched over a face
  lets the face drawn on and the face traced go, and the form says
  which. A datum traces nothing, so the trace row is hidden while one
  is latched, and the commit is `SessionOp::DrawOnDatum`: an empty
  profile drawn on the datum's frame. A latched datum the document no
  longer holds is let go and said (`OnFaceTool::reconcile`). What it was
  drawn on is kept while it is closed, so the next opening starts there
  (`OnFaceTool::at_rest`); the face traced is kept for one profile. A
  profile with no loops is the empty region: it evaluates and draws
  nothing, and a sweep of it refuses at the sweep's own door as the
  empty profile (`empty_profile`: an extrusion's or revolution's
  `EmptyProfile`, a loft's or path sweep's `ProfileRefusal::Empty`). The editor's add-loop choices (circle, rectangle, path) are
  the templates (`drafts::template_steps`): a circle and a rectangle
  are one complete-loop step, put where it is valid — inside the
  outline, clear of the other loops, at the spot farthest from them,
  its numbers round in the unit the author writes the profile in — a
  circle at the last circle's radius where that fits there, reading
  its named variable if it reads one; and a path is one **row with no verb
  yet** (`drafts::Row::Blank`), not a shape to delete. Such a row is
  the editor's alone, never a step the document stores: it draws
  nothing, has no step number, and is left out of the program the
  editor offers; `+` on any row but a loop's closing one, and "Add
  step", add one. Picking its verb makes it a step whose numbers are
  placed where it stands (`sketch::placed`) — off the middle of the
  leg it splits, or a turn off the chain's open end, closing on the
  start where it lands there — and previewed in the loop: the first
  placing that adds no refusal is written, bent the other way or
  smaller where the first does not fit. A target or an arc switched
  to another form is placed the same way (`sketch::replaced`). Some
  steps no placing makes valid where they are put — a fillet's open
  arrival before a leg, `tangent` or `cusp` at a corner that is
  neither, a compound fillet (`fillet_arc`, `arc_fillet_arc`) — and they are
  written at the first placing with their row showing the refusal. Adding a row and picking its verb
  are each an undo step, and a blank row alone never spends an undo
  the history owns.
- **New plane**, **New axis** and **New frame** each insert a datum
  (`SessionOp::AddDatum`, DESIGN `[placement.datums]`) into the selected
  body's space, a selected new space, or the world with nothing
  selected or any other node that stands in no space
  (`world::datum_space`), at its origin, and
  open the placement editor on it with one mate row of that kind. A
  face selected when the button is clicked is that row's far side,
  written in the step that makes the datum so that one undo takes back
  both (`DatumSeat`), where the row reads it
  (`ViewerBehavior::datum_reads`): New plane takes a flat face, New
  axis a face turned about an axis (a cylinder, a cone, a torus, a
  spindle), New frame none; the datum is then seated on the face, and
  any other face is not fed, so the editor opens empty. The
  datum is a frame whatever the button: a row's near side is the
  datum's own xy plane, z axis, origin or frame (`placement::datum_side`),
  every pick fills its far side (its row stays focused across each
  landing, `PlacementEditor::landed`), and a fresh row opens flush rather than
  turned to face it. A datum is drawn in its space as its xy plane's
  square with its x and y axes and a z leg, a fixed size on screen at
  its origin's depth (`sketch::DATUM_HALF_PX`) rather than in metres.
  The frame's one view sizes it (`FramedCamera::view`, the camera the
  viewport's fold settles on): the drawing, and the lit square of a
  selected datum through the display the viewport sees through that
  view (`DisplayView::screen`); a reader with no view draws it at
  `sketch::DATUM_HALF_UNSEEN`. The pick sizes it against the picking
  camera (`PickIndex::near`), and
  that drawing is picked, at the size drawn, under every tool rule but edges-only
  (`PickedKind::Datum`): a datum picked whole fills a plane seat through
  its xy plane (`PlaneSeats::feed`) and a mate's far side through the
  role of the row's kind (`PlacementEditor::pick_datum`). With a
  placement open, a tree pick on any other node seats nothing and says
  so (`PlacementEvent::NotADatum`).
- **New ring tube** and **New elbow tube** each insert a solid tube
  (`SessionOp::AddTube`, `Node::Tube`) at default radii, unplaced in
  its own space, reading no node. Which of the two buttons is the
  window's kind, a full ring or an arc: no `DocEdit` re-writes a
  `TubeWindow`, so the kind is fixed when the tube is made, and the
  radii and an elbow's two end angles are its slot rows from there.
  Radii or a window the tube cannot build are its own refusal at
  evaluation.
  **New hollow ring tube** and **New hollow elbow tube** are their
  twins (`SessionOp::AddHollowTube`, `Node::HollowTube`): a hollow
  tube is a different node kind, not a solid one with a wall, so it has
  buttons of its own, and its wall is a slot row after the radii. The
  four buttons are one vocabulary (`pane::create::NewTube`), each
  entry its label, its hover and the node and window kind it inserts.
- **Loft** opens the loft tool, which holds two or more profiles in
  the order they are picked, the skin's order (`combine::LoftTool`, as
  the boolean tool holds a union's members). Its commit inserts the
  loft (`SessionOp::AddLoft`) with each later section slid a step
  further along the first section's own z than the one before
  (`combine::LOFT_SECTION_STEP`) and v degree 1; each slide and the
  degree are its slot rows from there. Which moves a station takes is
  not a row: only `DocEdit::SetLoftSections` re-writes it. Only the
  first section may be a profile drawn on a face: the loft's evaluation
  refuses a later one that is, so the tool's prompt says so.
- **Place** on an unplaced body inserts its placement with no mates
  and opens the placement editor on it. Every mate is added there. A
  second Place of a body reads the source the first one does, so what
  the node reads includes which source, and its name where the source
  becomes shared (VR2): the field opens empty, as accepting an unnamed
  offer opens it, and several sources are a choice of buttons.
- **A creation proposes no label.** The insert stores "Kind N", and
  the node's label row renames it.
- **Variables**: `New variable` adds the variable's row. Its name and
  dimension are what it is (VR2, VR3), and the row edits its value.

### The seated tools whose values have a home

Seven seated tools hold no value field; what they used to type is a row
of the node they insert, or a pick.

**A creation tool's commit waiting on a pick is withheld and names
the pick.** The seated tools', the blend tool's, the shell tool's and
the profile-on-a-face tool's commits are drawn by one row
(`pane::create`'s `withheld_commit_row`), which takes the op as the
tool's door forms it and reads the fault off it: a pick not held — a
`seats::SeatError`, its role named the way the panel line names it.
While one stands the commit is disabled and the fault is said under it and on
its hover (`no mirror plane picked yet: pick a face`). A panel line says an open
pick `role: none picked` (`seats::open_pick`), and a pick that leaves
the document is said by `seats::pick_gone`. The placement editor, the
add-variable form and the selection's own buttons (re-point,
`Select all edges`) gate their controls apart.

- **Blend.** The form asks for the edges and fillet or chamfer. The
  insert writes the size at `blend::default_size`: a quarter of the
  shortest edge of the body it blends (`session::shortest_edge`, Ev,
  2026-12-10: a default scaled to what is there), written in the
  working unit at one significant figure rounded down, and a
  millimetre while the body has no evaluation to measure. The faces
  beside an edge, not its length, bound the blend a body takes, so it
  is a size and not a promise. The size is then the blend's
  `SlotId::Radius` or `SlotId::ChamferDistance` row, focused.
- **Shell.** The tool (`shelltool::ShellTool`) holds one body and the
  faces of it the shell opens, in the order they are picked, which is
  the order `Node::Shell` opens them in. The panel lists them in that
  order. A picked face picked again closes, and picked once more opens
  last. A face on another body is refused (`ShellEvent::OtherTarget`)
  and the held faces stand, as the blend tool refuses an edge on
  another body. A tree pick holds the node whole (`Shelled::Whole`),
  with no face, for the sealed hollow, so the commit waits only for the
  body (`Seat::ShelledBody`). With faces held, a tree pick is refused
  (`ShellEvent::FacesHeld`). The insert (`SessionOp::AddShell`) writes
  the wall at `shelltool::default_thickness`, a millimetre in the
  working unit, takes over what read the body, as a blend does, and
  selects the shell. The wall is then its `SlotId::ShellThickness` row,
  and the faces freeze at the commit, which the panel says
  (`shelltool::FREEZE_NOTE`). The tool sits beside the blend tool under
  **Reshape a body**.
- **Mirror.** The form holds no label field (`ToolKind::offers_label`).
  The gesture's noun is the mirror: the insert writes the image and
  `body ∪ image` for every body, placed or not, and answers the image
  as what it made, so the image is labelled `Mirror N` and selected.
  The union takes no label. Its body and plane are held and taken as
  the split's are (`combine::PlaneSeats`, below), and the button is
  withheld, naming the missing pick, until both are held.
- **Assertion.** One tool authors every claim between two seats
  (`SessionOp::AddAssertion`) and the existence claim over one
  (`SessionOp::AssertSolids`). The form asks for the seats and the
  measure: a clearance, a `Gap`, a `Distance` or `solids`. A `Gap` or a
  `Distance` is the measure node over the seats and a value assertion
  over its output, inserted as one action; `solids` is the count over
  the first seat alone and the assertion over it, likewise one action,
  and the two-seat door refuses it (`Refusal::OneSeatMeasure`). The
  form holds no bound choice: the insert bounds every measure at least
  (`combine::AssertionTool::relation`), save a finding's lead to a
  `Gap`, which bounds it at most, and a cleared tool inserts at least
  again. How the claim bounds is then the
  requirement's bound shape row (`pane::properties::bound_shape_row`,
  `SessionOp::SetBoundShape`, one `DocEdit::SetBoundShape`): at least,
  at most or exactly for every measure, and between for a clearance
  alone, since a band bounds only a clearance's bounds; the door refuses
  a band over a value (`EditError::BoundShape`). A value claim's insert
  writes the bound at contact, `0`, and a `solids` claim's at
  existence, `1`, and a change of its shape keeps the bound. A holding
  `= 0` over a measure that says what an unproven coincidence decided
  quiets it, by the rule `[assertions.quiet]` states
  (`checks::at_rest::saying`: a `Gap` over two faces at rest, a
  `Distance` between the poses read off two cells, a `Gap` or a
  `Distance` against a split's tool); a clearance quiets nothing. For a
  clearance the shape decides how many bound slots the requirement
  has. The insert writes its end at contact, `0`. A change of shape
  keeps each end both shapes hold (`≥ c` made a band keeps `c` as its
  low end, a band made `≤` keeps its high end), writes an end it gains
  at contact, and drops an end it does not hold. `= c` is both ends at
  `c` (`ClearanceBounds::reshaped`): made `≥` or `≤` it keeps `c`, made
  a band it is `[c, c]`, and `≥ c` or `≤ c` made `=` keeps `c`; a band
  made `=` keeps its low end and drops its high one. The shape a claim
  already has is no change, and the door refuses it
  (`BoundShapeFault::Unchanged`). A dropped end that read
  a variable is said, naming the variables it read
  (`Maintenance::BoundDropped`); they stay, and undo restores the end.
  Each end is then a slot row of the requirement,
  `SlotId::ClearanceBound` (`Low` or `High`; `= c` holds the low end),
  taking a number or a formula. The evaluator reads a bound slot with
  the measured values bound, as it reads a value claim's payload, and a
  bound that does not evaluate fails the requirement as a slot fault
  naming its end (`NodeErrorKind::Expr` at `ClearanceBound`).
- **The pattern count.** An index's count is one widget, the index's
  own row in the variables list (`ViewerBehavior::variables_ui`),
  drawn once whatever is selected, so with a pattern's placement
  selected the count is under the placement's rows, not among them. A
  number, a drag or a formula writes the count through
  `props::index_count_edit`.
- **Split.** The form asks for the target and the plane it is cut
  along (`combine::SplitTool`), and the button is withheld, naming the
  missing pick, until both are held. The plane is a face pick, read as
  its plane on the body it was picked on (`placement::plane_of`), and
  held as the mirror holds its own (`combine::PlaneSeats`, one value
  and one selection feed for both tools); the first face pick seats
  the target too, a later one re-picks the plane, and a tree pick
  re-picks the target. A `Plane` variable, or a `Frame` read through
  its `xy`, is taken as the plane when the selection names it
  (`Selection::Variable`); no Properties row lists a pose variable, so
  that pick comes through the selection stream (a driver, the op
  vocabulary), not a row. `SessionOp::AddSplit` and
  `SessionOp::AddMirror` take the plane as `ToolPlane`: that face, or a
  plane read written whole. The insert
  selects the split. Nothing is staged before it: the split's own
  evaluation, read on its graph box, says whether a side is empty.
  After the insert the plane is the split's `OperandSlot::Tool`, which
  the re-pick tool re-points (below), as it does the mirror's
  `OperandSlot::Plane`.
- **Pattern.** The form asks for the body, the rule (linear or
  circular) and the output (instances or fused). The insert writes the
  defaults the code owns (`combine::PATTERN_COUNT` and the rest beside
  it): `4` copies; a row along the target's `x` (`combine::STEP_ALONG`)
  spaced by the step that clears the body
  (`DocSession::step_clear_of`, `combine::step_clear_of`) rounded
  up to one significant figure in the working unit
  (`combine::row_spacing`), so the copies clear the body; a ring about
  the target's `z`
  (`combine::RING_ABOUT`) stepped a quarter turn (`combine::RING_STEP`).
  The count is the index's count row. The spacing and the step are the
  placement editor's slide and spin value rows on the pattern's
  placement, each a number or a formula reading the index by its name,
  `k`, `k1`, … (`combine::fresh_index`): a formula's text names a
  variable by its name, so an index with no name could not be written
  into a row.

### One open tool, not one optional value per tool

`Tools` holds one `Option<OpenTool>`, an enum with one variant per tool
kind carrying that tool's state. Two tools open is not a state the door
avoids, it is a state with no spelling: the invariant is unrepresentable
rather than maintained. Each of the four per-tool rules is an arm of a
match the compiler completes: the pick routing and the survival step
match over the open value itself, the cursor narrowing
(`ToolKind::pick_kinds`) and the close-on-commit edit
(`ToolKind::commits`) over its kind. The read door
is not one of the four — each typed accessor matches its own variant
and answers `None` to every other, so a tool that never gets an
accessor compiles. The `Seated` trait and its `seated!` invocation,
which named five tool types by hand to erase them again, are gone with
the erasure they existed for.

`ToolKind::ALL` remains for the test suites that sweep the kinds, which
are its only readers: `Tools::open_kind` asks the open value which kind
it is instead of scanning the list for the first field that is set, and
the chrome names each kind it offers literally rather than iterating. A
kind missing from `ALL` would narrow those sweeps rather than make its
tool unreachable — and a kind cannot be missing from it, because `ALL`
is projected from `ToolKind`'s own declaration (**Closed vocabularies
are declared once**, below). `ToolKind::ordinal` and the row that read
it against the list are gone with the hand-written list they existed to
check. `ALL` stays `pub`: the suites that read it are integration
tests, which see only this crate's public surface, and a suite-local
copy would be the hand-written list again with nothing forcing it.

### The re-pick tool writes a live node's operand slot

A node's operand slots are written after its insert by the **re-pick
tool** (`ToolKind::Repick`, `combine::RepickTool`). Its door is the
Properties pane's reads rows: each `Seat::Operand` row whose slot the
tool covers carries a `Re-pick tool…` button, which opens the tool
aimed at that node and slot (`Tools::open_repick`). At a profile's
`Frame` the tool is **Draw on** (`RepickTool::name`): the row's button
reads `Draw on…`, and a profile's Properties carry a second door under
its relations (`pane::properties::drawn_on_ui`), `Draw on…` for every
profile, a free one included, which has no frame row, beside **Draw
free** on a profile drawn on a frame (`SessionOp::DrawFree`, one
`DocEdit::SetDrawnOn` writing it free, its hover saying what moves).
While the profile's editor holds changes these doors are greyed, since
each would let go of them, and the hover says what they wait for
(`offer::waits_for_the_outline`). The tool has no button
of its own in the palette, and `Tools::open` by kind opens nothing for
it, because a re-pick with no slot has nothing to aim at. The tool
holds its pick the way the seated tools hold theirs
(`combine::Repicking`, chosen by the slot):

- a body or profile seat (`Target`, `Body`, `From`; `Profile`,
  `Section`, `Path`) holds one `Seats` seat;
- a plane (`Tool`, `Plane`) holds a `PlaneSeat`, the plane half of the
  mirror's and the split's `PlaneSeats`: a face read as its plane, or a
  `Plane` variable;
- a face reference (`Traced`, `Cleared`, `Measured`) holds a face pick
  and the body it was picked on;
- a profile's frame (`Frame`) holds a face, written as the chart the
  profile form lays on a face, or a datum picked whole or a `Frame`
  variable, read as it is (`combine::HeldFrame`). A datum or variable
  is dry-run through the door at the pick, and one the door refuses (a
  datum that reads the profile, through its reads or through a space it
  reads by name, or one in another space than the faces it traces) is
  declined in the door's words. A face is not dry-run, since its chart
  is read off the landed evaluation at the commit; a face whose body is
  built from the profile, through its reads or through a space read by
  name, is declined at the pick all the same, in the refusal the door's
  own classification gives the read the commit adds
  (`document::reading_refusal`). The panel lists what moves with the
  profile (`combine::moved_with`: every node reading it through
  `Doc::upstream`, measures and assertions left out), read once per
  document change (`DocSession::moved_with`);
- an edge set (`Selection`) holds a `BlendTool`, a face list (`Open`) a
  `ShellTool`.

**While it is open the picture stands before its node.** A split, a
mirror, a blend or a shell takes over what read its input, so at the
document's end every face or edge a person can click on that body is
the node's own result, downstream of it, and a re-pick onto one would
be refused as a cycle. The application's batch follows the open tool
with `SessionOp::ShowBefore`, a display operation
(`display::DisplayState::set_before`): the picture drawn and picked is
then `world::Picture::before` the node — `Picture::of` with the node
and every node reading it (`world::at_and_after`) left out, as readers
and as drawings — so the bodies they took over are drawn with the
covers that picture gives them, their own drawings are not, and a pick
names only what stands upstream of the node. The node stood before is
part of the picture's key (`world::Shown::before`), which
`world::Picture::showing` draws from and the pick index is built
on. Closing the tool stands the picture at
the document's end again, and a node an undo takes away stands it there
too (`DisplayState::prune`) and closes the tool
(`combine::RepickEvent::NodeGone`).

It commits one `SessionOp::Repick`, which the session lowers against
the document it enters (`DocSession::repicked`, through the same
`require_read`, `tool_plane`, `asserted` and selection doors the
inserts use) into one `DocEdit::SetParam` with a `SlotValue::Read` on
`SlotId::Operand` — one undo step; at a free profile's frame, into one
`DocEdit::SetDrawnOn` putting it on the frame whole, tracing nothing
(`combine::draw_on_write`, the one place a free profile is told apart).
A profile taken from a face to free and back to a face so loses the
faces it traced. A member of a family (`xs[i]`) is
gated as the subtract's `from` is, and its indices are written beside
the read as the seat's own Count slots (`DocEdit::SetStructuralParam`
on `SlotId::Index`), in the same step. A refused pick is the door's own
refusal. A boolean's members and cuts are `DocEdit::SetMembers`'s, and
a `Place`'s seats, its `Source` among them, the placement editor's; the
tool is not offered on those rows. Its cursor rule is the open tool's,
not its kind's: `Tools::pick_kinds` asks the held pick (faces for a
plane or a reference, faces and datums for a frame, edges for a
selection, any for a seat). The slot
door writes a read with no role, so it cannot write a frame's `xy` at a
plane slot (`work/doctail/the-operand-slot-door-cannot-write-a-read-through-a-role.md`);
a plane picked as a variable or a datum whole is dry-run through the
door at the pick (`pncad::document::apply` of `combine::repick_write`,
the write the session commits), and one the door refuses is declined
in its own words (`combine::RepickEvent::Refused`; for a frame,
`EditError::SlotVarKind`) rather than held for a commit that could
only be refused. Once the door writes a read's role, the same dry run
admits the frame.

### The boolean tool takes N picks, or two seats

The boolean tool commits one `Node::Union`, `Node::Intersect` or
`Node::Subtract` through `SessionOp::AddBoolean`, whose payload is a
`session::BooleanSpec` — a member list for union and intersect, a
`from`/`tool` pair for subtract — so a subtraction of the wrong count
has no spelling. The operation choice is the kernel's own
`topo::BooleanOp`, one radio button per entry of its `ALL`.

**The operation is tool state, because it decides what a pick does.**
Under union and intersect every pick appends a member, in pick order,
and the panel lists them as `member 1`, `member 2`, …; the commit
button commits whatever is held from one member on, and is withheld
(`SeatError::Empty` naming `Seat::Member`) while none is. Under subtract
the tool holds two role-typed seats on the `seats` rule — the body kept
(`from`), then the body removed (`tool`), a further pick replacing the
removed one, a drop emptying its seat without promoting the survivor —
and both are needed to commit. Changing the operation re-seats what is
held in pick order: a member list becomes the two seats from its first
two members, and two seats become a member list of what they hold.
`Clear picks` empties the tool and keeps the operation.

**Each operand is the body read the pick reached**, a
`BodyRead<Formula>`: a body; a split's half by its port, a graph pick
of the split waiting for its half; or one member of a family by its
indices (`pattern[1]`). **A pick says which body, and never what the
operation will do with it.** So a pick of a family reads it the same
way at every seat that takes a family as every member (`[repetition]`:
a union's member, an intersect's member, a subtract's tool), whether it
is picked in the graph or by a click on one drawn member: it reads the
family whole, until the panel's member row chooses one member, or every
member again. At a one-body seat a click reads the member clicked, and
a graph pick of a family there (a subtract's kept body) offers "each
member", which writes a binder the graph shows. A row of separate pins
intersected whole is empty: the operation's own box says so, and its
status says why (`tree::EmptyWhy`). The seat decides all of this in one place
(`seats::Members::picked`, which a pick and a re-seat both ask). A
combine reads its operands in one space; how one that stands in another
gets there is the Place paragraph's. A member
read keeps its output, so a pick of a drawn half reads one half of one
member. A family
something reads along a seen path (a copy, a `⊔`, the product) is
read whole, and the combine takes that reader over: what one member's
read does to a copy of its family is a takeover not yet ruled. Every other
one-body seat handed a family refuses it by kind, and offers "each
member" the same way. The offer is the refusal's
(`Refusal::WrongNodeKind`'s `each`, for the split's target, the
mirror's body and a subtract's kept body), made only where taking it
lands. It stands on the toolbar until it is taken, dismissed or
replaced, or the document moves (an edit, an undo or redo, a
replacement). Taken, `SessionOp::EachMember` writes
`{k in xs: op(xs[k])}`: the creation inside the binder the family is
yielded from, its seat reading the member at that binder's own
indices, and what it defines added to the binder's yields. Nothing
that reads the family is taken over. The held-picks line says which
read it holds (`Pattern 1[1]`, `Pattern 1, every member`,
`Split 1[1], above half`).

**A body picked twice is not refused anywhere.** A repeated read
glues — `A ∪ A` and `A ∩ A` are `A`, `A ∖ A` the typed empty body — so
the tool lists it twice and the session door commits it like any other
document; the door's only per-operand check is the node kind
(`Refusal::WrongNodeKind`), at every operand.

### What the picture shows

**Every body is shown by default except intermediate ones, and the
View pane can show or hide any body.** A body is intermediate when
another body is built from it, which is so only while every node that
reads it as a body has a value in the landed run:
- an operand of `∪ − ∩ ⊔`;
- the input of a fillet, split or mirror;
- the source of a placement, whose copy is shown in its place.

A read of one member of a family makes that member alone intermediate.
Mates, selections, measurements and assertions build no body, so they
make nothing intermediate. So an extrude is shown as soon as it exists
(it lands unplaced, in a space of its own: Ev, 2026-10-31), a fillet of
it is shown in its place, a pattern of it shows the family with member
0 standing where the body stood, and once the body is placed into the
world its copy is shown and the body is not. A body beside it that
nothing builds from stays shown. The default is derived from the recipe
and the landed run's standing.

**A body some node with no value reads is a stand-in.** A failed or
poisoned reader built nothing, so its inputs are drawn as themselves,
pickable and toggled like any body, wearing the stand-in mark (a theme
mark, so the theme's colour-vision claim covers it): a failed union of
two overlapping parts drawn as the two parts would otherwise read as a
union that worked. Hovering a stand-in names the node it stands in for.
The failure's **site**, the operand faces and edges the refusal names
(as stable names, each with an optional point on it in the operands'
computing frame), is marked on the stand-ins in a site lane of its own,
lit for as long as the failure stands; a named entity the picture does
not draw is said, never dropped. When the failure is fixed the
stand-ins are intermediate again, with nothing stored. Show and hide in the View pane are display state on top of it,
and never enter the model. The product stays the slot the document
writes.

**What a relation names is lit by role.** The entities a focused mate
row reads wear one of two marks (`marks::PairRole`, `Theme::pair`), the
same one on both bodies: the plane, axis or direction in the first, the
point in the second. The two are told apart by shape as well as by
colour: a face is striped or dotted, an edge dashed or solid, a vertex
a cross on a dot, a datum its square's lines. An edge's cue runs along
it and not across it, so it is read where the body hides one side of the
line, as on a silhouette. Both marks stand at 3:1 or more on the panel,
the ground and the body in every palette (`tests/theme.rs`). A click that fills a seat
leaves its entity in the seat's mark and not in the selection's. The
mark is a list of entities, each with its role (`marks::Paired`), and
knows nothing of mates.

**What a relation takes of an entity is drawn beside it**
(`marks::given`): a mate equates a plane, an axis, a point or a
direction, which no part of the body is, so lighting a tube's wall does
not say which axis it reads. A plane is a circle on its face, inside its
corners and on no edge of a hole in it (`marks::clear_radius`), with the
normal standing off it; an axis a line past both ends
of the body, an arrowhead at the end it points to and a dot at each, so
one seen end-on is still a mark; a point a dot. The pose drawn is the
evaluator's own read of the entity (`pncad::select::entity_pose`), so
the line is the one the mate equates: a ring's or an elbow's wall gives
the axis the whole ring turns about, and the tube's own axis at one end
is its end rim's. Of a datum it is the axis, plane or origin the mate
reads its frame through, and of an entity a pose is built on, nothing
but the entity. Each is thin and seen through the solid, edged in the
body's colour so that it is read over a face striped in its own, and in
its role's mark: solid for what a seat holds (`EdgeOverlay::given`), and
dashed, its dots open, for what a click where the pointer is would give
(`EdgeOverlay::offered`).

A failed profile stands in the same way, as the loops it writes: they
are drawn where the document puts them, in the stand-in mark, as far as
they got where a step itself failed, with the failing place lit and the
failure's callout at it. Clicking them selects the profile. A loop cut
short is lit where it stops, its tip as the editor marks it; a loop
refused before its first leg, or whose expressions do not resolve,
draws no leg and is lit at the place it names as far as that resolves
(a circle's centre, a chain's start), and the loops beside it that
resolve are drawn. Nothing is lit, and the callout docks at the
viewport's edge, where no such place resolves, where the profile is
refused before any loop is written (the frame it is drawn on unread,
the run's tolerance), and where it is refused after its loops validated
(its frame refusing to carry them).

Each drawn body is drawn in its own space through the one composing
door (`editor_core::mate::solve::in_space`), a `⊔` as its pieces. The
**shown spaces** are the world and every space that holds a drawn body
(IDENTITY DI5). That is the default picture; the author's show and
hide is display state over it. The View pane lists the world first,
then every other space that holds a body or an outline of the document
— the shown spaces among them — then what is in no space, each space
with its toggle and every body in it with its own, so a body the default leaves out (an operand a boolean took
over, a fillet's input) can be shown, and any drawn one hidden (Ev, PR
6209: "all bodies should be viewable by toggle in the view pane"). A
body's toggle is decided against what it reads now: off where the
picture draws the body is a hide, on where it leaves it out is a show,
and either turned back holds nothing. A committed outline, a profile's
loops or a datum's square, is drawn whatever reads it, and is listed
with its own toggle in the space it is drawn in: its own, or where the
picture shows that space only through copies, each space a copy shows
it in (`world::drawn_spaces`); a free profile in no space. It is
offered one in the Properties pane, as a body is (Ev, 2026-11-22:
"profiles should be able to have their display toggled in the view
pane, like actual parts"). Off, it is drawn and picked nowhere; its
space's hide drops it with the bodies (`DisplayView::outline`).
A drawn body the product slot does not reach is tinted as outside the
product. Every shown space stands at the identity, so a body is drawn
where it was written; where a space is drawn otherwise is held in one
way only, as a display frame. The "Add part…" gesture writes the new
space's display frame clear of what is drawn, the same kind of value a
free-move writes (IDENTITY DI5), so two inserted parts never land on
each other (Ev, PR 6209: one way to store where something is displayed,
not a derived layout beside it). A save keeps every committed display
frame in a layout file beside the document (`crate::layout`:
`part.pncad.layout`), outside the document's bytes, its content pin and
its evaluation, and an open restores them, so a reopened document draws
its parts where they were drawn. Each saved space frame carries a
witness, a node drawn in its space at the save: a frame is restored
while its space is shown (the one rule a held frame is asked by, DI5)
and its witness still stands in it, which is what tells the space apart
from another minted under the same id after an undo
(`DisplayState::restore`). A saved free profile's frame carries none,
since a node id names one authored node across history (DI1): it is
restored while the node is live and still a free profile. Any other frame is dropped and said, by the
names the saving document gave it. The file is read as the preferences
are: a key the viewer does not know, or a frame it cannot read, is
skipped and said while the rest applies; a layout of another document
or one that is not TOML restores nothing and is said. A document with
no layout draws every space at the identity. A document written
through the API or `docio` over a file the viewer saved leaves that
file's layout in place, and the next open restores it by the same rule.
Hides and shows are not saved.

A free-move frame is display state keyed by the picture it moves
(`display::FrameKey`, IDENTITY DI5): a shown space's `Space` variable,
moving every body and outline drawn in it, or a free profile's node,
moving its outline alone. A free profile stands in no space, since each
construction that reads it lifts it into coordinates of its own, so a
move of it moves no body, and a move of the space a body built from it
is in leaves it. An outline is drawn and picked under the one map
(`DisplayView::outline`, `DisplayView::outline_map`), which composes the
placement editor's carry of the copy showing it as the copy's body
does, and a profile's edit preview is drawn on the plane that map
carries the profile's plane to (`sketch::carried_plane`), so opening
the edit leaves it where it was drawn. A space's frame is dropped when
the space is no longer shown or is gone; a free profile's when the node
is deleted or undone past, or when it is drawn on a frame in a space,
after which it moves with that space (`display::frame_check`). Nothing
is free-moved outside the session box (Ev, PR 7793): a preview, or a
commit over a document an edit changed since, that would carry a
picture past it is refused (`DisplayFault::PastSessionBox`), each body
drawn in the picture asked by the door a move of a body asks
(`topo::session_box_at`) and each outline by the box's decision over
points bounding its reach from above, an arc by the cube about its
centre (`topo::points_in_session_box`).
The frame the "Add part…" gesture writes belongs to that gesture's
history step: it is measured once the evaluation answering the insert
lands (`pickindex::clear_of_drawn`), taken back by the step's undo and
written again by its redo, and no other action inherits it, whatever
space it mints. The world is
the frame the other spaces move against: a frame on it would be the
camera a second time, so the probe refuses it
(`AdmissionFault::InTheWorld`). Any other shown space under a pick is
admitted, whatever kind of node drew it, an outline in it included: a
free-move opened on an outline moves the space it is drawn in, and one
opened on a free profile moves the profile alone. An outline shown
through copies into two spaces or more is in no one
of them, the world among them included: a free-move would move one of
its drawings and leave the other, so it refuses naming the spaces
(`AdmissionFault::DrawnInSpaces`, the same refusal a new datum's space
gives, `world::drawn_space`), and the copy is the handle that names
one.

**The viewport carries its bearings.** The picture is fitted to what
is drawn, so a small part and a large one would look alike: an
orientation triad in its lower-left corner draws each world axis from
one centre the way it points on screen, labelled, those pointing away
from the eye dimmed (`pane::viewport::triad`); a scale bar in its
lower-right spans the longest one, two or five times a power of ten of
the working unit (`Notation::length`) that fits its room, at the orbit
target's depth, and says that length (`pane::viewport::scale_bar`). A
bar the room leaves shorter than 24 points is not drawn.

**A shown space that is not the world is captioned where the picture
can be misread** (`pane::captions`): "in the space of Extrude 1, not in
the world", in the bearings' type and colour, under the bodies drawn in
it. Every space is drawn where the recipe stands it, so without the
words a body in its own space looks to stand among the world's. A
picture of one body has nothing to misread, and one whose bodies are all
in the world stands as it looks, so neither has a caption
(`PickIndex::mixes_spaces`).

**A caption has one place, or it is not drawn**: under what it captions,
as the view shows it past the near plane. Its place is clear of every
drawn body, of the drawn profiles and datums, which a person clicks, of
what else is written over the picture, and of an earlier caption's
place, whether or not that one is drawn, so none comes, goes or moves
for another. One of the bodies it captions stands over its width, by
more than an end of it, with no other space's body as low, or higher by
less than the caption is tall, since a caption is read as the words of
the body it is under; how low a body reaches is read off its drawn
triangles over that width. Where that does not hold, or the place is out
of the view, the caption goes, and the Properties still say the space.
It is read off the frame alone, so nothing moves a caption but the
camera and the picture. It takes no pointer.

**A profile is drawn on the frame it is drawn on.** Its loops stand on
its own `xy` carried by the frame its evaluation stood it on — a face's
chart, a datum (`sketch::drawn_plane`) — and its edit preview stands
there too; a profile drawn on a frame that has no value stands nowhere
known, and its edit preview is not drawn. The profile-on-a-face form's
trace is drawn on the plane its profile will stand on, read off that
profile evaluated with no loop (`session::SketchTrace::plane`).

**A revolve's axis is drawn while the revolve, or a profile it
revolves, is selected** (`sketch::revolve_axes`): the line its `axis`
output answers, dash-dot on the profile's plane across the profile's
extent, with an arrowhead along its direction and an arc about its
head turning the way the revolve's evaluated angle turns (a positive
angle right-handed). It is a display aid: it is not picked, it is drawn
where each drawing of the profile stands, and not at all where the
profile's outline is hidden.

### Where a body stands is said one way

`spaces::Stands` is where a body stands in words: the space
`Doc::node_space` answers, as `Doc::spoken_space` names it. Everything
that names a space reads it: its `name` where a control names one among
others (the View pane's headings, "Into <space>", a new datum's); its
`target` on the placement editor's first row; and its `within` where
the line is about where something stands (the Properties, the picture's
caption). The last two add that a space other than the world is not the
world.

**The Properties say it under the selection's name**, for whatever
stands in a space: "in the world"; "in its own space, not in the world"
for the body the space is named by; or "in the space of Extrude 1, not
in the world, with Extrude 2", naming the first few other bodies the
default picture draws there and counting the rest. A body the line has
named already is not listed again. For a pick it is the copy the ray met
that is spoken of. Under that, each copy of the selected body has a line
saying where it stands, its name a link to it; more than a few fold into
one row. Each line, and the fold's own row, is a block of the pane's
hold, so a copy coming or going moves no row under a resting pointer.

**A placement with no label is said by what it copies**
(`tree::called`): "the copy of Extrude 1"; "copy 2 of Extrude 1" where
several copy it; "the pattern of Extrude 1" and "pattern 2 of Extrude 1"
for a pattern, counted apart from the single copies. What is copied is
an operation's one output, so a split's halves are two things: "the
copy of the above half of Split". The number is a position in the document's
order, and no name: a second copy turns "the copy of" into "copy 1 of",
and deleting one renumbers those after it. Labelled copies are counted,
so labelling one renumbers no other. A label is there for a name that
lasts.

The document answers what a placement copies as data
(`Doc::copy_index`, one walk per document, kept with it), and the words
are the viewer's, put on where it speaks a node over a document:
`tree::called` for a node, `tree::said_in` for a sentence as text,
`widgets::sentence` for a drawn one, and `tree::Named` for a node a
fault holds past its document. A sentence said with no document at hand,
a failure's offers (`recourse`) and the kernel's plain text keep a
placement's kind.

### The placement editor commits a placement's whole bundle

A copy is made by a placement — a `Node::Place`, or an instance, which
is a placement of its part's world — into the space its `target` names,
and a placement's constraints are its mates and the values that set
their freedoms. Every bundle pins its copy. The **Place tool** (the
palette's `Place…`, `tools::ToolKind::Place`) is the **placement
editor** (`placement::PlacementEditor`), whose draft is one
placement's whole bundle, as the profile editor's is one profile's
program. A body is placed by one gesture, **Place**
(`SessionOp::Place`), which inserts its placement into the target the
op names; the viewer's Place names the body's own space, so the copy
stands where the body is, with no mates and every slide and
spin at zero (taking over what read the body along a seen path, never
a copy's source), and opens the editor on it (**A create gesture
commits the node**, above). A pick on a body picked as itself is Place
(`PlacementEditor::take_place`), whether nothing places it yet or the View
pane shows it again beside its copies. **A placement reads its body
through a source** (VARIABLES VR4, `world::source_to_place`): a body no
source reads gets an anonymous source of its own; a body one source
reads is placed through it, so the copies share it, and where that
source is anonymous and already read the editor opens its name field,
empty (`placement::PlaceAsk::Name`), since a shared variable is named and
nothing proposes a name (VR2) — the name and the placement land as one
action, `SessionOp::Place`'s `name`; a body several sources read asks
which, a button per source (`PlaceAsk::Source`), and Place on a source
places through it. A pick that lands on a copy opens that copy's
placement instead (`Refusal::PlaceOnACopy` for a Place asked of one).
The editor's **copy of** row says the body the copy copies and the
source it reads, named or its own, and redefines that source as a read
of the body selected in the graph; a named source's row in the
variables pane (`bracket = B`, `props::source_rows`) does the same for
every placement reading it. The editor opens on a placement — from Place, its
Properties (`edit placement`, a mate's `remove`), a held target change
(`Tools::hold_target`), a datum just made (`Tools::datum_made`, with one
new row of the kind its button named), or a pick on its copy in the
picture or in the graph — by **one opening rule** (`placement::door_on`):
a copy opens its placement, a pattern's member opens the pattern's
placement, which the panel names as the pattern (`editing the pattern of
X: 3 members, its values read i`, `PlacementEditor::prompt`), a body
picked as itself is Place, and a split picked whole asks which half is
the body (`PlacementEditor::awaiting_half`). A pick on a piece of a
placed `⊔` reaches that member's own placement. The piece also stands
through the group's, so the Place tool asks which
(`placement::PlaceAsk::Placement`) and Properties has a button for each,
saying what it moves (`edit placement of Extrude within its group`,
`edit placement of its whole group`, a group's label beside it), the
piece's own first and a level for each placed `⊔` between
(`world::placements_through`); a member native to the group's space has
no placement, and its pieces reach the group's alone. While a member's
placement is open the picture stands before every `⊔` that hides it
(`world::hiding_groups`), so its own space is drawn, and the camera's
target moves by as much as the member's middle does between the two
pictures, there and back, and by nothing where a picture does not draw
it (`ViewerApp::follow_the_edited`): what was clicked stays where it was
seen, at the angle and distance it was. Once the editor closes it is
followed until the camera is moved. What
reads the copy being placed moves with it, so a pick of it, body or
datum, is no far side of its mates and is said
(`PlacementEvent::MovesWithTheCopy`); a hover over it draws nothing, and
none of its corners is asked for. **The opening pick only
chooses the placement**: it seats nothing, and no row is focused when
the editor opens. With no row focused a pick starts a new mate row, so
mating a copy cold from the picture takes three picks (the copy, then
the two seats); a loaded mate is re-seated by clicking its row first,
anywhere in it: **the focused row is the one last touched**
(`PlacementEditor::focus`), by a click on any of its controls or on its
words or by the caret entering its field, and it is drawn outlined, in
a frame every row has so that focusing moves nothing (`pane::create::mate_row_frame`). It is
re-seated a seat at a time where the bundle wrote the side seat by
seat: a frame's `Through` re-seated at one seat keeps its other seat as
written (`placement::SeatHold`), read back under the row's sense and
offset. A side the bundle wrote in another form, and
both sides of a mate whose `on` it wrote turned over, are read whole: a
pick on one seat of such a side empties its other seat. A loaded mate's
row says what each seat reads as written (`placement::SeatReads`): an
entity on a known body as a pick of it is said, an entity on an unknown
body by its name, a datum or a variable by name, and a pose built of
other reads by what it is built of (`the frame through … and …`); a side
read whole is said whole under the side's name. **A row says its seats
by the mark they wear, not by their addresses**: each side's line is
the seat's word (`axis`, `point`, or the kind's own) and a swatch, the
address in the hover; a datum, a read a datum is part of and a read with
nothing to light are said in words, a node in them a link; an empty seat
says everything that fills it, read off the rule that admits the pick
(`placement::MateReading`). A swatch stands for a mark the picture draws:
a seat whose entity it does not draw says so instead, `gone from` the body
or `hidden` (`marks::shown`). A swatch is on a plate of the body's colour
while its row is the one lit. The `to` line links the body it is on;
the `on` line's is the copy the panel is about. **The focused row's seats are lit on their bodies**
(`PlacementEditor::pairs`): what `on` and `to` read at one seat in one
mark, a point in the other, so what is brought together wears one
colour on both bodies ("What the picture shows"), with the plane, axis
or point each gives drawn beside it; the row a landing wrote stays lit
until the next pick or another row takes the focus
(`PlacementEditor::lit_row`). **Hovering an entity draws what a click on
it would do** (`PlacementEditor::offered`), asked of the rule the click
goes by: the seat it fills, under the focused row's kind or, with none
focused, the kind of the row it starts. That is the kind the person last
chose where it reads the pick, and otherwise the pick's own: a flat
face's plane, an edge's or a round wall's axis, a corner's point, a
datum's frame. A click that seats an entity the kind reads nothing off
draws nothing, and the hover says what to pick instead; a click that
fills no seat, as on the datum being placed, says and draws nothing. A kind's button says in its
hover what the joint does (`placement::kind_does`). While a focused row
has an empty seat a vertex can fill, the corners of that seat's side
are drawn as dots (`PlacementEditor::point_candidates`) and picked from
`SEAT_VERTEX_PICK_RADIUS_PX`. A vertex that only divides one curve, as
the joints of a rim's arcs do, is no corner: it is drawn as no dot and
picked from no further off than under any other row
(`NodePick::boundary_ends_dividing`), except where a frame's side has its
rim, its point seat is empty and that rim has no corner. Its joints are
then all of it that seat can take, so they are asked for as corners are
(`PlacementEditor::rims_without_a_point`, `PickIndex::rim_joints`). **Each change is offered live**: a pick seated, a kind or
a sense chosen, a row added or removed, a value field committed, each
offered to the document's door as it is made (`PlacementEditor::offer`) once
the picture answers the committed document and, taken, written as one
`SessionOp::SetBundle` (`DocEdit::SetConstraints`) keeping the id of
every constraint it loaded. Place and each change taken are one undo
step. A **new row with a seat still empty is incomplete**
(`PlacementEditor::incomplete`), marked "incomplete: not part of the
placement yet", and left out of the bundle, so a value typed beside it
commits at once and the row is kept, in its place, after the change
lands. **A row is removed by its `remove` button**, the Properties
pane's word, one change like any other. Its place stands empty until
the pointer leaves it (`pane::create::RemovedPlace`), so no other row's
button comes under a second click. Until the removal lands the row reads
`removed`, with a `put back` button and none of its other controls, and
is never the focused one, so a removed row's focus goes to none and one
put back takes it (`PlacementEditor::strike`); a new row, of which the
document holds nothing, leaves the draft at once. A landing keeps the rows
in order: a removed row is gone, the rows after it moving up one, and
a change made while it landed is made at the
row it named, renumbered; a change on a row the landing dropped is not
made and is said (`PlacementEvent::ChangeDropped`). The row it wrote is
a loaded mate after it, not focused, so the next pick starts another
row; a focused incomplete row stays focused, as do a loaded mate's row, a
row clicked while the change landed and a datum's row. A loaded
mate whose pick was lost is never left out, since that would delete it:
its empty seat holds the draft (`PlacementError::SeatEmpty`). A change
the door refuses, or one that writes no bundle yet, is not applied: the editor
holds it as a draft over the document, says why (`PlacementEditor::pending`),
and commits the draft whole on the first later change that makes it
pass. The two editors hold their drafts in one state machine
(`offer::Offer`): a change made while the last one lands waits and is
made over the bundle it writes, Undo takes back a held draft first
(the profile editor's a change at a time) and says so, an Undo in the batch of the change it lands on takes that
change back before it lands, and "Discard pending changes" drops the
draft (`PlacementEditor::discard`), offered exactly while closing would
lose something. A draft over a bundle the document has since
changed (an undo, a redo, an edit from elsewhere) reloads, its focused row
still focused where the bundle holds its mate, said
(`PlacementEvent::Reloaded`, or what was lost with it, as any other
leaving below), judged against the committed document; a
`SetBundle` drafted over a bundle the placement no longer holds is
refused (`Refusal::BundleStale`).

**Two mates refused together are offered the one mate that says both**
(`one_mate::OneMate`): where the draft is held as overconstrained over
exactly two mates, one button under the refusal strikes the rows it
stands for and puts its mate in, and the draft it leaves is offered as
any change is, so it is one undo step. What a mate means is the
kernel's: `mate_implies` answers whether every pose one mate allows
holds another, and `mate_holds` whether one pose does, both read off the
poses each mate allows and never off its kind.

- A mate the other implies is struck and the other kept, the first where
  each implies the other. Where the one kept is the bundle the document
  holds, the press writes nothing and the refusal goes.
- An axis mate beside a plane mate on faces square to that axis becomes
  a frame mate, each side the frame through its axis and a corner, the
  plane mate's offset the frame's own. The two leave the copy its turn
  and a frame fixes it, so the frame is written to hold the turn the copy
  stands at, the angle between its corners a number in it. The button's
  hover says that turn as the copy's spin row reads it on the axis mate
  alone, signed.
- An axis mate beside a point mate off that axis becomes the frame mate
  through the same picks.

**No later change of a size may turn the copy**, so the corner is one
of the mated face whose direction off the axis a size does not move: in
line with a corner of what the axis was picked on (a hole's or a tube's
own seam); failing that, in the same direction on a circle about the axis
(the seam past a chamfer or a step); or, for an axis along a straight edge, beside the corner it
runs through, along the face's boundary, never across the face. The pair
of corners standing the least turn apart is taken, and among pairs that
tie within the tolerance the first in that order, so rounding chooses
nothing. With neither corner there is no offer.

**The button is drawn only where one press lands and the copy then holds
both mates** at the turn it had: the changed draft is judged by the
document's door, which solves it from the landed run and refuses a
document the history would not hold, and the press lands with that same
judgement. So senses that contradict, points that cannot meet, and faces
not square to the axis are offered nothing, nor is a pair whose spin the
person drives by a variable or a typed number not yet landed, which a
frame would freeze. While a value is dragged the answer last given
stays, and it is judged again where the drag ends.

**One leaving rule**: `Tools` holds the open tool and has one writer of
it (`Tools::swap`), so however a tool closes (its own button, another tool,
a failure's offer that leaves it, another document), what it holds that
is in no document is let go of there and said on the status line with why
(`offer::Dropped`, the profile editor's drops said the same way). What a
tool holds has one answer (`Tools::leaving_loses`, an `offer::Lost`): the
placement editor's changes, by `PlacementEditor::closing_loses` (a change
already taken lands with the editor closed, and a mate row nothing was
picked for holds nothing), and every other tool's picks, named with their
seats, or counted past two. The profile-on-a-face tool keeps the face or
datum it draws on for its next opening, and loses it only with the
document. A Boolean tool waiting behind the placement editor
(`Tools::edit_in_the_way`) is lost by each way out (`tools::Way`) that
neither brings it back, as closing the editor does, nor leaves it
waiting, as another placement's editor does. A commit loses nothing
(`Tools::committed`). The Place tool's
button reads **Close**, since its landed changes stay; every other
tool's reads **Cancel**. The hover of each control that leaves an editor
says beforehand what goes while something would: that button, each entry
that opens a tool (New plane, axis and frame among them), over the open
tool's holdings or the profile editor's, a failure's offer of a form or a
field wherever it is drawn (`Drafts::take_lead`), and Undo where it is
spent on what an editor holds (`undo_loses`). A refusal's offer that would
commit the open tool's edit goes once the tool holds something else, since
it was read off what the tool held (`app::Standing`).

The draft is **mate rows** (`placement::MateRow`), each a kind of
`placement::MATE_KINDS` (a plane, an axis, a point, a direction, a
frame), a sense of two named values (`placement::senses`: `opposed` or
`flush` for a plane, `same` or `opposed` for an axis and a direction,
`same` or `turned over` for a frame, none for a point) written as the
flip of `to`, its seats, and whether it is removed. A plane's and a
frame's row also
has an **offset** (`PlacementEditor::set_offset`, `pane::create::mate_offset_row`):
a length field taking a number or a formula, which writes `to` slid along
the outward normal of the face it is read off, a frame's `z`
(`placement::offset_side`: one `PoseDef::Slide` under the sense's flip and
over any slide written elsewhere, its direction read off the face, so a
positive offset runs out of the face in either sense and however the side
is spelled); left empty it takes the slide off, and `0` is an offset
written as zero. It is the standoff DESIGN `[placement.mates]` makes a
construction on the target, so the copy follows the face. **Picks are seated by body**: a
pick on the draft's copy fills the focused row's `on` seat and any other
pick its `to` seat, a new row's where none is focused; order carries nothing. A frame's side has an axis
seat an edge fills and a point seat a vertex fills, written
`PoseDef::Through`; every other kind reads one entity
(`placement::MateReading`): a face as its plane, a face's carrier or an
edge's line as an axis, a vertex or a carrier's or a circle's centre as
a point, a face's normal or an edge's line as a direction. Whether the
pose's read admits the entity is the kernel's seat; the cursor's rule
follows the focused row's kind (`placement::pick_kinds`), and with none
focused takes what any kind reads (`PlacementEditor::pick_kinds`).
**Choosing a row's kind is as if everything given it were given again under that
kind.** The row holds what it was given, its picks or its sides as
written, its sense and its offset, and nothing of the kind's reading of
them: which entity fills a seat, which seat waits and what the row says
are derived (`placement::MateSideView`), so a kind chosen and chosen back
is the row it was. One reader seats an entity, picked or as written, by
its carrier (`editor_core::pose::Carrier::has`, the table the kernel's
own read refuses by), read off the landed evaluation in the body the
mate names it in, a family's member in that member. Where the evaluation
says none there, as while the body fails, a mate that reads the entity
one way or another by its carrier is held until it does, and names the
failed node where there is one (`PlacementError::EntityUnknown`). The
row says what a side was given that its kind does not read
(`PlacementEditor::let_go`), its seats empty and lighting nothing, each
saying what to pick, until the side is picked again, which replaces it. The sense and the offset given
stand under every kind that has one; under one with no offset the row
says the offset is not used (`PlacementEditor::unused_offset`), and keeps
it while the editor is open and the mate is in the bundle, through Undo
and Redo (`MateRow::given_beside`); where the bundle's own mate has a
sense or an offset, the bundle's is the row's. A new row given no sense
opens at each kind's own, but a landed mate's sense is kept, as one
given, so changing its kind does not turn the copy round. A lost pick
empties its seat, typed (`PlacementEvent::PickLost`), the seated tools'
rule.

The **value rows** are derived, never held: exactly the freedoms the
live mates leave, by the kernel's rule (`Placed::freedoms`), the slides
those the copy's geometry leaves (`editor_core::mate::slides_left_along`).
Each is prefilled where the copy stands seated on the mates
(`editor_core::mate::seat`, the step `Recording::constrain` and
`Recording::place_mated` read too): the mate fixing a direction turns
the copy's mated direction the least way onto the target's and moves
its mated point the shortest way onto the target's plane or line, a
point mate beside it carries the point onto the target's, and the
orientation written is the one nearest where that least turn stands
the copy, or where the least turn is undetermined (the copy's direction
within the band of the target's reversed) the one a refusal at its pole
names (`seat::seated`). The numbers are read back where the seat
stands the copy through the chart that will place it
(`editor_core::mate::read_back`). A number the person typed on a
surviving freedom is kept, and so is a loaded value reading a named
variable or an expression, or read on the same chart as loaded (whose
slides are then the loaded ones); only a constant whose chart changed
is measured again. A loaded turn whose freedom goes is carried onto the
new freedom's turn only where the kernel states the two one rotation
about one line (`editor_core::mate::spin_as_chain_turn`: the spin's
line the chain's last turn's, exactly, with the exact quarter turns
between their zeros); every other value the person wrote whose
freedom goes is said dropped in the draft, with its formula, as it
lands, and the constants the new mates fix are said once. Each value row is a field showing its
formula as the person reads it (`placement::value_text`: a variable by
its name, never its id), and typing replaces it. The row says it as an
equation (`props::Equation`, `pane::create::formula_field`):
`slide along x =` ahead of the field and, where an expression drives
the value, `= 0.035 m` after it, read under the landed document the
proposal was read from; text typed and not yet committed says its own
value where it reads as a formula, and none where it does not. A
mate's offset row and a dropped value's advisory say theirs the same
way. A freedom that reads
no number where the copy stands, or a mate whose kind does not
resolve, is said, never written as `0` or read as a plane. "A mate in place of a
slide or a spin" is *add a mate*: the value rows shrink to what the
admitted mates leave.

**The door judges each change before it lands.** The session runs the
draft's `SetBundle` on a scratch recording and solves it
(`DocSession::bundle_door`), so the panel names the door's refusal or
the placement's fault — mates repeating an equation, a freedom left
unpinned, two spaces, a side off the copy, a pick its kind cannot read
— over the held draft, which the person can still change; the editor
stays open through every change (`ToolKind::commits` closes it on
none). A copy that would not stand (a fault, or a read that does not
evaluate) is not written: `SessionOp::SetBundle` refuses it
(`Refusal::PlacementFails`), and the editor holds the draft. The
door's judgement is kept per generation and op
(`DocSession::bundle_judgement`), so a change is solved once however
often the panel, the picture and its own landing ask. Where the draft
stands with the document is one value (`PlacementEditor::draft_standing`,
`placement::HeldDraft`), asked with the session's busy state, that the
panel's line and the picture's drawing of the draft both read. A draft
that waits for the picture, not yet offered, is judged by the door
and drawn as the judgement stands it: every copy the scratch solve
stands elsewhere — the edited one, every copy mated to it, and every
copy placed from one of those, each read by its body's frame in its
space (`pickindex::preview_copies`) — is drawn there if it is a copy
of one body, under the display frame of the space it stands in
(`display::PreviewedPlacement`), as the profile editor draws its draft
in place of the committed loops; the line says it waits and is drawn.
A waiting draft the door would refuse says the refusal; one that
derives no bundle yet (a seat empty) says that it waits and draws
nothing; a draft the picture has answered is offered, not drawn. Where
the draft draws nothing, the picture draws the document, from its
second source: the last change committed through the door
(`DocSession::bundle_landing`) is drawn where its solve stands the
copies until its run lands or an undo takes it out, whatever else
changes meanwhile and whether or not the editor stays open.
**A placement's target is its own property, and no mate changes it**
(Ev, 2026-11-01). The editor's first row is the target ("into:
<space>, not the world"), and re-seating it is the one edit that changes a placement's
target: a live change like any other, judged by the same door and
undone as one step. The target is picked as a body (its space) or as
the world or a new space. A mate is a constraint of one placement and
reads its `to` in that placement's target: a `to` picked in another
space is held, the panel naming both spaces, and each placement that
would relate them is offered beside it, saying what it strands: "into
<that space>", and, where the body picked is no copy, "place <that
body> here and mate to that copy". Each is tried whole, the rest of the
draft written with it, and is a button only where that one press lands,
leaves the draft holding nothing and raises no failure a person sees, a
node's own, the product's or a body nothing uses
(`DocSession::relating`); what it leaves behind is said under it
from that same run. Where moving the placement would break something,
the way is said in words with what it breaks, and where there is no
button what refused each try is said. While a run is out the last answer
stands, not to be pressed. The first is the draft's one `SetBundle`; the
second is one action,
`SessionOp::PlaceAndSetBundle`, which places the body into the draft's
target by the identity bundle, seats the picked entity on that copy and
writes to nothing already there. Which space
a body stands in is said wherever a body or a copy is selected ("in the
world"; "in the space of Extrude 1, not the world"), in the words the
editor's first row uses, and the picture tells a shown space that is not
the world apart from the world. A target change keeps every
value's number, now on the new target's axes, so changing the target
back restores the document. It keeps every mate as written; a mate
whose `to` reads the old space makes the copy fail, so the change is
held, each such row marked, until its `to` is re-picked or it is removed
("strike the N that read <old space>", the freed values measured where
the copy stood, as `remove` measures them). A value along a direction
or about an axis read off the old space holds the change the same way,
is marked, and is struck with them, its freedom measured afresh. Reads of the copy left in
the old space are admitted, unresolved and typed (D10
`[placement.spaces]`, as deleting a variable leaves its readers): the
change names each one it strands and marks it on its row, and one undo
takes it back.
`SessionOp::AddMate` is the API's spelling of one mate added to a
placement's draft and applied as the editor applies it.

**A new body lands unplaced** (Ev, 2026-10-31). No gesture writes a
world `Place` on the person's behalf. A construction, a feature or a
boolean lands where D10 `[placement.spaces]` puts its body (its own
space, or its inputs'), and the mirror writes `body ∪ image`. An
inserted part is a fresh `new_space()` and the instance into it by the
identity bundle (`editor_core::stand`: no mate, and the constant `0` on
each slide and spin), in one action. A feature gesture — a fillet, a
chamfer, a mirror, a split, a pattern fused or not, a combine — lands
where the pick was seen. Picked on a copy, it reads that
copy in the copy's space (`fillet(C)`) and takes over the `⊔` operands
and the product slot that read it, writing no placement's source; the
other copies of the body are untouched, and the Properties pane says
the result belongs to that placed copy, with a button to the original
body (`frame::placement_offers`). Picked as the body itself (in the
tree, or shown again in the View pane), it makes a new body, and that
body offers, one explicit step per source, to redefine the sources the
body's placements read onto it (`world::repoint_offer`,
`SessionOp::RepointPlacements`; VARIABLES VR4): "Re-point bracket onto
F", or for an anonymous source "Re-point the copy C5 onto F". A
placement reads its body through a source, `bracket = B`, so the
re-point is one definition edit, `bracket = F`, through the kernel's
takeover (`Recording::take_over`), with the `Rebind`s of what reads each
copy and of what selects in the source (each copy's mates' `on` sides,
which select the source), in one action. A source defined as another
source follows it and has no button of its own, and a source whose
re-point would refuse is left out: the offer asks the button's own
checks (`session::repoint_refusal`, the takeover's first edit through
the definition door and the load's whole-document check), so a source
the new body itself reads (a cycle), one a reader could not take (a
member left reading a member of no family), or one whose copies a pick
reads that the re-point would strand has no button. The offer is read
once per document change, not per frame. The offer is a reading of the
document, not a question: it stands on every drawn body that reads,
at any depth, as a body, one a source places (and on no placed copy),
as a fact with its button — "bracket (2 copies) copies B, which this
body is built on", "Re-point bracket onto G" — for as long as that is
true, and nothing records a decline: not pressing it is the decline. The source's own row
and the placement's "copy of" row re-point too, onto the selected
body, under the offer's verb and asking the offer's check: where it
refuses, the button is disabled and says the refusal, and where the
source reads that body already there is no button. With no body
selected, or the copy itself, as its editor opens, it reads "Re-point
the copy of Extrude 1…", greyed, and says to select the body it should
copy. No gesture re-points a
placement unasked. A pattern's member 0 stands
where the body stood. A split takes the seen body over by
`above ⊔ below`, its two halves standing where that body stood. A split
of a body that placements read writes `above ⊔ below` too: that `⊔` is
the new body the split makes, as a fillet makes `fillet(B)`, and it
offers to re-point the placements onto it, the halves standing in the
body's space where the body stood. Where nothing reads the body, along
a seen path or as a placement's source, the split's halves are drawn in
its place. What reads the body in a `⊔`'s list is written into that list:
one entry for the body a feature makes, one splice for a pattern's
family, one for each half of a split, so no gesture writes a `⊔` inside
a `⊔`; the `above ⊔ below` is for the product slot and the placements,
which read one body. A second copy of a body is a second placement of it:
Place on the body, shown again in the View pane and picked as itself.
Every placement is a copy to the viewer, wherever its target stands
(D10 `[placement.placement]`: "each placement is a copy of its own"):
one placed in its body's own space or in another construction's
space, as Place's and a pattern's are, is a copy as one in the world
is. The body a placement copies (`world::copy_source`, down its source) is
what the re-point offer and the way to the original body read; the
placed badge counts a body's readers at the source seat
(`ReadIndex::placements_of`), and the placement editor's `on` side selects in the source
the placement reads (`bracket.top`); a pick on a copy seats that copy.
Projecting a pattern member writes
nothing: a pick on a drawn member seats `family[k]`. The Place tool's
first pick, in the picture or in the graph, takes one route
(`placement::door_on`, A11's member walk included): on a body picked as
itself it is Place, and then the editor on the placement Place made,
its six value rows where the body stands; on a copy it is that copy's
editor, the bundle's values as written; on a pattern's member or its
family it is the pattern's editor, where its spacing and step are its
values; on a split picked whole it asks for the half. A profile, and
anything else that is no body, opens nothing, said
(`PlacementEvent::NotPlaceable`). Place refuses a copy (`Refusal::PlaceOnACopy`): a copy is
edited by its own placement. **A relation between two spaces is written
only by a press whose control names it**: a tool writes no placement,
and changes no placement's target, that its control does not say (Ev,
PRs 6269 and 6600). A combine whose operands stand in two spaces says so
once both are picked, and its commit names what it will write as well as
the boolean. Today's means: the operands are brought into the first
operand's space, and where that would leave something owed into the
space of the first of the others, in pick order, that lands. An operand
that nothing places is placed there by the identity bundle ("Place
Extrude 2 into the space of Extrude 1 and subtract"), and a copy or a
family is moved there, its values kept ("Move Pattern 1 into the space
of Extrude 1 and subtract"); either is one press and one undo step, and
nothing drawn shifts. The commit is offered only where it lands with
nothing left owed: no constraint of the moved placement and no other
reader reads the space it leaves, the product included, and what is
placed stands where it is drawn. Where no operand's space will do, the
panel says what is in the way in the first's, by name, and opens the
placement's editor on its into row; the Boolean tool comes back with its
picks when that editor closes (`Tools::edit_in_the_way`), another
placement's opened from it included; where another tool or another
document opens instead, the status line says the picks went. Nothing a place gesture writes
reads the copy's geometry.

**A delete splices by continuation** (DM6,
`crates/editor-core/REFERENCES.md`; `editor_core::continuation::splice`). The
delete hands each reader of the deleted node to the body that node
continues — a fillet's, a chamfer's or a shell's input; the one
operand an operator is left with; a cut's target once its tool goes —
as explicit `SetParam`, `SetMembers`, `SetProduct` and `Rebind` edits
in one action, and takes the readers of a node that continues nothing
with it. What a node continues may be one member of a family (a cut
of `xs[k]` whose tool goes): a list operand is handed that member, and
a seat that reads a whole body (a placement's source, the product)
cannot be, so there the delete refuses (`Refusal::Unspliced`) and
deletes nothing. Nothing about how the node was made is recorded or inferred:
the plan is read off the recipe, so adding a feature and deleting it
leaves the document as it was, and a mirror's image or a sketch's
profile (the piece its gesture made) deleted collapses the union back
to the body. The delete button prices the nodes that go and the
names the delete strands, counted off a rehearsal of the delete itself
(`DeleteAffordance`).

**A body reaches the product through one door.** Nothing joins the
product unasked, a document's first body included. **Add to the
product** (`SessionOp::AddToProduct`) is offered on the body under a viewport pick, on a
selected drawn body, and as the action of the `EmptyProduct`,
`StrandedProduct` and `unused` recourses, each one action and one undo:
a copy in the world is added to the slot (`SetProduct`); a placement's
copy that nothing in its space reads (no operand, no mate pose, no
pick), and whose own constraints read nothing there, has its placement
re-targeted into the world by the target edit, its values kept, a space
the gesture minted and left empty deleted, and is added; bodies mated
together in another space are added together, as below; any other body
is placed into the world by the identity bundle and that copy added. A
fresh body therefore reports `unused` (D10 `[operations]`), with this
door as its recourse.

**Bodies mated together in one space enter another together, as one body
placed once.** Mating a tube to an elbow in the elbow's space says where
the tube stands against the elbow. Taking the pair into the world adds
where the pair stands, and says nothing else over again. Today's means:
on any body of such a group, the product door names every member on its
control ("Add HollowTube 1 and the copy of HollowTube 2 to the product")
and writes their `⊔` in that space and one placement of it into the
world by the identity bundle, as one action. No mate, value or target of
a member is touched. The members are proposed from the mates once; from
then on the `⊔`'s own list is the group, and a body mated on later joins
it by another press, never by itself. A pick on a
piece of a placed `⊔` reaches that member's own placement, and a member
is taken out on the `⊔`'s list: from the picture by a click on its
piece, the control naming every body the press takes, while the group's
own box takes out the whole group.

Bodies are mated together where a mate of one reads the other. Two mated
to one datum alone are not, and enter the world each by its own press;
nor are two a feature has since taken both of, where one of them is
nothing outside that feature's body: the mate is inside it. Where both
are still drawn outside it, as when the plate and the bolt each have a
fillet and the originals are also cut one from the other, the fillets
are mated still. Where it took one member of a pattern, the others are
mated still, to what it made.

A member is the drawn body it has become: a fillet of the elbow, a
pattern's whole family, and not the elbow. A group holds each body once,
so a listed body that has since become another is the same member: the
press re-points its entry in place, and the control says which body
replaces which. Two features that each took one body made two versions
of it, and a group holds one: a press on the other puts it in the place
of the one listed, and the control says so in the same words. A split's
halves, and features that took different members of a pattern, are
bodies of their own and stand together. Taking out the last member
but one leaves a `⊔` of that one behind the same placement, so nothing
that names the group's copy moves and adding the body back is the same
press again; taking out the last takes the group's copy out of the
product and leaves its placement. Where no one press brings the group
together the control is greyed and says the steps: two members the world
holds apart, or a copy there of a member as it was before a feature.

A press changes only the placement its label names, and takes only the
body clicked and what is mated to it. Where a member already has a copy
in the world, that placement is re-pointed onto the `⊔`, through a source
of its own, so no other placement of the member follows. Where the world
holds the group more than once, its placements copy one list, so joining
it or taking out of it changes each, and the label names them all. Where the click
does not say which of several is meant there is no button, and the words
name them and say which to click: a member the world holds twice, where
the click is on neither copy, or a body mated to that has since become
several, where it is on none of them (a mate reaches one drawn body, and
the `⊔`'s own list says which once it holds one). It asks only where the
answers differ: where other mates hold all the several together, any of
them brings the same group, and the press brings it.

**A button that answers a fault clears it.** It asks its own act's check
first, as the re-point offer does, and is drawn only where one press
lands, clears that fault and raises no other. Where no single press
does, there is no button, and the fault says the steps in words. One
button may still refuse: the accept of a part's updated version reads
the part's file again at the press, and says so where that read does not
serve.

Today's means: the act is run on a scratch copy of the document, that is
evaluated, and the faults of the two are compared, once per landed
document (`DocSession::clears`). The trial runs on a worker of its own
(`evalseam::TrialService`), so no frame waits for one, except in the
browser build, which has no threads and runs it in the frame. A control
not yet answered is drawn greyed with "checking what this would do", and
so are the steps the last trial left in words (`widgets::trial_words`).
What the selected body asks is answered before what the findings do, and
the press stages the act again before it is recorded. Two acts are tried
in the frame that asks: a combine, once per pick
(`DocSession::combine_offer`), and the repeat of a creation once per
member, once, as the refusal that carries it is made
(`DocSession::landing`). Nothing is asked while a gesture or an edit has
no run of its own; its controls are drawn greyed with the last answer.
Every answer is kept under the document and the run it was asked of
(`generation::RunMemo`). The faults compared are a node's own failure,
the product's, and a body nothing uses, one list for every act tried
before it is offered (`session::product::Faults`), the placement
editor's `DocSession::relating` among them; an at-rest finding between
bodies the product did not hold before is not among them. Three acts are
asked only whether they land (`DocSession::lands`), since their outcome
costs a gather of the product for each finding or an evaluation of the
part: an assertion the kernel minted for the very finding it quiets, the
number it mints for a count that fails, and the accept of a part's
updated version.

**Whether a document is a part is said before it matters.** A saved
document can be added as a part exactly when its product slot reads a
body: nothing stands in for an empty slot (D10 `[operations]`,
"nothing is derived from which bodies go unread"), and nothing joins
it unasked. The fact is said in both windows. In the part's own, the
toolbar always carries the product as one entry of text, as it always
carries `checks:`: "product: Extrude 1", a link to that node, or
"product: none — this document exports nothing and cannot be added as
a part". It is never a finding and never red; where the product is
broken (it reads a body that is gone, say), the toolbar's red
`product:` fault badge stands in its place, as it does today. Its
hover says what the product is (what **Add part…** puts into another
document, and what export writes) and, while it reads none, where the
act is: select a body and press **Add to the product**. In the other document, the **Add part**
chooser lists the other documents in its folder by file name (the
open document is not listed, and a document's id shows on hover
only). A document whose product is empty stays listed, greyed, with
its reason in plain view ("pin.pncad has no product: open it and add
a body to its product") and **Open pin.pncad** beside it. Picking it is
refused with that same refusal before any node is made, and **Accept
updated version** is refused the same way onto a version whose
product is empty. Before the document is first saved, **Add part…** is
greyed, its hover saying "parts are added from the folder this
document is saved in: save it first". An instance is labelled after
its part, counted as a kind is (`pin 1`, `pin 2`), and its kind word
is **Instance**. A fault in the part's product is said in the host as
the part's: "the part has no product. Recourse: open the part and add
a body to its product."

**A mate beyond the pin refuses, typed.** The edit door reads the
bundle's families and measures nothing, so a draft whose mates fix an
equation twice is refused where it is authored
(`EditError::MateRefused` carrying `MateFault::Overconstrained`),
whether they agree or not; the editor holds the draft and says so, and the
mate is never dropped silently. The Properties pane's `remove` sits on mates
alone — a value's freedom is always set, and `SessionOp::RemoveConstraint`
refuses one (`Refusal::ValueNotRemoved`) — and opens the editor with
that mate removed, a change offered as every other is, the freed
values measured where the copy stands; the op writes the same draft. `SessionOp::IntoOwnSpace` gives a copy a
space of its own — a `new_space()`, the placement re-targeted into it
by the target edit, its values kept, held in its placement editor with
the target set to a new space where its own constraints read the space
it leaves — which the Properties pane offers beside the free-move
probe's refusal for a copy in the world, where one press of it lands and
fails nothing; where it would not (the product reads the copy, its own
mate reads the world, another copy rests on it), the pane says the steps
instead.

**The rule reads the document alone.** The mate reads poses off
geometry and its values are numbers the person supplies; the viewer's
display state — a hidden body or space, a free-move probe, where a space
is drawn — never enters a bundle.

**A placement's row is one line, and the Properties pane lists its
constraints.** The row ends with how many it holds (`tree::bundle_summary`
over `TreeRow::constraints`: `· 1 mate, 3 values`) and draws no line
for any of them. The lines under a row are its run's results and
what follows from them — a failure's words (a refused mate's carried
refusals among them) and the offers that answer it, why an assertion
has no verdict, a standing caveat — and never a constraint. Under the
placement the selection draws (`Selection::seat_node`: the placement
selected in the graph, or its copy picked in the viewport), the
Properties pane lists (`pane::properties::placement_controls`) each
mate by its number in the bundle, with the `remove` that opens the
placement editor with it removed, and `edit placement`; a value
has no button, its freedom always set, and with the placement itself
selected each value is a slot row. A constraint is no node, so it has no row in
the order of its own. The world, which every document holds and no
edit deletes, has no row.

### Closed vocabularies are declared once

The enums declared through `vocabulary!` are closed vocabularies: a
fixed set of choices the chrome offers, which something walks in order
— a radio row, a combo's options, a suite's sweep. Each carried a
hand-written `const ALL` beside it, and that second copy of the
membership was free to fall behind the first: adding a variant
compiled, the radio row silently lost a button, and every sweep keyed
on the list quietly narrowed. Which enums those are is
`git grep -n 'vocabulary! {' -- crates/viewer/src`, less the one hit
that is `src/vocab.rs`'s own doc example; no number is written here,
because a written one falls behind the grep the day a vocabulary
lands. (At the conversion, ten `const ALL` tables existed under `src/`
and nine were of this kind. `frame::WithdrawalKind` is not one of those
ten: it carried no membership list at all until the fan-out from a
`PruneReport` needed holding to it, and the list it got was projected
rather than written. `marks::EdgeLane`, a renderer's draw order rather
than a choice the chrome offers, and `tools::FormKind` were declared
through the macro from the start.)

**The enum and its `ALL` are now one declaration.** `src/vocab.rs`'s
`vocabulary!` takes one list of variants and expands it into both, so a
variant cannot reach the enum without reaching the list — the same
construction `crates/profile/src/path/program.rs` uses for the arc-mode
and verb vocabularies (one declaration, every projection expanded from
it), and no new dependency in a crate whose default-feature graph is
deliberately the kernel's. Order is the declaration's, because these
lists are read in order and several say so in their own docs; where a
form wants an
order the type did not grow in, the **enum** is written in the form's
order and says why.

**Two shapes, and the test that says which.** A LABELLED vocabulary
writes each variant's word in the declaration and projects
`[(Self, &'static str); N]`; a BARE one projects `[Self; N]` and keeps
its wording in a `label`/`name` method beside it. The test is neither
taste nor a count of readers: **does anything walk the table for its
WORDS?** If something does, the words are table data — they belong in
the declaration, and the walk reads each entry's word off the entry it
already holds. If nothing does, they are not table data at all and a
method beside the enum is the whole of it.

**The sweep that produces the population** is a walk of every loop over
a vocabulary's `ALL` — one of those declared by `vocabulary!`, so a
loop over `Theme::ALL`, `pncad`'s `Axis3::ALL` or the profile editor's step list's
`profile::Verb::ALL` is outside it — read
for what the loop asks each entry for. It reads `src/` **and**
`tests/`, because the discriminator is about the words and a word read
in a suite is still a word read off the table; a sweep scoped to `src/`
would have nothing to discriminate on the two vocabularies it rules
bare, and the first tests-only word-walk would arrive unseen.

**Every vocabulary walked under `src/` for its words asks for one.**
Each binds `(value, label)` and puts that label on the control
it draws: `pane::create`'s profile row, pattern-rule row,
pattern-output row, blend-kind row and projection-selector row. So all
of them are LABELLED, and
there is no shorter account of them than the sweep itself: their words
are table data because a table walk reads them.

**`ToolKind`, `FormKind`, `Seat`, `WithdrawalKind` and
`marks::EdgeLane` are the rest, and are BARE.** `EdgeLane`'s list is named `DRAW_ORDER`
rather than `ALL`, because its order is the edge pass's priority; `gpu`
walks it to lay out the vertex buffer and the per-lane style rows, and
reads no word off it. `WithdrawalKind` is walked under `src/` and is
bare anyway,
which is the discriminator doing its job rather than an exception to
it: `frame`'s own `every_withdrawal_kind_has_a_producer` compares the
KINDS `Withdrawal::all` produced against the list, and reads no word
off it. A withdrawal's sentence is composed by `Withdrawal`'s `Display`
from the kind and the faults under it — a count, a consequence clause
and each cause's own `Display` — so the words were never table data to
begin with. The other three are bare because
no loop under `src/` walks their lists at all: a tool's or a form's
word appears inside a sentence `tools` composes, and a seat's inside
the refusal sentences `seats` and `session::refuse` write — wording
read against that discipline rather than against a row of buttons. The
suites do walk those lists, and walk them for the VALUES:
`tests/combine_ops.rs` maps kinds to booleans and drives one op per
seat, where the seat's word reaches only an assertion message about the
single seat that failed, and `tests/frame_policy.rs` reads
`FormKind::ALL` only for its length. A walk that would still do its job if the words did not exist
is not a reader of them. The suites also walk two ALREADY-labelled
lists for their words (`tests/combine_ops.rs`'s pattern-output row,
`tests/blend_authoring.rs`' blend-kind row), which confirms the shape
those two already have rather than deciding it — and is the only thing
the `tests/` half of the scope has yet had to report.

**Neither shape holds a second ordered list of the words.** A labelled
vocabulary's `ALL` carries each word beside its variant, so the order
and the reading are each declared once; a bare one
carries no word in its table, and its method is the only place its
words are written.

**What the macro cannot express**, stated because it is a one-way
door: fieldless variants only, and no explicit discriminants — the
labelled arm spends `= …` on the word, so `#[repr]` numbering means
un-converting the enum. `src/vocab.rs`'s own doc carries both, and the
rustfmt cost below.

**rustfmt does not reach inside the invocation**, so the variants and
variant docs of every one are formatted by hand. Demonstrated rather
than assumed, and not fixable by making the body parse: `src/vocab.rs`
records the experiment, and a gate for it was weighed and declined
(`work/ciw/rustfmt-does-not-reach-a-macro-wrapped-declaration-block.md`, closed).

Two kinds of list stay hand-written, and each is a different answer
rather than an exception:

- **A registry of struct constants** (`Theme::ALL`) is not an
  enumeration of variants at all — there is no exhaustiveness for a
  match to borrow, and its doc already argues it is the single list.
- **A deliberately partial list** claims no completeness, so forcing it
  would force the wrong thing: `SUBJECTS_WITH_AN_EXPIRY_ISSUER` names
  three of six `Subject`s, each tool's seat list names its own seats,
  and `MATE_KINDS` offers the two pose kinds one face pick reads. Each
  says why in its own doc.

**A partial MIRROR is told when the enum it mirrors grows**, which is
the weaker thing that is true of it and the whole of what a mechanism
may force here. `src/vocab.rs`'s `partial_mirror!` holds a roster
classifying every variant of the mirrored enum as offered or as
deliberately absent WITH ITS REASON, over a match with no wildcard: a
variant added to that enum is neither until someone writes one of the
two, and the build says so. Two sites take it — `MATE_KINDS` over
`VarKind` and `SUBJECTS_WITH_AN_EXPIRY_ISSUER` over `Subject`. The
macro has two shapes, because what a site OFFERS decides whether a seat
of it can drift: a hand-written list, as both sites are, gets a
per-seat assertion and a count check, while an enum whose `ALL` is
projected (the `onto` arm) has no second copy of its membership to
hold, so its roster names a counterpart instead. A tool's seat list
takes neither and is not a mirror: it SPECIFIES that tool rather than
tracking `Seat`'s membership, so a new seat no tool asked for is
absent from it correctly.

A list that mirrors a vocabulary ANOTHER crate owns is not a third
kind, and the boolean form is why: **a mirror claiming completeness is
held by something the owner declares, never by hand.** What the owner
publishes decides the shape, and two shapes are in the tree.
`topo::BooleanOp` publishes its own `ALL` beside the declaration, so
this crate maps over it and writes only the words an op needs at an
exhaustive match. `egui::PointerButton` publishes a count and no list,
so `pane/viewport.rs` sizes its array by `NUM_POINTER_BUTTONS`, holds
the entries pairwise distinct, and converts through an exhaustive
match — length, distinctness and totality together leaving exactly one
permutation of the enum. Different declarations, the same guarantee.
A mirror that can point at neither is what this refuses; what stays
here is the partial case above, which wants no such list.

The second shape is held by the compiler rather than by the gate below
— a `fn` returning a sized array is no `const` item — so it earns no
allowlist row. That is the guarantee being stronger than the gate's,
not an exemption from it.

**A gate holds this, and the table below is its allowlist.**
`scripts/gates/viewer-vocab-declared-once.sh` scans `crates/viewer/src`
for a hand-written membership list in either of two shapes — a `const
ALL`, and any `const` array literal of two or more `Type::Variant`
entries, which is the same list under a different word — and reds on
one the table does not carry. `static` opens an item in both arms, for
the same reason the second shape exists. A converted vocabulary is not
a hit: `vocabulary!`'s `pub const ALL;` declares no array literal, so
a converted one is quiet without an entry. What the gate reads is this
section rather than a list of its own: the ROWS below are the
allowlist, and the KINDS they may claim are the bullets of the
two-kinds list above — the list the sentence *"Two kinds of list
stay hand-written"* announces, and no other. That sentence is matched
only where it OPENS a paragraph, so quoting it in prose, as this one
just did, is a mention and not a second announcement. Both halves are
read only WITHIN this section, so the roster cannot drift onto another
page's heading and go on being read.

The kinds are read only under that sentence, and that scope is
load-bearing in the other direction too: **the prose in this section
may carry bulleted lists like any other prose, with one exception.** A
bulleted list that is the NEXT thing after the ratified list, separated
from it by nothing but blank lines, is not a second list at all:
CommonMark makes the two ONE loose list, every renderer draws them as
one, and the gate reads its items as ratified kinds and reds. The rule
that yields the exception is the renderer's rather than the gate's, and
it is the rule for finding the population too — anything that closes
the ratified list first, a paragraph or a heading or a table, makes the
next bulleted list a separate one, and a bolded bullet anywhere else in
this section is not a ratified kind. Indentation does not separate two
lists either: a marker up to three spaces in is an item of the SAME
list to a renderer and to the gate, and at four spaces it is the
bullet's own nested content, or the paragraph's, or a code block.

The gate pins the announcing sentence and carries the NUMBER of bullets
as its own constant, and it refuses those two to disagree — so a third
kind is an amendment argued here, rewording that sentence's number word
and adding a bullet, AND an edit to that file moving both of its copies
of the count, not a new word in a table cell.

The roster retires itself in both directions — a list added without a
row reds, and a row whose list has been converted reds too, because an
allowlist entry with nothing behind it is a ratification the next thing
written at that name inherits. It does not spread, either: **one row
ratifies one list.** Two rows for one list red, and so does one row for
a module that declares two lists under that name, because the row is
keyed on the module and the name and cannot say which of the two it
meant.

The gate runs in ci.yml's `lint` job on every tier, so an edit to this
table alone fires it.

What it does not see is `crates/viewer/tests/`, deliberately: the
suites' hand-written variant lists are inline arrays in a row, not
`const` tables, so this scan would not find one if it looked —
`work/view/viewer-suites-hold-hand-written-complete-variant-lists.md`
is theirs. Nor does it see a list that is not a `const` or `static`
item, which is why each tool's seat list is named in the bullet above
rather than in the table. What it decides is that a list is
hand-written, never that the roster still says what was ratified here:
a bullet and the cells claiming it, reworded together, are consistent
and both green. The gate's own header states that blind spot; a review
is what covers it.

#### The lists that stay hand-written

| List | Module | Kind |
|---|---|---|
| `MATE_KINDS` | `placement` | A deliberately partial list |
| `SUBJECTS_WITH_AN_EXPIRY_ISSUER` | `frame` | A deliberately partial list |
| `Theme::ALL` | `theme` | A registry of struct constants |

**This table is the roster**, not a summary of one. `Module` is the
module the `const` is declared in, `List` is how it is written there
(an associated constant carries its type, `Theme::ALL`), and `Kind` is
the bullet of the two-kinds list above that ratifies it, word for
word.

The type in `List` is for a reader, not for the gate: what the gate
keys on is the module and the constant's own name, because an
associated constant's declaration says `[Self; 3]` and the type it
belongs to is the enclosing `impl` header, which only a parse would
find. That is why one row ratifying two same-named lists in one module
is a red rather than a silent second ratification — and why two lists
that a module and a name cannot tell apart need one of them moved or
renamed, not a second row.

### A policy over an enum names every variant

This is the one statement of why the crate's decisions are spelled the
way they are; the sites carry only their local reasons.

**Where this crate decides something over an enum, the decision is a
`match` with an arm for every variant and no `_`.** Which tool an
operation closes, which refusal offers to create a variable, which
node a seat admits, whether a row is a fault. A subset pattern —
`matches!(x, A | B)`, `!matches!(x, C)`, a `_ =>` arm, a bare binding
standing for "the rest" — answers for every variant it does not name,
including the ones nobody has written yet, and nothing goes red when
the enum grows. Named arms turn that growth into `E0004` at the
decision, so whoever adds a variant writes its answer where the policy
lives. The variants whose answer is the common one are grouped into
one arm, and the comment on an arm says why its variants get that
answer, never why the arm is there.

**Four shapes keep their wildcard, because none of them is a policy:**

- *Identity* — the question is the variant itself, so a new variant
  correctly answers no: the read doors on
  `tools::Tools`, `app`'s "was this op an `Open`".
- *A downcast* — the pattern extracts the payload only one variant
  carries: `frame::retype_draft`'s search for the expression op,
  `drafts`' profile edit.
- *A guard's fallback over a value that is not a variant question* —
  a guard comparing whole values (`Refusal::preferred`'s rank, a path
  that may be empty) needs a catch-all for its `false` case. That is
  all such a `_` may cover: where the arms name variants, the fallback
  names them again rather than standing for the rest
  (`frame::frame_status`, `pickcache`'s attempt step).
- *Not a closed enum* — tuples, slices, strings, numbers,
  `Option`/`Result` shapes, and `egui::Shape`, whose variants are the
  toolkit's to add.

**A decision asked in several places has one home, and the places
call it** — otherwise each copy is a separate subset waiting to
disagree: `session::refuse::admits` (the commit door, the tool seats,
and `sketch`'s frame list and frame placement), `session::select::resolves`
(a live selection, an unresolved one, and a mate pick that survives a
landing), `sketch::PreviewError::is_unfinished` (the preview's retry and
`PreviewError::tone`, which the profile pane draws with), and `session::refuse::Refusal::parse_error`
(`frame::retype_draft`). A decision over
TWO enums names both: `ToolKind::commits` matches every tool and reads
`tools::committed_by`, which matches every operation, so a new tool
and a new operation each red.

### What the boundary does not decide

The rule says where things live. It does not say the wording family
has one shape. **The count below is over SHAPES, not over sites**, and
saying so is half the repair: the sentence used to read *composed six
ways across five modules* without stating what a *way* was, so a
reviewer meeting a new site could not tell whether it made seven or
was one more instance of a way already counted. A shape has no
syntactic marker and no grep produces the population, so the
enumeration rule is the list itself — **five shapes, composed in four
modules of this crate** — and a new site is a sixth member only when
its shape is not one of these:

- **A composer on the vocabulary type, one home, called by every
  surface that shows the sentence** — `Refusal::affordance_said`,
  `::exists_wording`, `::offer_wording`, `::undeclared_wording`
  (`session::refuse`), and
  `ChooserBackend::unusable` (`platform`, spent at two
  `on_disabled_hover_text` calls in `app`).
- **Composed in the vocabulary's own `Display`, riding the sentence**
  — `Refusal`'s `NoDocumentDirectory` arm (`session::refuse`).
- **A named `&'static str` owned by the layer the fact belongs to and
  spent by more than one door** —
  `editor_core::edit::UNKNOWN_VAR_RECOURSE`,
  whose home is the crate that owns the fact.
- **A literal at the chrome site, composed where it is drawn** —
  `pane::create`'s *pick a face in the viewport to draw on*, `pane::profile`'s *its
  last step has to target the start*.
- **A reason accumulated as chrome-local data and rendered once** —
  `pane::create`'s `blocked: Option<&'static str>`.

The four modules are the ones a shape is COMPOSED in —
`session::refuse`, `platform`, `pane::create` and `pane::profile` —
not the ones that spend one: `app`, `forms` and `frame` each render a
sentence composed elsewhere and add no shape. Naming ONE shape for the
whole family is still a separate question.

## Rustdoc posture: the host all-features pass is the link gate

**At the browser target every link into host-only code is unresolvable
BY CONSTRUCTION, so a lint that cannot tell that from a broken link is
the wrong instrument for a browser pass.** This is the shape
`scripts/doc-gate.sh` already records one axis over, on features: with F
off, every link into F-gated code is unresolvable by construction, and
the answer there is to allow `rustdoc::broken_intra_doc_links` for that
pass ONLY — stated at the site as the cost of the widening rather than a
tidiness flag (`RUSTDOC_LINTS_INERT`). The target axis gets the same
answer for the same reason, and the reason is not that the browser docs
do not matter: it is that the lint cannot tell *this link is broken*
from *this link's target is in the other half*.

**So the link gate is the host pass at `--all-features`**, at
`-D warnings`, which CI runs. It holds every page it renders —
including the case no by-construction argument covers: a link that
resolves at NEITHER target is broken on a host page and reds there.

**There are TWO host passes, and only one of them judges links.**
`scripts/doc-gate.sh` documents this crate a second time at DEFAULT
features on any run whose change filter did not seed the toolkit
(`--skip-viewer-toolkit`), and that pass renders the renderer-free half
ALONE: `app`, `drafts`, `forms`, `gpu`, `loss`, `pane` and `widgets` are not
compiled there, so a link into any of them is unresolvable by
construction — the same shape as the feature and target axes above, in
a third place. **Ev ruled on 2026-09-11 that the renderer-free half MAY
link into the `app`-gated half**, and that pass runs
`RUSTDOC_LINTS_INERT` accordingly, stated at its site. What is checked
where, exhaustively:

- **At `--all-features`** — every link in this crate, both halves. A
  branch whose diff touches `crates/viewer` takes this pass, because
  `scripts/ci-filter.py` seeds `RUN_VIEWER_TOOLKIT` off that diff, so
  whoever writes a broken link reds on their own branch.
- **At DEFAULT features** — every rustdoc lint EXCEPT
  `broken_intra_doc_links`. The renderer-free half's prose is held to
  all of the rest on every run, which is what that pass is still for.
- **Nowhere** — a link in the renderer-free half broken by its TARGET
  moving. Writing a link means diffing `crates/viewer`, which seeds the
  toolkit; but a link also breaks when the item it points at is renamed
  or deleted, and that happens on someone else's branch.
  `cargo_scope` is the dependent closure while `run_viewer_toolkit` is
  keyed on the SEEDS — `scripts/ci-filter.py`'s
  `res["RUN_VIEWER_TOOLKIT"] = "true" if seeds & VIEWER_TOOLKIT_SEEDS`
  (`:2495`), read by `ci.yml`'s `rustdoc (gate)` step, whose
  `if [ … run_viewer_toolkit = 'true' ]` picks `scripts/doc-gate.sh`
  over `scripts/doc-gate.sh --skip-viewer-toolkit` (`ci.yml:1890-1894`).
  So a branch seeded elsewhere takes skip mode **with `viewer` in
  scope** — and the default-features pass, link lint inert, is then the
  only rustdoc reading this crate.

  **That case is NOT empty, and it is the contingency that used to keep
  it empty that lapsed rather than anything about the mechanism.** The
  rule that produces the population is *every intra-doc link in a `///`
  or `//!` line under `crates/viewer/src`, outside the `app`-gated
  modules, whose first path segment is one of this crate's non-`app`
  dependencies*, which is

      rg -n -g '!{app,drafts,forms,gpu,widgets,pane}.rs' -g '!pane/**' -g '!bin/**' -e '(\[`|\]\()(pncad|bvh|editor_core|toml)::' crates/viewer/src

  and it prints **15** lines, one per site; add `| wc -l` for the
  number alone. **Fourteen target `pncad`**, which is itself a toolkit
  seed (`scripts/ci-filter.py:1436`,
  `VIEWER_TOOLKIT_SEEDS = {"viewer", "pncad", "bvh"}`), so every branch
  that can break one of those fourteen seeds the toolkit and takes the
  all-features pass. **The fifteenth does not.**
  `session::refuse`'s `Refusal::NoSuchVariable` doc links
  `` [`editor_core::edit::UNKNOWN_VAR_RECOURSE`] ``, and
  `editor-core` is not in the seed set — so a branch that renames or
  deletes that constant reaches `viewer` through the closure, takes
  skip mode, and nothing anywhere reports the break. **The hole this
  bullet once described as theoretical is open.**

  **What the rule cannot match**, stated because the claim above it is a
  universal: a link whose target is reached through a `use`, since the
  link text then carries the in-scope name and not the defining crate,
  and no path-shaped sweep can see it. A bare code span naming
  another crate is not a link at all and is unchecked in both passes.

  The ruling's second clause, `nightly.yml:291-293`'s
  `rustdoc (viewer, all features)`, does not close it: that row is
  `cargo doc -p viewer --all-features --no-deps` with no `RUSTDOCFLAGS`
  anywhere in the file, so a broken link there is a warning and the step
  exits 0 — measured, by planting one. It re-takes the RENDER, not the
  lint. The sweep rule this bullet owes is *the renderer-free half's
  cross-crate link targets, against `VIEWER_TOOLKIT_SEEDS`*, written
  above as the command that produces it. Since 2026-09-28 no PR runs
  rustdoc at all: `nightly.yml`'s `rustdoc (gate, every root)` runs
  `scripts/doc-gate.sh` without skip mode, so the all-features pass
  reads this half with the link lint live, once a day.

Someone who runs `cargo doc` on this crate without `app` — the reader
the renderer-free half exists for — meets one of those links as the
literal text `[crate::app::…]`, brackets and all, because the target is
not there to link to. That is the cost and it is accepted: a
`cfg(not(feature))` configuration is allowed to render badly (Ev,
2026-09-11).

**The ruling settles the SPELLING as well as the legality: a doc comment
that names an `app`-gated ITEM links it, whatever the grammar of the
sentence around it.** Until that date a bare span was the only legal
spelling, so this crate acquired two for one relationship — a reference
written as one path became `` [`crate::app::FieldWriting`] ``, while the
same reference written as a possessive stayed `` `app` ``'s
`` `remember_theme` ``. A possessive is not a prose exception: its
second span names an item, so it takes the link too. **The sweep rule
that produces the population** is every `///` or `//!` line under `src/`
carrying a backtick span whose content is an `app`-gated module name
(`app`, `drafts`, `forms`, `gpu`, `loss`, `pane`, `widgets`, with or without a
`.rs` suffix) immediately followed by a possessive — *whether or not a
second span follows it*, which is the widening that matters, because the
rule every earlier sweep here used (*whole span content is
`<mod>::<path>`*) cannot see this shape at all. Two things the rule
still does not reach, stated because a sweep whose blind spot is
unstated is not a negative result: a span naming one of those modules as
a CONCEPT rather than as a namespace (`sketch.rs`'s *"The forms' own
default is `app`'s, not this"*), which has no item to point at; and a
possessive whose first span is a type, a trait or another crate, which
is the same grammar over a different population.

**A PRIVATE target links, but only if it is nameable, and the two are
not the same test.** A private FIELD and a private METHOD resolve
(`DocumentDerived::fit_delta` and `ViewerApp::remember_prefs` are
both linked and both private), because rustdoc resolves an associated
item through its type and both host passes run
`--document-private-items` with `rustdoc::private_intra_doc_links`
allowed — the decision `scripts/doc-gate.sh`'s header argues and its own
selftest pins. **A module-scoped private `const` or `fn` does not**, and
`--document-private-items` does not change that: the flag decides what
rustdoc RENDERS, while a path is resolved by ordinary visibility, and
`crate::gpu::EDGE_CLIP_Z_LIFT` is not a path anyone outside `gpu` may
write. Measured by planting it: the all-features pass errors
*"no item named `EDGE_CLIP_Z_LIFT` in module `gpu`"*. So
`pickindex.rs`'s and `gpu.rs`'s deliberate pointer pair over their two
slack constants stays NAMED at both ends — the one population this
section's linking rule cannot reach, and the reason is visibility rather
than a feature gate. Widen the target to `pub(crate)` first if a link is
wanted, or leave it named; do not reach for `#[allow]`.

**A browser pass, if one is ever run, allows that one lint.** None is
run today, and the feature axis is better off here than this one:
doc-gate's pass 3 at least COMPILES the half it widens to, where
wasm-only items get no doc build at all. A nightly browser pass was
weighed and declined (`work/ciw/wasm-only-doc-comments-are-checked-by-nothing.md`,
closed): the gap is accepted.

**The population, dated and by name — with the instrument that takes
it, which belongs HERE.** A reading whose command is not named cannot be
re-taken, and the precedent keeps its pass in the same file as its
enumeration for that reason:

```sh
RUSTFLAGS='--cfg getrandom_backend="wasm_js"' \
RUSTDOCFLAGS='-D warnings -A rustdoc::private_intra_doc_links' \
cargo doc --no-deps --document-private-items \
  -p viewer --features app --target wasm32-unknown-unknown
```

Read 2026-09-14 with that lint set: **eight sites over four identifiers
in two files**, and an identifier is a link SPELLING, so
`ThreadEvaluator` and
`crate::evalseam::ThreadEvaluator` count apart. `evalseam.rs`:
`ThreadEvaluator` ×2, `ThreadIndexer` ×1. `app.rs`: `ThreadEvaluator`
×1, `crate::evalseam::ThreadEvaluator` ×1, `StartupError::Worker` ×3.
The fit worker adds nothing but that third `StartupError::Worker`: its
own links sit inside the `cfg(not(wasm))` module, which the browser
pass does not render at all.
The enumeration is COMPLETE rather than illustrative, and it is a
reading of the tree rather than a property of it. **Line numbers are
deliberately not carried**: doc-gate's header gives the reason and has a
drifted citation to show for it, and this crate has spent four such
findings in a day.

**The one shape that is a DEFECT rather than a cost, and how to decide
it without an attribute grep.** Ask whether the host all-features pass
renders a page for the item the doc comment sits on — the same `cargo doc` without
`--target`, then look for the page under `doc/viewer/`; it is there or
it is not:

- **It does** — the host all-features pass holds that link, and a
  browser-pass error on it is by construction. Permitted.
- **It does not** — the item is absent at the host, so the browser pass
  is that link's ONLY reader and it has to resolve there. A bracket
  resolving at neither target spells a checked claim nothing anywhere
  checks; name the item instead, as `WINDOW_TITLE`'s doc does in the
  other direction (*"`run_web` — absent from this configuration, so
  named rather than linked"*).

The test is page existence in rustdoc's own output and **not** the `cfg`
on the item, because the two come apart inside this very file:
`WebStartupError` is `cfg(target_family = "wasm")` and its variant doc
comments carry no `cfg` of their own, so an attribute test reads them as
unconditional and reaches the wrong bullet. It is not a test on the
LINKED item's `cfg` either, and it needs no special case for the `app`
feature: `mod app` is `cfg(feature = "app")`, the host all-features pass
documents this crate WITH that feature, so its page exists and its links
are held — and the default-features pass beside it judges no link at
all, so there is no second answer for this test to disagree with.

## The design plan

The ratified clauses `G1`–`G7` and the GUI questions `GQ1`–`GQ7` live
in `crates/viewer/GUI-DESIGN.md`. This page is the record: what the
code does and why it is arranged this way, kept current by whoever
changes the code.
