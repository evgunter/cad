# Running the viewer

```sh
cargo run -p viewer --features app -- [document.pncad]
```

With no path it opens on an empty, untitled document, and **New…** makes
one with a name. A path is opened as **Open…** would open it, and is the
only way to open a document where the system has no file chooser.

This page has two halves. The first is about using the viewer. The
second, from *Architecture* on, is for changing it. The decisions behind
both are in [`GUI-DESIGN.md`](GUI-DESIGN.md).

## Mouse bindings

| Gesture | Action |
| --- | --- |
| Middle drag | orbit |
| Alt + left drag | orbit |
| Right drag | pan |
| Shift + middle drag | pan |
| Scroll | zoom |
| Pinch | zoom |
| One finger dragged | pan |
| Two fingers moved up or down | tilt |
| Two fingers twisted | turn |
| Left click | select what is under the pointer |
| Hover | highlight what is under the pointer |

The toolbar's **Controls** button shows the same table, with the keys
under it. It is
`InputMap::DEFAULT.bindings` (`src/input.rs`), which the viewer itself
reads, and a test holds this copy to it.

- **A drag that no row names moves nothing.** An extra modifier key
  changes nothing, and where two rows fit, the one with more keys wins.
- **A wheel with ctrl, ⌘ or alt held is a plain scroll.** With shift it
  is a sideways scroll, which does nothing.
- **A pinch follows the fingers** where the system reports it as a
  gesture (macOS, iOS, a browser, a touch screen). A system that turns
  it into ctrl and the wheel zooms at the scroll's rate.
- **In a browser's page fingers move the view as they do a map**, and a
  tap is a left click. The point under one finger stays under it. Two
  fingers moved down raise the eye, and the model turns the way they
  twist. A pinch and a twist keep what is between the fingers there, and
  follow them. A stylus on a tablet's page moves the view as a finger does.
- **Outside a page the rows for fingers do nothing**, and the
  **Controls** window leaves them out. A finger's or a pen's drag is
  there a left drag, which moves nothing without Alt. *Not yet*: a drag
  by touch there
  (`work/ux/a-plain-drag-by-touch-moves-nothing-outside-a-page.md`).
- **Two fingers do nothing until they have clearly begun a motion**,
  which then goes on until one lifts. So a pinch does not tilt or turn
  by the fingers' jitter. A pinch and a twist can go on together, and a
  tilt goes on alone. The distances are `TouchThresholds::DEFAULT`
  (`src/input.rs`).
- **Lifting one of two fingers moves nothing and selects nothing.** The
  finger that stays pans once it is dragged.
- **Nothing is moved by dragging it.** The x, y and z fields in the
  Properties pane, under *Display*, move the space that the selected
  body is in, with everything in it. That changes only how it is drawn.
  A body in the world cannot be moved.

## Keys

| Keys | Action |
| --- | --- |
| Ctrl+N | start a new document |
| Ctrl+O | open a document |
| Ctrl+S | save the document |
| Ctrl+Shift+S | save the document to another file |
| Ctrl+Z | undo the last change |
| Ctrl+Shift+Z or Ctrl+Y | redo the change last undone |

On a Mac it is ⌘ in place of Ctrl. Each button's hover says its keys,
and the **Controls** window lists them. The table is `Control::keyed`
(`src/app/keys.rs`), which the hovers, the window and the reader of the
keys all read, and a test holds this copy to it.

- **A key does what its button does.** Where the button is greyed, the
  status line says why, in the words of the button's hover.
- **In a text field, Undo and Redo are the field's first.** Once what
  was typed there since it took the keyboard is taken back, the next
  Undo is the document's, as a click on the button would be. Moving the
  caret does not count as something to take back. While the field holds
  text that is not entered, a Redo with nothing to put back leaves both
  alone, and says so. Keys that are held down and began in the field stay
  the field's: the document is reached by a new press.
- **Any of these keys but a field's own Undo or Redo leaves the field**,
  as a click on the button does. So what is typed is entered before the
  save, and text that is refused stays, with its reason.
- **What a person did is done in the order they did it**, even when one
  slow frame brings all of it: a key is done, and the window drawn with
  it done, before what comes after it is read. So a click that comes with
  a key waits for it. If the thing under the pointer is another one by
  then, the click is dropped, and the status line says so. A press on the
  picture that can only move the camera is not dropped for a changed
  document. The repeats of held keys that piled up in a slow frame are
  one, also where the mouse moved among them.
- **Text typed in a field and not in the document goes with what the
  field was of**, and the status line says so: by an Undo or a Redo, by
  the button or by the key, by a Delete, and, in the profile editor, by
  selecting something else. Text refused in a step's field is that
  step's: a change to the other rows leaves it there.
- **A page has only the keys that a browser gives it.** Ctrl+N is the
  browser's, and on a Mac so is ⌘Y, so a page neither says nor reads
  them.

## Working in it

**One place edits one thing.** The menu bar under the toolbar (**Add**,
**Combine**, **Reshape**, **Assemble**, **Require**) lists everything
that can be made. An entry that cannot apply now is greyed, and its
hover says what it waits for. The **Properties** pane edits the open
tool, or with no tool open, the selection. The **Variables** pane under
it does not move when the selection changes.

- With a tool open the pane shows only that tool. If the selected node
  failed, its name and its failure are under the tool as well, because
  no other place says a failure in full.
- **A tool opens on what is selected**, when that is something it takes:
  it is the first pick, as a click on it would be. A tool opened for
  something (a finding's button, a slot's re-pick) keeps that instead.
  What a tool only opened on is not work, so closing it loses nothing.
  Opening a tool writes nothing to the document: where the first pick is
  the commit too, as for a body in the Place tool, the selection is
  offered on a press.
- What the menu bar opens or makes is shown: it brings the pane to the
  front of its tabs. So do a tool opened from anywhere else, one that
  was open already included, and the field that a failure's button
  opens. The **View** tab can be put over it again, and stays there: a
  pick, an undo and a redo ask for nothing. A new profile or path leaves
  the open tool, which would stand in front of its editor.
- **A file dropped on the window is opened**, as **Open…** opens one:
  asked about where work would be lost, and refused in the same words.
  While it is held there, the picture says so, by name where the name
  is known: a browser gives none before the drop. Of several dropped at
  once none is opened, and the line under the toolbar says why.
- Closing a tool leaves the selection alone, and a commit selects what
  it made, and brings it into view in the graph once the pointer is off
  it. What an editor holds that the document does not is let go when the
  editor is left, and that is said. A profile's outline is not held so:
  each step of it is in the document ("A create gesture commits the
  node").
- With no tool open the pane has the node's name, its status and
  **Delete**; what can be made from it; its own values; and, folded,
  what it reads and what reads it, and how it is displayed.

**A value is one row**: `distance [10 mm] …`. The unit is part of the
field. Naming its variable, setting its range and picking a unit are
behind the `…`, which a right click opens too. One that is in use shows
its state on the row (`= t`, `5..20 mm`).

- **A value that you type gets a variable of its own**, whatever the
  field read before. Where others of its kind have the same value, a
  menu beside `same value as` offers to share one. Sharing a variable
  that has no name asks for one first, because every shared variable has
  a name. **keep separate** ends the offer. A lone `0` is a constant:
  typing it brings no offer, and it is never offered.
- **A field that reads a shared variable cannot be dragged.** Typing a
  value there makes it the field's own again.
- **A drag moves a value by a share of itself**: a hundredth for each
  point, so 100 points double it, landing on round figures of its unit.
  A zero has no size of its own, so a length moves by a share of what
  the picture shows, an angle by a share of a quarter turn, and a bare
  number by a share of one. A count moves by one in ten points at the
  least. Shift is ten times finer. Dragged back to where it began, it is
  the number it was, to the last digit.
- **Text that is refused stays in the field**, a variable's row and the
  placement editor's fields included, with the reason under it,
  until the field takes another entry or Escape puts back the document's
  value. Each field keeps its own, whatever another refuses.
  If the document comes to accept it, the line under the field says that
  it is not entered yet, and Enter enters it.
- **A count is a whole number.** One typed with a fraction is refused, and
  never cut to the whole number under it. `2.0` is `2`. A form's own
  count, as which copy of a pattern to read, is the same: it reads `1 + 1`
  as `2`, holds a number and so reads no variable, and refuses a number
  past its ends as well. A form is not committed over a count whose field
  shows text that it refused.
- **A value that nobody wrote** (a result, a measurement, the camera) is
  shown in your own units: metres and `pi rad` until you pick others.
  Pick them in the **written in** row at the top of the profile editor.
  That sets them everywhere, and is also how a bare number typed in that
  editor is read. They are a preference (`[notation]`) and never written
  into a document. A value that you wrote is shown in the unit that you
  wrote.

**The Variables pane** has a row for each named variable and each index:
`[ t = 20 ] [ length ] [ mm ]`. A defined one shows its formula and what
it comes to, `[ w = 2 * t = 40 mm ]`.

- The dimension is fixed once a variable is declared.
- Clicking a row's field lights what the variable moves. **edit t**,
  under a field that reads `t`, goes to its row and leaves the selection
  alone.
- **New variable…** asks for a name and a dimension, and **Create
  variable**, or Enter, then makes it at zero and puts the cursor in its
  value.
- **A formula that names an undeclared variable is refused, and offers to
  make it.** Taking the offer makes the variable and enters the formula,
  as one undo step. A variable of the field's own dimension starts at
  the number the field has, so typing a name alone changes nothing that
  is built. A factor or a count starts at one, and anything else at
  zero. The form asks for the dimension only where more than one would
  fit the formula. Where the field has no one number (a value for each
  copy, or none that evaluates), the form says what the variable starts
  at, and why. Where the formula names a second unknown variable, that
  one is offered next.
- **The offer is for the text that asked, while it stands in its field.**
  Once it is typed over, put back or gone with what the field was of, the
  form closes with it. A form in which the person typed another name is
  their own: it stays, and enters nothing.

**A profile is a list of steps**: `☰ 1  line to  [10 mm] [0 mm]`. The
handle drags a step, or opens a menu to insert, remove or move one. The
step's number is drawn at its point, and clicking a segment opens its
row. Where a profile has several loops, a loop's first number has the
loop's name before it, `loop 2: 0`, and a loop of one step is said by its
name alone. A loop's name is placed where it covers no other, and a step's
number that would cover a label is left out, but the lit step's never is.

- **Add step**, under the last row of a path that is still open, adds the
  next one: the last step's verb again, or a line where that verb cannot
  follow, with the cursor in its first number. So a corner of a polygon is
  one press and two numbers. Where a line cannot follow either, the new
  row asks for its verb.
- **A step whose verb is changed keeps every number both verbs have**, as
  it was written: a centre, a radius, a leg's end, and a variable that one
  of them reads. An arc switched to another mode, or to end on the start
  or at a point, does the same, and turns the way it did, unless it was a
  corner's arc that arrives through a point, whose turn is not read. The
  other numbers are placed by what is drawn around the step. A line that
  runs until a coordinate and is made to run until the other, or to a
  point, ends where it did. A number
  gives way only where the step itself cannot be built with it, and as few
  kinds of number do as let it build: an arc's centre that is not as far
  from the start as from where the arc begins is placed again when the arc
  is made to end there. A loop that crosses itself elsewhere moves none.
  An expression never gives way, nor does a number of an arc that keeps
  its mode and its end, unless a direction bound before the arc rules it
  out.
- **A move is greyed exactly where it would make the path build fewer of
  its steps**, and says why. Each move is judged by itself, so a
  reordering that has to get worse before it gets better is greyed:
  remove the step, and insert it where it goes. A move past a step that
  is already refused cannot be judged, so it is offered.
- **A choice that the document could not hold is greyed, with why**: a
  circle, an ellipse or a rectangle on a row of a loop that has other steps, since
  each is a whole loop; and another verb, another arc form or the start
  as the end, where the step would no longer have an argument that an
  expression drives. A number written over the expression first frees
  the choice.
- Some steps are shown as written, because they run against a trace. The
  editor cannot test such a step by itself. So a move of it, or of a row
  after it, is let through, and the profile fails at that step if the move
  is wrong. A move before it is greyed only where
  the path is certain to build less. One that is let through can still
  break the path: at the written step or after it, where a later step
  decides, where the path had already stopped, or at the last row before
  the written one. Such a profile is drawn by its evaluation, so it has
  no step numbers, and clicking its segments opens no row.

**A path is written in the same steps, by the same editor, and ends
open**: a chain of straight and curved legs that a sweep carries a
profile along. **New path** inserts one with its start written, which
is of no account: a sweep reads its legs and its turns, and not where it
is drawn. So **Add step** is the first thing to press. Pressed again, it
goes straight on along the heading by a length: two steps, `continue
smoothly` and a line of that length, in one edit, so one undo takes both
back. **Add bend**, beside it, goes on smoothly into a quarter turn of
radius 20 mm, which clears a default profile: `continue smoothly` and an
arc, in one edit too. It is live wherever the path ends at the end of a
leg, a bend's own included. After a `continue smoothly` that its author
wrote, **Add step** writes the arc alone. Of the legs these write, only
the first ends at a point of its own, so an edit of an earlier leg
carries the later ones along. An `arc` given by its end alone does
end at one, and its form says so. A path turns a corner only where its author does,
since a section about its own origin is refused there. It is unfinished
until a step ends a leg. A step or an end that would close it
is greyed.

**Sweep…**, beside a selected profile or path, and **Sweep tool…** in
**Add** open one tool. It holds what is selected and takes the other, in
either order, by its outline or in the graph. The path starts at the
profile's own origin, square to it, and its left is the profile's `x`.
**heading**, the sweep's one value, turns that. A section has to lie
outside every corner: where one is refused, the reason names the steps
that would clear it, as the editor's menu does, and the path is edited
where it stands, as a profile is. Where an arc written straight after a
leg makes the corner, the refusal offers **bend smoothly there**: the arc
goes on smoothly instead, with its own radius, side and turn, written to
six figures. One press bends every later corner that an arc makes too,
each as it was drawn. A bend that turns out too tight for the section is
made 20 mm, and where that is no help, it and the arcs after it keep the
steps they are written in. Such an arc still ends at its point, so its
shape changes with its start. The button says how many corners it bends, how many at 20 mm,
and what is still refused after it.

**Extrude** inserts its node at a default depth and selects it, so its
values are edited in its rows. It starts straight, its `slide x` and
`slide y` reading 0. Once either is not zero, the picture draws the line
that the extrude runs along, an arrow through its body, while it is
selected (`marks::slant_line`).

**Revolve…** asks for the line that the profile turns about, since no
default is one that a person would keep. The picture offers the
profile's straight sides and its x and y axes, dashed. The one under the
pointer is lit and named, and the click on it makes the revolve, a whole
turn, as one undo step. Escape leaves nothing behind. A line that the
profile cannot turn about keeps the profile's colour, and its hover says
why: an arc is no line, and a line with the profile on both sides of it
would turn it through itself. That verdict is the kernel's own, asked
without building (`sweep::revolve_admits`). Where a side runs along an
axis, a click on the side takes the side, so the revolve follows it.
Until a change of the profile has been evaluated its lines have no
verdict, so none is on offer and a hover says that. An outline that has
not closed has none either, and the panel says what it still needs.

**New axis line**, a button of the same panel, is for a turn that none of
the profile's lines will do, such as a ring from a circle about the
origin, and needs no pointer. It turns the profile about its y axis moved
clear of it by at least the profile's width. That place is only a start,
so the line's slides and its spin are rows, and the keyboard is in the
first.

**A revolve's axis is a row of its Properties**: the line in the same
words, **Re-pick…**, which is the same pick, and **Flip**, which negates
the angle as it stands when it is pressed, one just typed included. An
axis moved off the profile's x or y axis has its slides and
its spin as rows under it.

**Screw…**, beside a selected profile or path, makes a spring, a threaded
rod or a twisted bar of it. It asks for the line that the section climbs
about, as Revolve… asks for the line that it turns about, and makes the
screw on the click. What the click makes follows the section:

- **A profile is a spring's wire**, drawn beside its axis. It starts at 3
  turns, with a climb of at least half as much again as the wire is high,
  so the turns stand apart. The keyboard is in the climb.
- **A path is one turn of a rod's outline**, drawn up its axis. The
  outline says its own climb, which is where it ends less where it starts
  along the line, and the climb is written from those two as they are
  written. So a rod whose outline ends at a thread's pitch follows that
  pitch. An outline that ends by a length or an angle writes no such
  place. Then, and where both ends are numbers, the climb is a number and
  the hover says that it will not follow. It starts at ten climbs long, and the keyboard is in the
  length.
- **Twist in place**, a button of the panel, twists a profile about the
  middle of its own plane, square to it. It starts at one turn over five
  times the profile's longer side.

The hover over a line says those numbers before the click, or why the
line is no axis: it is a side of the section, the section touches or
crosses it, or an outline does not close onto its next turn along it.
That verdict is the kernel's, asked without building
(`sweep::screw_admits`), and it is asked in one place
(`axispick::admits`) for each line, for **New axis line**, which stands
three widths clear, and for **Twist in place**, so neither button makes a
screw that is known to refuse. A section that no screw is built of, such
as two regions or an ellipse, is told so by the prompt.

**Turns that meet are the built screw's own failure.** A spring's climb is
a row to change, and as it starts its turns stand apart. An outline's is
fixed by its ends, so one that meets itself or its next turn can fail
after the click, and the outline is what to change. The hover says so. *Not
yet*: a round wire about its x axis mostly fails too, where its two halves
meet
([row](../../work/newverbs/a-round-wire-about-its-x-axis-is-refused-at-its-seams.md)).

**The view is drawn back as the pick of an axis opens**, a revolve's or a
screw's, where a line on offer is outside it. A pick that ends with nothing
made, by Cancel or Escape, gives the view back as it was, unless it has been
moved meanwhile.

**A screw's axis is a row of its Properties as a revolve's is**, with
**Re-pick…**, and **Flip**, which negates the climb and so makes the screw
of the other hand. A re-pick keeps the climb, and the hover says where that
is too short for the line, or is not how far an outline rises along it. A twisted bar's axis is two rows, the point that it
passes through, so it has Flip alone. *Not yet*: a screw written by its
turns cannot be rewritten by its length, nor the other way
([row](../../work/newverbs/a-made-screw-cannot-switch-between-turns-and-length.md)).

**An instance wears `↻`** where its part's file holds another version
than the one that it pins. **Accept updated version** moves every
instance of that part, as one undo step. Until then the pinned version
is drawn. **The toolbar says so too, once for a part and with the
accept beside it**, since a node may be off the picture or in a graph
nobody has open: the part's file, how many copies, and what is so. It
stands ahead of the reads, so the accept is in view whatever else the
row says, and while the pointer rests on the row its coming or going
moves nothing there.
It says a part drawn from its kept version whose own file is gone or
does not open in the same place, naming a copy where no file is left to
name. Neither is an error: what is drawn is what the document pins. It
says the parts this document adds, and not the parts of those, which
are for their own documents to accept. The folder is read again on open, save, **Add part…**,
**Rescan**, **Re-evaluate**, an insert and an accept, and wherever an
evaluation finds a file that disagrees.

**Unsaved work is not lost without asking.** Whatever takes the document
away (**Open…**, **New…**, the part chooser's **Open**, **Reopen** after
a refused save, and closing the window or a browser's tab) goes ahead
where nothing would be lost. Where something would, it asks first, in a
window that names each loss. Cancel, Escape and the × leave everything as
it was. A file that does not open is refused with no question.

- **On the desktop a change counts as kept only if opening the file now
  would bring it back**, by Undo or Redo alone. So the disk is looked at
  each time, since another window can have written there. What cannot be
  read keeps nothing.
- **Yes asks again** where something has come to be lost that the
  question did not name.
- **The question says how to keep the changes** only by a control that
  works now.
- Text typed into any field counts. Not counted: an undo that was not
  redone, the picks of a tool that has made nothing, and how things are
  displayed.
- A browser words the question about its tab itself, and asks it only
  once someone has clicked or typed in the page. *Not yet*: Quit from
  the macOS menu is believed to close without asking
  (`work/ux/quit-on-a-mac-may-close-the-window-without-asking.md`).

## Troubleshooting

**Open… and Save As… need a file chooser.** On Linux that is the XDG
desktop portal, or `zenity`. WSL has neither: `apt install zenity`. With
none found, the buttons are disabled and say so. The check cannot see
everything. A session bus with no working portal makes a dialog return
at once, as a cancel does. So if a dialog never shows, install `zenity`.

**Where a dialog opens**: in the document's folder; else the last one
that a dialog used; else where the viewer was started. `zenity` always
opens at the last of these, and the portal 1.6 shows "Recent" for Open….

**A dialog whose letters are all boxes with small digits** has a font
that Pango cannot use. If `fc-match sans` names a `.pfb` file, the
DejaVu fonts are missing, although `dpkg` may say that they are
installed:

```sh
sudo apt install --reinstall fonts-dejavu-core && fc-cache -f
```

A stale cache does the same: `rm -rf ~/.cache/fontconfig && fc-cache
-f`. The viewer's own text is not affected.

**The window does not resize sideways under WSLg.** WSLg breaks this for
Wayland windows, so under WSL the viewer picks X11 by itself. By hand it
is:

```sh
WAYLAND_DISPLAY= cargo run -p viewer --features app
```

## Driving it by label (scripted)

`viewer::app::drive::Driver` is the whole app with no window and no
graphics device. It clicks, types and drags as a person does, finds a
control by its label, and reads the screen back as text. It can also
paint a picture, on a device that the caller gives it. The `drive`
example runs it from a script:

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

The commands are in the example's header. Two things differ from the
window: there is no file dialog, so `open` and `save` do what the
buttons end in; and it has a preferences file of its own. It is behind
the `test-support` feature, which the shipped binary does not have.

## Driving it with no display (headless)

The whole app runs on a virtual X server with a software Vulkan driver.
Tests of interaction belong in `tests/`. What only this can do is **show
what the app really draws** and **run two builds in one environment**.

```sh
apt-get install -y libxkbcommon-x11-0 mesa-vulkan-drivers libegl1 \
                   libgl1-mesa-dri zenity xdotool imagemagick xvfb

Xvfb :99 -screen 0 1400x900x24 &
export DISPLAY=:99
cargo run --release -p viewer --features app -- document.pncad
import -window root shot.png            # -crop WxH+X+Y +repage to trim
xdotool mousemove 95 11 click 1         # read coordinates off a screenshot
```

- **Build with `--release`.** A debug build takes minutes to tessellate,
  and looks as if it hangs.
- Without `libxkbcommon-x11-0` the app panics before it has a window.
  `mesa-vulkan-drivers` is the software driver. `WGPU_BACKEND=gl` does
  not work. The `libEGL warning: DRI3 error` lines mean nothing.
- **`pkill -f 'target/release/viewer'` kills your own shell**, whose
  command line has that text in it. Use `pkill -x viewer`.
- The file dialog is slow to open, so wait for its window and not for a
  time. `ctrl+l` and a path only goes to a folder: click the file's row,
  then OK. While it is open the app is frozen, as expected.
- If it seems to hang, look with `gdb -p <pid> -batch -ex "thread apply
  all bt"`. One reading of `top` at 0% shows nothing.

To time an interaction, hash the part of the screen that will change and
poll it, moving the pointer a little to force a repaint:

```sh
BASE=$(import -window root -crop 300x40+845+45 png:- | md5sum)
```

Drawing is on the CPU here. So times mean something for evaluation,
tessellation and the pick index, and nothing for the GPU. No check
depends on this. `demos/render-gui.sh` photographs the viewer this way,
and `render.yml` runs it on request.

## Running it in a browser

```sh
cargo install wasm-bindgen-cli --version "$(awk '/^name = "wasm-bindgen"$/ { getline; gsub(/[",]/, ""); print $3; exit }' Cargo.lock)"
rustup target add wasm32-unknown-unknown
local-scripts/serve-wasm.sh          # prints the URL to open on the phone
```

This is the single-threaded build. The pinned stable toolchain makes it
as it is. *Not yet*: a threaded one (GUI-5;
`work/offer/the-web-build-has-one-thread.md`).

**It is published once a day** from main to
<https://evgunter.github.io/cad/> (`.github/workflows/pages.yml`), once
`web/round-trip.mjs` has given a built page a document, saved it, and
compared the bytes. A pull request only type-checks the browser build,
so a change that breaks its link shows there first.

**What it lacks**, and why:

- **A folder.** So it has no parts of other documents, no undo history
  after a reload, and no saved view positions.
- **A layout for a phone.** Four panes do not fit 390 pixels
  (`work/chrome/the-viewer-has-no-layout-for-a-phone.md`).
- **The GPU's check of a pick.** It waits on the device, which a browser
  forbids. Picks are the ray's, so only the check is gone
  (`gpu::ID_PASS_ASKED`).
- **A second thread.** A rebuild freezes the tab until it is done.
- **WebGPU over plain http.** Browsers offer it only on a secure page,
  so a page served over your own network falls back to WebGL2. That
  needs `egui-wgpu`'s default features. The page's error box prints
  which it has.

**Files are handed over**, since there is no folder. Whether the page
does this is one value, `ViewerApp::page`.

- **Save** and **Save As…** download the document, byte for byte what a
  save writes. The undo history and the view's moves are not in it, and
  the button says so. A browser reports that it took the download, and
  not that you have the file. So the document then counts as *handed
  over*, and whatever would replace it asks you to look first.
- **Copy document** puts the same text on the clipboard, on a secure
  page only. It does not count as a save.
- **Open…** reads the file that you choose, by the loader that a file on
  disk goes through. One that is damaged is refused, and the open
  document stands. So does a file dropped on the page. Of two given one
  after the other the later opens, whichever is read first. A drop
  before the app has started is refused, and the page stays.

### What serving it exposes

`serve-wasm.sh` serves with **no password, to everyone on your
network**, while it runs. What it serves is the build, which has
assertion texts and source paths in it. So it is a copy of an unreleased
kernel: fine at home, and not in a café. Ctrl-C ends it.

**The WSL port forward that the script prints outlives the script.** A
`netsh portproxy` entry survives a reboot, and a firewall rule with no
profile opens the port on every network that the machine joins later.
The printed commands limit the rule to `Private`, and two more undo
them. Run those when you are done.

# Architecture

The decisions are the clauses G1–G7 and GQ1–GQ7 of
[`GUI-DESIGN.md`](GUI-DESIGN.md). This half says how the code meets
them. An argument about one module is in that module's header, and is
not repeated here. The viewer is the top of three layers (G1), and
`docs/DESIGN.md` binds all that is below it.

## Where in the code

A file may be under more than one decision.

| Decision | Modules |
|---|---|
| G1 layer 2: the document as a value, edits, evaluation, hit tests | `crates/editor-core` |
| G1 layer 3: values and operations | `src/camera.rs`, `src/g1.rs` (the preview and commit rules that both drags obey), `src/session.rs` (`DocSession::perform`) and `session::{select, refuse, op, author, delete, range, product}`, `src/history.rs` (undo as a tree), `src/input.rs`, `src/tools.rs` and one module for each tool |
| G3: hiding and free moves | `src/display.rs`, `src/layout.rs` (the saved positions) |
| G3: mates | `src/placement.rs`, `src/placement/pairs.rs`, `src/one_mate.rs`, `src/offer.rs` (an editor's draft over the document) |
| The graph, the panels, files, the workers, the scene | `src/graph.rs`, `src/graph_layout.rs`, `src/nodes.rs`, `src/props.rs`, `src/docio.rs`, `src/evalseam.rs` (every worker) with `src/generation.rs`, `src/scene.rs`, `src/world.rs` (which bodies are drawn), `src/lists.rs` (what an entry of a list of bodies shows, and how a list is rewritten), `src/group.rs` (which bodies are mated together) |
| Where a body stands, in words | `src/spaces.rs`, `src/pane/captions.rs` |
| Failures and what is said (G4, GQ2) | `src/frame.rs`, `src/recourse.rs`, `src/marks.rs`, `src/pane/status.rs` |
| Colour and preferences (G5) | `src/theme.rs`, `src/prefs.rs` |
| Picking (GQ7) | `src/pickindex.rs` (the index and its queries), `src/pickcache.rs` (when one is built), `src/marks.rs` (what a frame marks), `src/idpass.rs`, `crates/bvh` |
| The toolkit (GQ6) | `src/app.rs`, `src/pane/*`, `src/widgets.rs` and `src/gpu.rs`, behind the `app` feature; so are `src/forms.rs`, `src/drafts.rs` and `src/loss.rs`, which name no toolkit type, because only the panels use them |

## Module boundaries

**Every module is a VOCABULARY or a DRIVER, and its `use` block says
which.** This is a rule and not a map, since a map is out of date after
the next change.

- A **vocabulary** holds values, their wording, and pure functions over
  them. It names no driver type and no toolkit type: no `DocSession`, no
  `ViewerApp`, no `egui`. So it can be read and tested with no session
  and no window.
- A **driver** owns state that changes, and dispatches. There are two:
  `session` (`DocSession`, which performs a `SessionOp`) and `app`
  (`ViewerApp`, which runs the frame). A driver may name any vocabulary.
  No vocabulary may name a driver.

Each module declares its kind in its header, where whoever changes its
role will see it:

```rust
//! Module kind: **vocabulary** — …
//! Module kind: **driver** …
```

`scripts/gates/viewer-module-kinds.sh` holds a module to its
declaration. It reads its lists from the documents that decide them: the
drivers and the vocabularies from the tables below, and the crates that
a vocabulary may not name from `Cargo.toml`'s `app` feature. It reads
what a module *names*. It cannot see a module that keeps state and
dispatches with nothing forbidden in it, which a reviewer has to. A new
vocabulary needs only its header line, unless it belongs in one of the
two tables below.

### The drivers

This table is the roster, and not a summary of one. A driver is several
modules only because it is large: a piece of a driver is a driver. A new piece is a row here and its own header. A third *driver*
changes the rule above.

| Module | Is |
|---|---|
| `session` | the session driver: owns `DocSession`, dispatches `SessionOp` |
| `session::product` | every act that brings a body into the product or takes one out, and whether an act answers the fault that it is offered for |
| `app` | the app driver: owns `ViewerApp`, drives the frame |
| `app::drawn` | what is drawn, as one value: the index, the run it is of, and what that run's checks said |
| `app::drive` | the scripted driver: the whole app with no window, driven by label (behind `test-support`) |
| `app::drive::as_it_settles` | tests of what the window shows while a run goes on, one operation of it held back |
| `app::drive::as_it_settles::around_a_landing` | tests of the frames around a landing: an opening, a deletion, a cancel, a resting pointer |
| `app::drive::as_it_settles::pivot` | tests of a mate row given a body that is worked out again: the corners offered beside a pivot's face, and the way its two faces look |
| `app::drive::as_it_settles::place_by_place` | tests of what is drawn for each node, act after act, and of the tolerance and the plane that a part landing gives |
| `app::drive::as_it_settles::every_frame` | the test that holds every frame of drawn sequences of acts to what the picture owes |
| `app::drive::as_it_settles::graph_kept` | tests that the recipe graph kept between frames is the one that would be built then, over the app's threads and a folder of part files |
| `app::drive::as_it_settles::loft` | tests of the loft tool while one of its sections is worked out |
| `app::drive::as_it_settles::older_run` | tests of what a run of a drag that ends behind a newer one gives the picture |
| `app::drive::as_it_settles::which_run` | tests of which run a pick, a tool and a mark are read against |
| `app::drive::drag_rate` | a measurement, run by hand: the pictures that a drag draws, and how long the last one takes |
| `app::drive::climbs` | what a new screw starts at, over sections that a session holds (tests) |
| `app::drive::screws` | tests of a screw made, seen and re-picked through the window: a spring, a rod and a twisted bar |
| `app::dropped` | a file dropped on the window, which is **Open…** by another door |
| `app::keys` | the toolbar's controls by keyboard: the table of the keys, and their reader |
| `app::leave` | the one way in which anything takes the document away, and the question before it loses work |
| `app::page` | the file controls of a build that runs in a page |
| `pane` | the pane bodies' parent |
| `pane::create` | the create pane |
| `pane::graph` | the Recipe graph pane |
| `pane::hold` | what arrives or leaves in the property pane moves no row under the pointer |
| `pane::loft` | the loft tool's panel, its sections and struts in the picture, and a loft's match row |
| `pane::profile` | the profile editor |
| `pane::properties` | the property pane |
| `pane::status` | a node's status section: the one place where a failure is said in words |
| `pane::view` | the view pane |
| `pane::captions` | the captions under the bodies of a space that is not the world, and under a stand-in |
| `pane::viewport` | the viewport pane |
| `widgets` | the helpers over `egui::Ui` that the panes share |
| `widgets::arrival` | whether a button came to stand under a resting pointer |
| `widgets::escape` | every read of the Escape key |
| `widgets::tabbing` | where the keyboard goes on from a field that Enter or Escape left |
| `widgets::typing` | the one record of the text field with the keyboard: whether it was typed in, how far its own undo reaches, leaving it |
| `gpu` | the wgpu viewport renderer |

`session` is a driver and also the parent of the vocabularies below, so
`crate::session::SessionOp` in a vocabulary is the rule working.

### The session's vocabularies

| Module | Holds |
|---|---|
| `session::select` | what is selected or hovered, and whether it still denotes anything (`Selection`, `Standing`) |
| `session::refuse` | every refusal that a session door raises, with its words, its rank and what decides it (`Refusal`, `GestureFrameFault`) |
| `session::op` | `SessionOp`, `OpOutcome`, the gestures' names, `CancelDoor`, and who has the document as it stands (`Kept`) |
| `session::author` | what a create gesture asks for, and its lowering to nodes (`BooleanSpec`, `PatternRuleSpec`, `PartSelectSpec`) |
| `session::delete` | what a delete would take with it, in words (`DeleteAffordance`) |
| `session::range` | the reading of a `range?` run and its words |

### The app's vocabularies

| Module | Holds |
|---|---|
| `forms` | what the panels offer for authoring, and how a typed field behaves |
| `drafts` | what the forms hold before it lands, and its lowering to expressions, programs and operations |
| `spaces` | where a body stands, in words |
| `loss` | what would be lost if the document went away |
| `frame` | the rules of one frame, as values: what the chrome says, on which channel, and which news wins. A rule that reads the machine is `platform`'s, and one that remembers across frames is `idpass`'s |
| `recourse` | what a failure offers: the acts that its recourse names and this viewer can take, over every kind of failure |
| `platform` | what the environment offers, read once before the first frame. It is the one home of such reads (`scripts/gates/no-ambient-env.sh`) |
| `page` | the files that a web page hands over, as values |
| `idpass` | what the GPU's id pass was asked, about what, and what its answer is still worth when it comes |

### What a vocabulary reads, it is handed

**Where a vocabulary needs something of a session, the session makes a
value of it and hands it over**: `pickcache::IndexInputs`,
`parts::PartCensus`. The other way is to let a vocabulary read
`&DocSession` where it has to. A strict rule can be relaxed later. An
exception is hard to take back, since code comes to depend on it (Ev, PR
1883). **So take the strict rule first.**

An exception in the gate names its file, its needle and how many sites
it covers, so it ends when its reason does. There are none.

### The seam modules are a chain; the crate is not acyclic

The rule above says nothing about cycles between vocabularies. The
modules round the pick index's worker are a chain, each naming only
those before it:

    generation  ←  pickindex  ←  evalseam  ←  pickcache

- `generation` is the counter that says which request an answer is for,
  and the memos kept by it;
- `pickindex` is the index and every query over it;
- `evalseam` has every worker, so one file owns every thread in the
  crate;
- `pickcache` says when an index is asked for, and what a pick means
  while there is none.

`pickcache → pickindex → session → pickcache` is still a ring, and is
meant to be. The session makes `pickcache::IndexInputs` so that the
vocabulary need not name the driver, and the price is that the driver
names the vocabulary.

### A policy over an enum names every variant

**A decision over an enum is a `match` with an arm for every variant and
no `_`.** A pattern for some of them (`matches!(x, A | B)`, `_ =>`)
answers for the variants that nobody has written yet, and nothing fails
when the enum grows. With every variant named, whoever adds one gets a
compile error where its answer is due. Variants with one answer share an
arm, whose comment says why they get that answer.

It follows that a wildcard is right where a new variant's answer is
already known, or where there is no closed enum:

- *identity*: the question is whether it is this variant, so a new one
  is not;
- *a downcast*: the pattern takes out what only one variant holds;
- *the fallback of a guard* that compares values. Where its arms name
  variants, the fallback names them again;
- *what is not a closed enum*: tuples, slices, strings, `Option` and
  `Result` shapes, and the toolkit's own types.

**A decision that several places ask has one home, which they call**
(`session::refuse::admits`, `session::select::resolves`). A decision
over two enums names both, so growth in either is a compile error
(`ToolKind::commits`).

**The same goes for a value's fields.** Code whose claim is *all of it*
(clear everything, compare everything, word everything, dump everything)
takes the value apart by name with no `..`, so a new field does not
compile until someone decides about it. A field left out on purpose is
bound to `_`, with its reason. A `match` checks variants and not a
variant's fields, so a `..` there needs a reason too. An accessor in
such code would hide a new field, so it reads the fields. In a `Debug`
dump, a field that is only summarised renders as something that no value
of its type does (`Some(<Doc>)`), so that it cannot be taken for the
whole.

### Closed vocabularies are declared once

**A fixed set of choices and the list of them are one declaration**,
`src/vocab.rs`'s `vocabulary!`. A list written beside the enum would
fall behind it: a new variant would compile, and a button would be
missing. The order is the declaration's, so where a form needs an order
the enum is written in it.

**Does anything walk the list for its *words*?** If so, each word is
written in the declaration (*labelled*). If not, the word is a method
beside the enum (*bare*). Either way it is written once.

The macro takes only variants with no fields and no numbers, and rustfmt
does not reach inside it.

Two kinds of list stay hand-written, and neither is an enum's
membership:

- **A registry of struct constants** is a set of values, and has no
  variants to match.
- **A deliberately partial list** claims no completeness, and says why
  in its own doc.

A partial list that follows an enum is held by `partial_mirror!`: each
variant is offered, or absent *with its reason*, so a new one does not
compile until someone says which. A tool's list of seats is no such
mirror, since it says what that tool needs. **A list that claims to be
another crate's whole enum is held by something which that crate
declares**, its `ALL` or its count, and never by hand.

`scripts/gates/viewer-vocab-declared-once.sh` refuses any other
hand-written `const` or `static` list under `src/`. It does not see an
inline list, or `tests/`. It takes the kinds from the bullets above and
the lists from the table below, so a new kind is an edit here and there.
One row allows one list, and a row whose list is gone fails.

#### The lists that stay hand-written

| List | Module | Kind |
|---|---|---|
| `MATE_KINDS` | `placement` | A deliberately partial list |
| `SUBJECTS_WITH_AN_EXPIRY_ISSUER` | `frame` | A deliberately partial list |
| `Theme::ALL` | `theme` | A registry of struct constants |

## State, and what may be stale

### What the session knows because of the document is one value

`DocSession` holds a `Derived`: the selection, the hover, a drag's
preview, what the last run said (`LandedRun`) and what a `range?` run
proved. **Each is a statement about one document**, so opening another
replaces the whole of it by `Derived::none`. A new field does not
compile until its empty value is written there.

`LandedRun` is the same rule for one run: the evaluation, the document
that it answers, and all that was gathered from the pair. As one value
they cannot come from two runs. What is answered later settles into it
by its generation, and an answer for a run since replaced is dropped. It
keeps the gathered body, so that the display fit need not gather it
again.

**The picture lands when it is worked out, and its checks follow it.** A
picture reads the evaluation and nothing of the checks, so a run lands
and is drawn, and its product is gathered and checked at rest by a worker
of its own (`evalseam::CheckService`), beside the run that comes next.
The next landing stops that job. While landings come faster than their
checks, as in a drag beside an overlap, no checks are finished, and the
last landing's are. Until they are in, the report reads every check
pending, as it reads the coincidence door that follows them, and a reader
of the product says nothing of it (`DocSession::checking`) or, where it
cannot do without, gathers for itself.

**A run lands as far as it has got, once a frame, until it is whole**
(`DocSession::show_part_way`). `LandedRun` then holds the results that
are in, and why each other node has none (`LandedRun::owed`: it is
running, it is next, it waits for another, or the run was stopped).
`session::Reach` is the one account of how far it is: whole, on its way,
stopped, or replaced by a later run, in part or whole. What is owed of it,
whether anything checks or certifies it, and whether the opening δ is
settled by it, are each a match on that. Nothing checks a stopped run, and
the Checks window says why. Each
such landing has a mark of its own (`generation::Landed`, the run and
which of its landings), and what is kept by the run is kept by that.

- **A reader names the nodes that it reads** (`DocSession::run_for`), and
  is told which of them it waits for (`nodes::Waits`), so its words can
  name it. A reader of every node asks `whole_run`; one that asks each
  node by itself, `run_so_far`. The product, the checks and the prune of
  the display state read every node, so they come with the last landing.
- **A pick is read in the last run that has its node's result**
  (`LandedRun::had`), whole or not, which is the one it was made in: a
  body from before takes no pick.
- **An owed node's place shows the last body it finished**
  (`PickIndex::held`), beside the index's parts and never one of them.
  Drawing, the ray, zoom to fit and the captions know of it, and nothing
  else can be handed it. `app::drawn` counts how long each has been out
  of date, from when the document was changed after it, and marks it
  after a glance (`app::drawn::GLANCE`). A body that is up to date again
  loses its mark, though runs of a drag still replace each other.
- **A node that is owed is not one that failed**, whether or not it ever
  had a body (`world::RunStanding::awaits`). With none to hold, what it
  reads is drawn as it stood and unmarked, for a glance; then it is marked
  and said as what waits, in a held body's look and words
  (`PickIndex::waiting`). It is never a stand-in, which is what is drawn
  for a node that nothing works out. No tool takes it, by a click or as
  what the tool opens on, until the picture has the node's own body
  (`PickIndex::in_place_of_one_awaited`).
- **What a run finished is shown even when a later one has replaced it**
  (`Landing::Overtaken`), until the later one has something: the
  operation that an edit finds running ends anyway, and in a drag of a
  body slower than its steps there is no other. One of a document that
  the person went back from (`DocSession::forward_from`) is not shown.
- **A held body is the newest that any run finished**, whichever run that
  was. A run that ends behind the landed one does not land, since what acts
  and what is picked reads the landed run and may not go back. Its results
  go to the nodes that the landed run still owes (`DocSession::fill_in`),
  each where nothing newer is there, and so do those of a landing that was
  replaced before it was drawn. The index tessellates them after all that
  the landed run has of its own (`LastDrawn::tessellated`), and the budget
  prices them with it.
- **Nothing is tessellated at a δ that the budget does not hold for.**
  Each body is priced before it is meshed for the first time, together
  with those drawn. While a document opens δ only gets coarser, and the
  whole run is priced from the δ that was asked for, as if it had landed
  in one. Where an edit lands before that price is in, the run after it is
  priced. A held body is meshed already and is not priced, so the picture
  may hold one budget's worth of them beside another's of new ones, until
  the new ones replace them.
- **An answer stands while nothing that it reads has changed**, in a part
  landing as in a whole one: a requirement keeps its own by its content key
  (`session::KeptAnswer`), and only one whose reads are owed waits.
- **A document that opens part by part opens at one view**, that of all of
  it, whatever came in first: it is fitted again where a part comes in
  outside the view and once all of it has been drawn, unless the person
  moves the view (`app::OpeningView`), and never after that.
- In the browser the evaluator answers whole, so a run there has one
  landing.

**A worker takes the newest request the moment it is free**
(`evalseam`'s `Coalescing`). The window puts requests and never starts
one, so a move that comes while a run is busy costs that run and none
after it. The evaluator is the exception: it starts the newest request
at once, beside a run that it gave up, and the two share what they work
out (`crates/editor-core/README.md`, "Results that outlive a run").

**A drag's runs come to their end while it goes on**
(`evalseam::ThreadEvaluator`). A run given up begins no further operation,
so where moves come faster than its first ones take, it never comes to the
last, which is mostly the one drawn. So where a preview replaces a preview,
the oldest run that has not ended goes on beside the newest, and only those
between them are given up. It is given up when the newest ends. Any other
request gives up every run before it: none is carried on for an edit, though
what one has finished by then, or finishes in the step it is in, still
stands in for what the edit's own run owes.
The older run may not delay the newer one. *Not yet:* the two share the
cores, so on a machine with few the last move's picture comes later for it
(`work/ux/a-drags-older-run-takes-cores-from-the-newest.md`).

A frame takes the newest run's state first and then what an earlier run
finished, beside it (`EvalSeen::older`). So the landed run is the
document's own wherever that has a state, and it says itself which nodes are
still owed: a body that is right is not marked, though a replaced run brought
it.

**A landing costs the window's thread what it changed.** The replaced run
and index are freed on a thread of their own (`evalseam::Retired`): each
holds something of every node, and a drag replaces one of each at every
landing. What the picture shows and hides is kept until the document, the
nodes that the run lacks, or the display state is another
(`DocSession::display_view`, `DocSession::toggles`), and the recipe graph
until another run lands, or another part of one, or the names of the part
files change, and, with nothing landed, until another document is shown
(`DocSession::recipe_graph_sharing`); what the graph wears of the checks and
of what is awaited is put on it in each frame.

**What is drawn is one value** (`app::drawn::Drawn`): the index that the
picture is made of, the run that it is of, and what that run's checks
said. The picture, its marks, the placement preview, the badges and the
words of the Checks window all read it, so they are of one run however
far the landed one is ahead. What acts and what is picked reads the
landed run, and only while that is the run drawn. It keeps one earlier
evaluation alive while its picture is up, and those whose index is still
being built, at most two.

- An index that a newer run overtakes is drawn where it is newer than the
  picture, so a drag whose runs land faster than their indexes are built
  draws at the pace of the index. It answers no pick: the cache holds an
  index only of the landed run.
- An undo, a redo or a gesture given up goes back to a document there
  was. An index of a run asked for before that is no step on the way
  (`DocSession::forward_from`), and is not drawn.
- What the checks said of the run before stands until the new run's are
  in: the badges, and the Checks window's rows, whose acts stand in their
  place and cannot be pressed, with a line that says they are of the
  picture before.
- The checks badge counts what the window lists, so the two are taken
  together, as soon as the checks are in. Where the coincidence door is
  still out by then, the badge says that more is pending only once that
  has taken long; it says so at once where nothing is found and it
  counted something before.
  An edit that no coincidence reads leaves every answer of the door
  standing (below), and the badge as it is.
- **A mark of work under way comes once the work has taken long**, a
  glance (`app::drawn::GLANCE`): the checks badge says "pending" from then
  on, and no sooner.

Three things are not in it, since each is about something else:

- `DisplayState` is cleared and not rebuilt, because its counter is what
  tells the chrome to redraw, and must not go back;
- an open drag. While a value drag or a free move is open, opening a
  document is refused, because a drag dissolved under the pointer is
  half an act. So there is never one to clear;
- the file and its folder.

### A coincidence is proved once

The coincidence door's answers are kept from landing to landing
(`DocSession::kept_proofs`, `editor_core::coincide::KeptProofs`), so an
edit proves again the coincidences that read what it changed and no
others. The check worker settles what is kept into the report as it makes
it, and asks the door only where something is left.

- **A kept answer is the answer the door would give now.** Each is kept
  with all that it was read off: the part of the document that the proof
  was handed, which is all it can read, as it was written; each part of
  an assembly as the document that was read; what the proof may spend;
  and each question that it asked of the whole document, with its answer.
  It is given again where every one of these is equal now, numbers by
  their bits, and none by a hash.
- **What this rests on is that the part handed over is enough.** One
  function says what brings what into it (`brings`, in `editor-core`'s
  `src/coincide/cut.rs`), and asks the evaluator what a node depends on
  rather than saying it again. A debug build compares, for every part cut
  out, what the evaluator says of each thing in it with what it says in
  the whole document. `editor-core`'s `tests/kept_proofs.rs` compares the
  proofs themselves, on the documents it makes. A fact that the evaluator
  finds by searching the document, and neither of the two asks about,
  would not be seen.
- What the findings call a node or a variable is no part of an answer. It
  is said from the document of now.
- An undo goes back to what was proved, so it asks nothing. What is kept
  is bounded by its size (`KEPT`): of each document held, its nodes and
  variables with what they read, and each answer with what it asked. Past
  that, the landings used longest ago go, and the last one's answers never
  do. All of it goes when another document is opened.
- A canceled proof is not kept. One that ran out of its budget is, for
  that budget.
- **The Checks window keeps one order**, whenever a finding comes in: the
  most severe first, then check by check, and a check's own in the order
  of the document. So while the door is out its kept findings stand in
  their places, and one proved later goes in among them, which moves those
  under it. *Not yet*: nothing holds a row under a resting pointer there,
  as the Properties pane does
  ([row](../../work/ux/a-finding-that-comes-in-moves-the-checks-window-under-the-pointer.md)).

### A frame costs what the document holds

The panes ask their questions again on every frame, so **a question of
one node is one the document answers without walking itself**: it keeps
the table (`editor-core`'s `src/kept.rs`), and no pane keeps one of its
own to be cleared. That holds for what a thing is called too:
`spaces::name_of` reads `Doc::space_index`, and `props::variable_label`
`Doc::first_reader`. `tests/frame_steps.rs` holds that a frame of a
document already drawn builds none of those tables and binds no
environment of the variables. It does not see a plain loop over the
nodes or the variables for each row.

### Work outstanding

The session answers two questions: is the picture older than the
document, and is the worker busy? **Together they are one fact
(`Outstanding`: current, evaluating, canceling, canceled, or out of its budget),
and a reader is handed that fact and never two `bool`s.** Canceling is a
run that was told to stop and has not ended: the operation that it is in
cannot be stopped, so the toolbar answers the press at once and offers no
second one. Two values of
one type that mean different things can be swapped with nothing to show
it. Names prevent that, here and wherever else (`platform`'s `Zenity`
and `SessionBus`).

**Each answer comes from whichever record knows it.** A worker knows
that it is busy. The code that asked knows whether the result is still
wanted.

- *Evaluation*: the worker's. The session's own record says something
  else, whether the picture is older. After a cancel, or a run that went
  over its budget, the picture is old and nothing is wanted of the
  worker, though a step that a cancelled run had begun may still be
  ending.
- *The pick index*: the cache's record, since the worker may still be
  finishing a build that nobody wants. The display fit's is read with
  it, because the index waits for the fit (`PickCache::index_seam`).
- *The display fit*: the worker's, which is the only one.

**A worker that crashed is a panic** (Ev, 2026-09-17), at the point
where it is noticed, naming the worker. Nothing in a document can cause
it, so it is a fault in the program and no refusal. An idle worker and a
dead one would otherwise look alike for ever. Shutdown is told apart by
its closed channel, and is quiet.

### A pick id is one index's word

The numbers in the drawn mesh are names in the id map of the index that
made it. Read through another index, one resolves to whatever that index
keeps under the same number. **And the index in hand is not always the
one on screen**: a rebuild may be refused, a display tolerance δ typed,
a part hidden. So each index and each picture has a `PictureKey`: the
landed run, the tessellation's δ, and which bodies are shown. It is
compared whole.

- **A read about the document**, as the button that picks all edges,
  takes the index and the session's evaluation.
- **A read about the picture**, an id or a mark, takes the index only if
  it drew this picture (`drawn_index`). Otherwise it is skipped, since a
  mark that cannot be drawn is nothing to say.
- **A pick asks the same, and refuses** (Ev, 2026-09-15),
  `NotIndexed::AnotherPicture`. Its answer would be right about the
  document, but about shapes that the screen does not show.
- **A question to the GPU is about one picture and one index**, and is
  dropped when either changes. Otherwise a late answer would be reported
  as the two pickers disagreeing.

**An index covers the bodies that it drew.** A body that cannot be built
is kept with its reason and gets no ids, so a failure takes away its own
picture and no other. The toolbar names it only where no failed node
stands for it already.

### Zoom to fit frames what is drawn

Every fit frames the box round what the viewport gives the GPU: the
drawn bodies, the committed outlines and the previews' loops
(`drawn_extent`). A hidden part is not in it. **Nothing whose size
depends on the view is in it**, since the fit chooses the view. A
preview's construction circles are left out too, because one large
enough to fillet against would make the profile a speck. With nothing
drawn, or one point, it frames the origin or the point at a default
size. That is no error.

**A part just added shows whole.** Where the picture cuts it, the camera
draws straight back until it does not (`Camera::drawn_back_to_show`):
its target and its angle stay, so what was in the middle still is. Where
the part shows already the camera does not move. An undo or a redo that
brings one back moves nothing.

## What the chrome says

### Two axes: which channel, and what retires it

A *badge* is a read of held state that a person consults. A *message* on
the status line is the outcome of something that just happened.

**Ask what caused the sentence, and not what it is about** (Ev,
2026-09-06). If it would be there on a frame where nobody acted, it is a
badge. If an act caused it, it is a message. That a fact is held in
state is a strong sign, and does not decide it. `frame`'s header has the
hard cases.

**Each carries its `Subject`**: the stream of events whose next event
makes it the wrong answer, as the camera, the cursor, the document, the
picture or a drag's moves. The subject never decides the channel. A message is stored,
so the chrome retires it: on the next event of its subject, or, whole,
on the next act that the document accepts. A badge goes when what it
reads does.

**A lasting fact of the environment is held state, and so has no
message.** No sentence about it is right on a line that carries one
frame's news (Ev, 2026-09-09). Where it makes a control useless, the
control is disabled and gives the reason: no file chooser. Where the
control still does half its work, a badge beside it says which half is
lost: preferences that cannot be stored, beside the palette picker.
**The value that holds the fact words it**
(`platform::ChooserBackend::unusable`, `prefs::Unusable`), and nothing
composes its own. `app::ViewerApp::store` is this crate's
only `PrefsStore` value — three places read it, all in `app.rs`.

**The badges.** A `Badge` has its subject, a tone (`Advisory` or
`Actionable`), perhaps a detail for the hover, and what a click does.
Each is a function of the value that it reads, so its silence can be
tested. **The population is every
`frame` function returning a `Badge`, the most of them an `Option<Badge>`** — thirteen. The checks badge is
always there. It counts the requirements that are not met before the
findings, and is loud exactly while one is broken: the author asked for
something, and the part does not have it. No finding makes it loud,
since a finding remarks on a document that works.

**News is ranked.** A frame's news goes through `frame::frame_status`,
and nothing writes the line past it. A refusal comes first. Other news
in the same frame is dropped, except news that will never be said again.
A piece of news keeps its own words, and the chrome adds none. *Not
yet*: the complaints about the preferences file at startup are written
straight to the line, although they are held state and so want a badge
(`work/vseam/startup-notices-need-holding-to-badge.md`).

**A line can be taken apart again.** The mark between two pieces of news
(`NOTICE_SEPARATOR`) is taken out of every text that becomes one, so it
is always a boundary. The mark between the items of one piece's list
(`LIST_SEPARATOR`) is punctuation that a sentence may use, so there the
items' *type* is limited to sentences that do not.

**A sentence that names a node says it by a document.** Text about what
the picture shows speaks the document that the picture was drawn from.
Text about what is being written speaks the document that it acts on. So
a rename reaches a badge when its run lands. A refusal is worded once,
at the end of its batch, and every operation that changes a label also
clears the line, so no old label stays. A node that a document no longer
holds is said by the last label it had. A type that holds bare ids
cannot name its nodes, so whatever draws it does, from the document that
the ids belong to.

### A failure is one value

**A failure is worded once, by the kernel, and every surface draws that
value** (G4, G6). It has a headline, an account, a site, and what would
fix it, which `recourse` turns into offers.

- **The viewport** draws the headline at the site, in a *callout* that
  names the node. Callouts leave most of the picture free, and those
  left out are counted in one corner. Which are tried does not depend on
  the camera, and one that loses its point does not push another.
- **The Properties pane** says all of it, once, and is the only place
  that does: in the node's status section, or, for a refusal of a
  profile's steps, in the profile editor under it.
- **The graph's box** has a glyph in its tone, and no words. **The
  toolbar** names each failed node as a link.
- **An unfinished outline is no failure** ("A create gesture commits the
  node"). Its box has a quiet glyph of its own, the profile editor says
  what it still needs, the picture draws it as it draws any profile, and
  no callout and no toolbar link names it.
- **What is said of a profile's steps stands where the person writes
  them**, since the rows scroll and what stands over them can be out of
  sight. A refused step is said under its row, what a loop needs to close
  under that loop's rows, beside **Add step**, and what is wrong with the
  loops together under all of them. The status section over the editor
  names the state, with a link that brings those words into view ("failed
  at step 31 of loop 1"), and says the whole where the editor is not open.
- **A broken requirement is no failure, and is drawn where one is.**
  Its node evaluated, and its answer is that the part is not what was
  asked for. `nodes::Requirement` is that one value: broken, undecided,
  pending or holds, with what was asked and what was measured. The
  `checks:` badge counts it, the Checks window lists it, its box and its
  Properties say it, and while it is broken the picture has its callout.
  One asked of each member of a pattern stands where the worst of them
  does, and says how many do. One whose own inputs failed has no
  answer, and the failure says so.
- **An answer that is owed is not a change.** While a clearance is
  certified again, every surface goes on saying the last answer if
  nothing it was asked of has changed, and says pending if something has.
- **What was put away is an answer, not a sentence**: a broken
  requirement's callout stays away over a rename, and comes back when it
  breaks another way, or again after it has held.
- **A callout is under every window and menu**, and over the panes.
- **Whatever a failure only reached is quiet** and points at the cause.
  A pick whose node failed is kept, and is good again when the node is.

**Following a link is not a pick.** It selects, and does not feed an
open tool (`SessionOp::Follow`, `SessionOp::Select`).
`scripts/gates/viewer-rosters.sh` holds each site that reads a failure
and each that picks.

### `Refusal`'s delegation discipline

Who owns the failure decides the arm.

- **A delegating arm** holds a failure that a layer below already owns
  and words. This layer adds only its rank.
- **A flat arm** is a fact that exists only here: no gesture is open,
  the seat wanted another kind of node.

**A flat arm never repeats what a door refuses.** Checking first what
`apply` refuses would be one rule in two spellings. Looking something up
is not that: a gesture needs its variable's dimension whether or not an
edit follows, so a lookup that fails has its own arm.

**A control that cannot be used says what a click would have answered.**
Where an operation would refuse, the control reads that refusal and does
not compose one. Where no operation can be formed yet, it says what is
missing. Where the chrome declines what the operation would accept, that
is a policy of the chrome, and is said as one.

### Nothing moves under the pointer

**What arrives, leaves or changes height in the Properties pane moves no
row under the pointer**, and a second click on the same spot does not
press what has come to stand there. `pane::hold`'s header has the rule
for a new block. **A button that loses something and comes to stand under
a resting pointer waits**, faded, until the pointer has left it and come
back, however slow the second click is. So does one that a closing menu or
window uncovers under a pointer, resting or not. A press on it says why at
the pointer, at once (`widgets::losing`, `widgets::arrival`). The toolbar's height is one number, whatever it holds,
for the same reason.

**The keyboard stays with the button a person reached for, or with
none.** A button that takes itself away lets go of it, and one that
arrives, or comes to stand in another's place, does not get it: a change
of selection leaves it on no button of what is selected now. Two presses
hand it on, since what they hand it to is what the person does next:

- A press that settles what a tool's commit waited for, as taking its
  offer or choosing a split's half does: from the keyboard, it hands the
  keyboard to the commit.
- A button that makes a value to be typed hands it to that value's field
  (**Create variable**, **Add step**).

**A menu is used by keys as by a pointer.** `Tab` in it stops on its
entries only, and picking one closes it. *Not yet* in a menu inside a
menu, whose own background is a stop
(`work/ux/a-menu-in-a-menu-has-an-empty-tab-stop.md`).

**A field is another case: the keyboard goes on from it.** Enter on a
value field that Tab has just reached opens it, its text selected, and
the Enter that lands a value leaves the keyboard on nothing, where the
window's own keys are heard. Tab then goes on from that field, and
Shift+Tab back from it, until the pointer is pressed. `widgets::tabbing`
is the one place, for every text field in the window. **Which text field
has the keyboard, and whether a person has typed in it, is one record**
(`widgets::typing`), and each rule about a field between frames reads
it. Text, a paste, a cut, a deletion and an input method's commit are
typing. A Tab or an Enter is the last thing that its frame is handed, so
what was pressed after it goes where the keyboard then is, however slow
the frame. The size that a node is inserted at has the keyboard at once,
whether or not the node built (`Drafts::creation_landed`).

**Where a MESSAGE wraps** is a question about its region. So one home
answers it, `widgets::message` with `widgets::message_link` and
`widgets::message_toned`: at the region's width, down to a floor that
the widest number fits, and never inside a number. `app.rs`,
`app/leave.rs`, `pane/create.rs`, `pane/loft.rs`, `pane/profile.rs`,
`pane/properties.rs`, `pane/status.rs` and `pane/view.rs` call it, and a
test holds that list. A kernel sentence is drawn by `widgets::sentence`,
which makes each node in it a link. The toolbar does not wrap: controls
that do not fit fold into a menu, and below the floor it scrolls.

**What a press acts on is whole at any width**: a button, a choice, a
picker with its arrow, a link, a value's `…`. A row of them takes as
many lines as it needs (`widgets::row`), at the width that its pane has
(`widgets::column`), so a long row does not carry the ones under it out
of view. One place says what does not fit beside the last thing and
starts a line, by the width the thing would have on a line of any length
(`widgets::place`). A sentence that has no room beside its controls has
a line of its own (`widgets::led`), and so have a value's range state
and its `same value as`, under the row whose `…` they stand beside where
there is room: neither lies over a number, and the `…` moves for
neither. A value may be cut, and says itself whole on hover; a sentence
in a pane narrower than its floor may be scrolled to.
`tests/narrow_window.rs` walks every menu, every tool that one opens,
every node's form, and a value with its range read and with an offer,
and asks this of what egui would press there.

**The side panel** starts no narrower than a sentence's floor, up to half
the window (`side_share`), and follows the window until the user drags the
divider between it and the picture. A divider inside it is no part of
that.

### A button that answers a fault clears it

**It is drawn only where one press lands, clears that fault and raises no
other.** Where no single press does, there is no button, and the fault
says the steps in words. Today's means: the act is run on a scratch copy
of the document, that is evaluated, and the faults of the two are
compared, once for each landed document (`DocSession::clears`). The
press stages the act again before it is recorded.

- **No frame waits for a trial**, since it has a worker of its own. A
  browser has no threads, so there it runs in the frame. A control that
  has no answer yet is greyed, and says that it is being checked.
- **The press takes what its trial made, for as long as the act is offered.**
  Both run over the document's kept results (`crates/editor-core/README.md`,
  "Results that outlive a run"), so an act that was run is worked out once. The
  session holds on to what the trials used beside their answers: that of the
  acts offered on the landed state, however many, until another state lands
  (`DocSession::trying`; the parts of one run are one state), and that of a placement draft until the next draft
  is judged (`Stood`, `DocSession::relating`).
- **What is run is less than what is offered.** A trial runs what a finding or
  a fault offers to bring into the product or the world, a variable's value, a
  copy's own space and a path's bend. "Add" in Properties is only checked, so its
  press is served where a finding offered the same act on that landing. An act
  that no control tries, such as a combine or taking a body out of the
  product, is worked out at the press.
- **A press that is judged on the window's thread waits for no other act's
  trial.** A placement and a takeover are run on a scratch copy there, before
  they are recorded. Where a trial is making the very result that the press
  needs, the press waits for it, for no longer than making it would take.
- **The faults compared** are a node's own failure, the product's, and a
  body that nothing uses. An at-rest finding between bodies that the
  product did not hold together before is not among them.
- **Three acts are asked only whether they land**, because trying them
  out costs too much: an assertion that the kernel made for that very
  finding, the number that it gives for a count that fails, and a part's
  updated version. The last reads the part's file again at the press, so
  it is the one button that may still refuse.

## Gestures

### The G1 machine is held once

Two drags have G1's shape, preview and then one commit: a value drag,
over a slot or a variable, and a free move, over a shown space. Their
rules are one value, `g1::Slot`:

- a **begin** refuses while another drag is open, and only when none is
  does it check its target;
- a **preview** replaces the value, and does not add to it;
- a **commit** lands one value, and lands nothing if there was no
  preview.

The state in the slot is private, so no rule about it can be spelled
elsewhere. The two drags stay two types. They hold different values,
check them differently and do different things with them. Each keeps its
own words, since *finish the drag* and *no drag is open* are about
different things.

### Gesture safety is data

Which operations are refused while a drag is open is a table for each
drag, over every operation, checked once in `perform`.

- **A value drag refuses what moves the document**, since it previews
  against a snapshot of it, and a range proof, which would describe a
  picture that is about to change (`permitted_during_value_gesture`).
- **A free move refuses only what replaces the document**
  (`permitted_during_free_move`), since it can live with an edit: what
  the edit takes from under it is dropped and said.
- **Both tables permit a second begin**, and the slot refuses it. A
  refusal in the table too would be a second spelling of that rule.

### A driving operation names its own gesture

**A preview and a commit name the field that they drive, and are refused
if another gesture is open.** A panel sends a drag as three operations.
If a second field's begin is refused, its preview and commit still come,
and without the name they would put that field's number into the gesture
that is open.

**The name is of what is driven, and not a token of who drives it.** So
a gesture whose field went away can be finished by driving the same
field again. A token would refuse that. A free move's target is the node
that it was opened on. Its three boxes are one row, and so one gesture.

A cancel names nothing, since it exists for a drag whose field is gone.

### Every gesture has a cancel door

A drag ends when its field sees the release. **But a field can go away
under the pointer**, as when the preview breaks the selection, and then
nothing would end the drag, and every edit would be refused.

- **Each operation that cancels a gesture is a control in the toolbar**,
  drawn exactly while that gesture is open, at every window width. It is
  not beside the field, because it would vanish with it. A test holds
  the two sets equal.
- **While the pointer holds the drag, the exit is Escape.** The toolkit
  reports it as an ordinary release, so the key is read, or an abandoned
  drag would commit.

Other controls stay when they cannot be used, disabled, and say why.

### A create gesture commits the node

**A create gesture inserts the node, and the node's own editor takes it
from there** (Ev, 2026-11-01). So every kind of node has one place where
it is edited. No create form holds a value, and nothing is previewed
before it is inserted: its evaluation is its preview.

The gesture asks for two things:

- **which kind of node**, which is the button. A choice that decides the
  kind, or which nodes exist, is a button (union or subtract, fillet or
  chamfer). Any other is a row on the node.
- **what the node reads**: the selection, or the tool's picks.

What follows:

- **Values start at a default**, the smallest sensible one, worked out
  from what is read where it can be, and round in the working unit. A
  default exists only where people are likely to keep it (Ev,
  2026-12-10). One that refuses shows its refusal, as any value would.
  No node is "awaiting values".
- **The node is selected**, and undo takes back the press with its
  selection. But a selection that the program makes never drops
  unfinished work.
- **An edit lands as it is made**, one undo step each, and there is no
  Apply button. So an outline is in the document as far as it is
  written, whether or not it has closed: it is drawn as far as its steps
  go, it is saved, and it is there when its profile is selected again.
  One that only has not closed yet is *unfinished*, and is said quietly
  until something reads the profile, and then as that node's failure. A
  step that cannot follow the one before it is a failure, said at that
  step. A row with no verb yet has nothing to write, and is the
  editor's: an undo takes it back while adding it was the last change,
  and steps the history otherwise. It then stays, unless what is undone
  is the step that it stands beside.
- **A change to a placement that the document's door refuses** is held as
  a draft with its reason, and is committed whole with the first later
  change that makes it pass. Undo takes back a held change first
  (`src/offer.rs`).
- **No label is proposed.** The node is "Kind N" until someone renames
  it. An added part already has a name, its file's, and is called by it:
  `pin 1`.
- **A button waits for its picks**, disabled, and names the one that is
  missing.

What each tool asks for, takes and writes is in its own module:
`onface.rs`, `blend.rs`, `shelltool.rs` and `drafttool.rs` (both over
`facelist.rs`), `combine.rs` (split, mirror, pattern, loft, sweep,
assertion, whose claims about a mould are in `mouldtool.rs`),
`placement.rs`, and for tubes and datums `pane::create`. These
choices are not to be read off the rule above:

- **An assertion** is inserted as *at least*, unless the finding that
  opened the tool asks for *at most*. The bound's shape is a row on the
  node, since it decides neither the kind of node nor which nodes exist.
  Its bound opens at contact, `0` (a count of solids at `1`), with the
  keyboard in its field: what it must be is the person's to say, and a
  value measured off the part would be a requirement that nobody typed.
  A gap or a distance is offered on two faces as the measure itself would
  answer (`DocSession::pair_reads`): greyed in its own words where it
  would refuse them, and waited for, not greyed, while the picture is
  behind on a pick. A gap that is negative because the two faces look
  away from each other says so, and that a distance says how far apart
  they are, in the tool and beside the number.
- **A claim about a mould** (that a body releases, or a least draft) takes
  its pull first, off a flat face or a datum, and then the faces it is of.
  Which way the pull runs is not asked, since whether either claim is true
  does not depend on it. Whether a release is decided can
  (`work/demould/a-pull-is-refuted-one-way-and-undecided-the-other.md`).
  A release is of the whole body, so the pull's own face is enough, and a
  least draft of no face is withheld. The row says along what the pull is. A least draft opens at the angle that
  a draft does. While the row of one that failed is selected or under the
  pointer, the picture draws the undercut's line, or a cross where the short
  face leans the least (`marks::undercut`). On a body placed more than once
  the line is drawn on each copy, and the faces are lit on one. One that was
  not decided says so
  with the kernel's reason, and is counted apart from those that hold.
- **A draft** asks for no pull: it follows from the neutral plane, and is
  then a read of the node. **Flip** beside its angle leans the walls the
  other way, by negating the angle. The pull is re-picked by the same rule.
- **A loft says how its sections match before it is committed**
  (`loftmatch.rs`), since which points join is the author's to say and no
  property of the profiles
  (`crates/sweep/README.md`, "A loft's correspondence is written on the
  loft"). The tool tries the loft on a scratch document while it is open.
  It is *In order* where that builds, else *Wrap* where that does, so a
  rectangle to a circle is a pick and a commit. Otherwise nothing is chosen,
  with the kernel's refusal of *In order* under the row. *Match points* takes a point on each
  section for each strut: a corner, or a round part of the way along a
  side. The sections are drawn where the loft will stand them, with the
  struts between them and a mark on each corner that no strut reaches. The
  struts of *Wrap* are read off the body that the trial built
  (`editor_core::eval::loft_struts`), since which points face the same way
  is the kernel's to say. So a wrapped loft that matches, and is refused for
  its heights, shows none. A refused loft may be committed only where its own values answer the
  refusal, the match having been read: where its sections stand, the
  degree, a seam that turns between them. The match's refusals withhold
  the commit, and so does every other one (a section that no loft takes, a
  profile that failed), told by its own account and not as a match that
  fails. The *match* row of a loft opens the same tool on
  that loft.
- **Each choice in a tool says on hover what a person would use it for**,
  in one sentence.
- **A hollow tube** has buttons of its own, since it is another kind of
  node. So do a ring and an elbow, since no edit changes one into the
  other.
- **A new profile's loops** come from templates: a circle, an
  ellipse and a rectangle are whole, and a path starts as one row with no verb. Such a
  row is the editor's alone, and never in the document. A path that is a
  node of its own starts with its start written, since where it starts is
  nobody's choice to make.
- **A datum** is a frame whichever button made it, and is drawn and
  picked at one size on the screen. It is placed as a copy is, in the
  placement editor, which its Properties opens too.
- **A picked body says which body, and never what the operation will do
  with it.** A family is read whole wherever a seat takes every member,
  until someone picks one. A body picked twice is let through, since `A
  ∪ A` is `A`.

### The seated tools whose values have a home

A pattern inserts four copies along the target's `x`, spaced to clear
the body, or round its `z` by quarter turns. Its spacing is a value of
its placement, and its count is a row of the variables list. **An index
is always given a name**, since a formula that is typed into a row can
only read what has one. A claim about a distance starts at `0`, which is
contact. A claim about how many solids there are starts at one.

### One open tool, not one optional value per tool

`Tools` holds one `Option<OpenTool>`, an enum with each tool's state. So
two open tools cannot be written down, and the rules for picks, for
survival, for the cursor and for closing are each a `match` that the
compiler completes.

**What an open tool holds is let go of in one place** (`Tools::put`),
and said, however the tool closes. A commit loses nothing, and so does
not go through it. A control that would lose something says so
beforehand on its hover.

### The re-pick tool writes a live node's operand slot

What a node reads is changed by the re-pick tool, from the row of that
read. A boolean's members and a placement's seats are not its to change:
a placement has its own editor. At a profile it is called **Draw on**.
It holds its pick as the tool that made the node did, and commits one
edit.

**It opens on what the slot reads now**, held as if each part had been
picked there, so a person changes the picks and does not make them all
again. The picture lights what is held, as the inserting tool does. In a
set, there as in the tool that made it, a second click on an entity lets
it go and selects the one body it is on in its place, a pattern's member
or a split's half among them, so that it is lit no longer than it is
hovered. A set has the inserting tool's own controls, a blend's `Select
all edges` among them (`Tools::edges`); where the slot reads one thing,
another pick takes its place. While what is held is what the slot reads
there is nothing to commit, and closing loses nothing. What the slot
reads is asked of the document each time: an Undo that changes it under
the open tool changes what is held too, unless the person has changed
the picks, which then stay. It opens with nothing held where no pick
writes what is read: a selection of every member of a family, or a pose
that was moved off its face. **After the commit the changed node is
selected**, since that is what the person is at, and not the last thing
picked for it.

**While it is open, the picture stands before its node.** A fillet takes
over the body that it reads. So at the document's end every face that
can be clicked is the node's own result, and picking one would make a
cycle. A datum picked for a plane is tried against the door at once, and
one that the door refuses (it reads the node, or is in another space) is
declined there.

### The boolean tool takes a list of picks

Union and intersect take a list of members. Subtract takes the body
kept, and then any number of bodies to remove. The two roles are
separate, so a subtraction with no body kept cannot be written. The
operation is part of the tool, since it decides what a pick does, and
changing it seats the same picks again in order.

With one body held whose profile was drawn on a face, the tool offers the
body that face is on, by name, as the other pick, where the picture draws
that body or what one feature made of it. It is seated first, so
that a subtraction keeps it. It is offered and never taken unasked: two
bodies are what the person made.

**A click on that body is the offer taken**, while the one pick held is
what the tool opened on: it is seated first under every operation, so
that a change of operation does not turn a cut round. While a
subtraction waits for that click, the line under the offer says who will
be kept. Once a person has picked, their order is what they said, and
every pick goes after the ones before it. The order decides more than a
subtraction: a union or an intersection stands in its first member's
space, where that one can hold it, and a merged face keeps the first
member's frame.

A seat that takes one body, handed a family, refuses. Where that would
land, it offers **each member**, which writes the operation inside the
family's own binder.

**A click on one drawn member of a family reads that member as the body a
subtract keeps**, and every member at any other seat of the tool, which
takes them all at once. A row under the pick chooses one member, or every
one again. Neither depends on what shows the family or copies it.

## The picture

### The Recipe graph pane

G6 has the decision. **Where a box stands depends on the recipe's
structure alone**, so every box has one size, and a long name is cut and
never widens it. So a changed value moves nothing. The pane has the same
share of the side panel whatever the graph holds, until the user drags
its divider, so a node made moves nothing under it. It fits the graph
until the user moves it, and then leaves it alone. It never makes the
names too small to read by itself: a graph too large for that opens on
the last thing made, and **Fit** shows all of it. A selection made
elsewhere brings its box into view by the least pan, once it has a box
to bring: a node just made gets its when the document that holds it is
evaluated, and moving the strip by hand first calls that pan off. One
made here does not pan, and one made elsewhere waits while the pointer
is on the pane, so no box moves from under it.

An arrow is as long as the graph needs, and only the part of it on the
canvas is drawn. Its dashes are counted from its start, so they keep
their places on it as the canvas moves.

A box's status is a glyph, whose shape says which and whose tone says
how loud. Every box can be reached by keyboard and screen reader, with
its status as a word.

### What the picture shows

**Every body is shown except an intermediate one, and the View pane can
show or hide any body, and any profile's or datum's outline** (Ev,
2026-11-22). A body is intermediate while every operation that reads
it as a body has a value. A placement is one such operation, and its
copy is shown instead. Mates, selections, measures and assertions build
no body, so they hide none. This is worked out from the recipe and the
last run, and never stored. Shows and hides are display state on top.

- **A body that a failed node reads is a stand-in.** It is drawn and
  picked as itself, and marked, because a failed union drawn as its two
  parts would look like one that worked. The places that the failure
  names are marked on it, and one that is not drawn is said. A body that
  stands in only for nodes that a stopped run did not get to wears a held
  body's shade instead, since nothing failed.
- **What a broken requirement is about is marked in the same way**, and
  only while it is broken: the faces its answer names, and the faces,
  edges and vertices it was asked of. A whole body is not marked.
- **A failed profile stands in as the loops that it writes**, as far as
  they got.
- **A body is drawn where it was written**, in its own space, and every
  shown space stands at the identity. Only a *display frame* changes
  that, and there is one kind of it: the free move's. **Add part…**
  writes one too, so that two parts do not land on each other (Ev, PR
  6209).
- **Display frames are saved beside the document** (`src/layout.rs`),
  and never in it. Shows and hides are not saved.
- **A free move moves one picture**: a shown space, with every body and
  outline in it, or a profile that is in no space. The world cannot be
  moved, since that would be a second camera. An outline that is shown
  in two spaces cannot either, since one of its drawings would stay
  behind. Nothing is moved out of the session's box.
- **A body that the product does not reach is tinted.**

**A held edge looks held, whatever lies along it.** An outline that is
selected or hovered is marked under the marks of edges, and a held edge's
rails have the body's own colour, in shade, between them.

**What a relation reads is lit by role**: one mark for a plane, an axis
or a direction, and one for a point. Each looks the same on both bodies,
and the two differ in shape as well as in colour. **What the relation
takes is drawn too**, since no part of a body is an axis, and a lit wall
does not say what it gives. That drawing is solid for what a seat holds,
and dashed for what a click would give.

**The plane that a split, a mirror or a draft takes is drawn the same way,
across the body that it is taken for** and a little past it, wherever the
plane is, since the body is what it cuts or reflects. It is read as the commit
reads it, off the document that the picture is of, so it goes with the
body through a drag. A body that is drawn as its copies has it on each
of them. It is not drawn where a face has no plane, or where the plane
is in another space than the body. It is drawn about a pattern, though
the commit refuses one, since it shows where the plane lies.

**An arrowhead stands at the tip of a normal, as at the end of an axis**:
the two sides of a plane are named by the way that it points. A draft's
points along its pull, which from a face of the drafted body runs into the
body, so a person sees which way the walls will close in before the
commit. It is drawn again while the draft's pull or neutral plane is
re-picked.

**A profile is drawn on the frame that it is drawn on**, its edit
preview too. The axis of a revolve or a screw is drawn while it or its
section is selected, and cannot be picked. While a line is picked for a
new one, no other axis is drawn among the lines on offer.

**The viewport carries its bearings.** The picture is fitted to what is
drawn, so a small part and a large one look alike. So a triad shows the
axes, and a bar shows a round length at the target's depth. No callout
is drawn over either, unless the window is so small that no callout
would be drawn at all: a failure is worth more than the scale.

**A space that is not the world is captioned where the picture can be
misread**: "in the space of Extrude 1, not in the world", under its
bodies. A body in a space of its own is drawn where it was written, so
without the words it looks as if it stands among the world's. A picture
of one body, or with all its bodies in the world, has no caption for a
space.

**A stand-in is captioned the same way**, whatever else is drawn:
"showing Extrude 1 in place of Fillet 1", with every node that has no
value and reads it. A body with both captions has its space's first and
the other under it.

- **A caption has one place, or is not drawn.** The place is clear of
  everything drawn, of what else is written there, callouts included,
  and of the other captions' places. It is under a body that it is
  about, and no body that it is not about reaches nearly as low there.
- **Only the camera and the picture move it**: no caption comes, goes or
  moves for another. It takes no pointer.
- **A stand-in is always said on the picture**, since a failed union
  drawn as its parts looks like one that worked. One whose caption is not
  drawn is said in a line in the corner, under the one that counts the
  failures. The line says what it has room for, counts the rest, and says
  them all on hover. Its place is fixed, and the callouts keep clear of it
  while the picture shows a stand-in, whether it is drawn or not. A
  viewport too low for it has none.
- **The Properties pane says it of the selected body**, whether the
  picture does or not, and of a node that a stand-in is drawn in place
  of, with a tool open too.

## Placing

### Where a body stands is said one way

Everything that names a space reads `spaces::Stands`. The Properties
pane says it under the selection's name: "in the world", "in its own
space, not in the world", or "in the space of Extrude 1, not in the
world, with Extrude 2". A pick is said of the copy that was picked.
Under it, each copy of the body has a line that says where it stands,
and links to it.

**A placement with no label is named by what it copies** (G4): "the copy
of Extrude 1", "copy 2 of Extrude 1", "the pattern of Extrude 1".

- The number is a position in the document's order, and no name:
  deleting a copy renumbers those after it. Copies with a label are
  counted too, so giving one a label renumbers no other. A label is there
  for a name that lasts.
- The document answers what a placement copies (`Doc::copy_index`), and
  the words are the viewer's, put on where it speaks a node over a
  document (`nodes::called`, `nodes::said_in`, `widgets::sentence`). *Not
  yet*: a sentence with no document at hand says the placement's kind
  (`work/ux/a-node-said-as-plain-text-still-spells-its-tag.md`).

**Two spaces that differ are said differently, and a space is said as
the graph says it**, in every line, list and fault of the viewer's own.
Today's means (`spaces::name_of`):

- **A space that a person named is said by that name**, as they typed it:
  its label, or, with none, its variable's name.
- **Any other is said by what stands in it**: a construction's by its
  construction ("the space of Extrude 1"), and one that an added part was
  given by the first body placed into it ("the space of copy 2 of pin").
  One that nothing is left in is "Space". Those that would read alike are
  numbered in the document's order, as copies are: "space 2 of pin",
  "Space 2".
- **A person's name that another space reads as is told further**, by
  what stands in the space: "bay, the space of copy 1 of pin". Capitals,
  and blanks at either end, tell nothing apart. The graph still says
  "bay", for a label and for a variable's name alike, because a node is
  named by its own name alone (GUI-DESIGN G4), and the body is there
  under the same name.

*Not yet*: a refusal of the kernel's names its spaces in the kernel's
words, and two with one label read alike there
(`work/ux/a-kernel-refusal-names-two-spaces-alike.md`). And labels that
themselves say "the space of ..." can still make two spaces read alike,
once both are told further
(`work/ux/two-spaces-told-further-can-be-made-to-read-alike.md`).

### The placement editor commits a placement's whole bundle

A copy is made by a placement, and its *bundle* is its mates and the
values of the freedoms that they leave. **Place** inserts a placement
where the body stands, with no mates and every value at zero, and opens
the editor on it. `src/placement.rs` has the editor's rules. The
decisions are:

- **A pick opens what it lands on**: a body picked as itself is placed;
  a copy opens its placement; a member of a pattern opens the pattern's.
  That first pick only chooses, and seats nothing. A split picked whole
  asks which half.
- **Picks are seated by body, and never by order.** One on the copy
  fills the mate's `on` side, and any other fills `to`. What moves with
  the copy can be no far side of its mates.
- **A mate row keeps what it was given**, and not what its kind made of
  it. So choosing a kind and choosing back changes nothing.
- **The value rows are derived**: exactly the freedoms that the live
  mates leave, read where the copy stands. A number that a person typed
  is kept while its freedom lasts. One whose freedom goes is said, and
  never dropped in silence: a change lands as it is made, so what it lets
  go of (each number that is not zero, variable, expression and offset) is
  said on the status line as it lands.
- **A turn that no mate fixes is the least turn**, so that a mate moves
  the copy no more than it must.
- **A new row with an empty seat is not part of the placement yet**, and
  stops nothing. But a pick that is wrong holds the draft until it is
  replaced or its row removed: one that the row's kind does not read, or
  two on one side that make no pose together. A row that was loaded and
  lost its pick holds the draft too, because leaving it out would delete
  the mate.
- **A flag is a flat face and a line in it, a pivot an axis and a point
  on it**, each picked on each part. The line is an edge of the face, or a
  second flat face, which is how "this side level with that side" is
  said: of two faces, the first is the one that rests. A further face
  starts the side again, since a line goes with its face, but where the
  line held is an edge of some other face, it takes that edge's place. A
  rim, a cone or a ring is a pivot by itself; otherwise it is a flat face
  and then one of its corners, and only those corners are offered. What is
  drawn is the pose that the two make, by the kernel's own read
  (`pncad::select::entity_pose_beside`): the line the way it runs, or the
  axis with its point. Two that make none are refused as they are picked.
- **Two faces picked to meet open opposed, whatever the kind.** The
  outward normals of a part's bottom and a plate's top are read opposite
  ways, so mated as read the part stands inside the plate, and no check
  refuses that. A plane and a flag open opposed. A pivot opens in the
  sense that sets its flat faces against each other: a face picked, or the
  one that a rim bounds, whichever way the rim's own axis runs. Where a
  side has no such face, as a cone has not, it opens as an axis does. *Not
  yet* by which side of a cone the material is on
  (`work/ux/a-cones-pivot-opens-by-its-axis-and-may-land-head-down.md`).
- **A row holds one sense**, wherever the bundle wrote its flips, so a
  seat picked again leaves the copy the way up it was. A pivot keeps how
  its sides' flat faces look at each other, since another rim's axis may
  run the other way. The sides are written as they were until something on
  them changes.
- **An offset runs out of the target's face**, or along a pivot's axis the
  way that its arrow points. It is offered only where the direction can be
  named: not on a flag that is itself a variable.
- **A new row opens in the sense that agrees with a mate before it**,
  whatever their kinds and whichever side was picked first. The mates
  that stay are asked in turn, then the landed ones being removed, and
  the first that fixes the row's direction answers; where none does, a row
  that joins a mate opens the way it stands (below), and any other in its
  kind's own sense. A sense that a person chose is never
  changed.
- **A second pair of picks makes the mate finer** (DESIGN
  `[placement.placement]`, `[variables.poses]`). A row that repeats an
  equation of a mate before it becomes a pair of that mate as it is
  completed, in one undo step, where the kernel has one mate that holds
  both: `finer_mate` decides that and the order, and the viewer keeps no
  table of kinds. A bracket's foot is rested on a plate, and then the
  bracket's side and the plate's side are picked: one mate, of two pairs.
  - **Each pair has a row.** A mate that says several pairs opens as a row
    for each, numbered `mate 1 pair 2`, however it was made and whoever
    wrote it (the kernel's `said_apart`). Each is picked again, turned,
    given an offset and removed by itself. Removing the last gives back the
    mate before it. A mate of no such form is one row, as it was. The line
    of a flag picked by its edges, and the point of a frame, have a `remove`
    of their own.
  - **A row is itself for as long as the editor is open.** Text that its
    offset refused, and a variable offered for it, stay with the pair that
    they were typed for as the pairs before it leave and as Undo brings them
    back, and go, said, when it goes.
  - **A mate that nothing in it changed is written back as it was read**, a
    pair picked again on the faces that it holds among them, so that writes
    no step. An edited one is made again of its pairs. A pair given another
    pick or sense is asked whether the one mate still holds it. An offset,
    or a removal beside it, asks nothing.
  - **A second pair of faces opens the way it stands**, once the copy is
    seated on the first: two that look at each other are set against each
    other, and any others are brought level, unless level would put one body
    inside the other. It would where the two faces, brought level, share
    area, since behind the plane that they then share there is material of
    both; the kernel is asked that of the two faces, holes and curved edges
    and all (`pncad::select::faces_share_area`). A block's side is brought
    level with the side of the plate that it rests on, which is all below
    it, and its back is set against the wall that stands beside it.
    Where no one mate says the likelier way, the other is taken if one does.
    The row shows which, and one press turns it.
    - It is asked where the copy stands along the line that the two pairs
      leave it: a block that rests clear of a wall is brought level with the
      wall's end. A copy that rests on nothing there, being drawn off the
      end of the face that its first pair reads, is asked about in the
      middle of that face. Of a floor in two pieces with a post between,
      that is the middle of the piece picked, so a block that stands off that
      piece and into the post is brought level, though it is not clear there.
    - An offset that sinks the first pair is taken out for the question.
  - **The first pair opens opposed, whatever it is**, since nothing says
    what it is for. So the order matters where the first pair is of two
    sides that look the same way: a rest and then the sides stands the block
    on the plate, level, and the sides and then the rest hang it beside the
    plate, upside down, unless the first is pressed `flush`
    (`work/msolve/sides-picked-before-the-rest-turn-the-copy-over.md`).
  - **A pair whose sense the mate does not read has none to choose.** A
    pivot holds its first pair, and of the second reads only where it
    crosses the first. A frame reads its third pair so. Once a pair before
    it leaves, such a pair is read the way round it stands, so no removal
    turns the copy.
  - **An offset is its pair's own, and its row shows it.** One of the whole
    mate is shown over its pairs, where the document has one. A face and an
    edge of its own make a flag, whose line is in its plane, so an offset of
    the face raises the edge with it.
  - **Where the parts' angles part after the mate was made**, the first
    pair is held and the row of the other says by how much it is off.
    The editor measures that for its words alone.
  - **What a change lets go of is said in the status line as it lands**: a
    number on a freedom that the mates now fix, a variable or an expression
    that sets nothing any more, one in a removed pair's offset among them,
    and the offset of a whole mate that no pair left runs along. A number
    that the copy goes on standing by, under another name too, is kept as it
    was typed. A face that a variable names is read itself in the flag that it
    makes with its edge, and the name is said to go.
- **Two mates that no one mate says are refused where they are written**,
  whether they agree or not, and the panel says which of these it is
  (`src/one_mate.rs`):
  - the second adds nothing, whose recourse is an assertion;
  - the second reads a face that the first already holds against another;
  - the two parts' own angles differ, by how much, or their distances do;
  - this tolerance cannot tell;
  - faces that run along a pivot's axis would set the turn that it leaves,
    which no one mate says: the `spin` is set by its number;
  - any other two, a corner on a corner beside a rest or an edge among them, each fix
    some of what the other does: other faces or edges are to be picked;
  - the two are a datum's, which are never made one, since its near side is
    a role of its own frame.

  Two that ask the copy to face opposite ways are said to, with the sense
  that would agree where one would, and one press takes it. Where one of the
  two says both, one press keeps it alone. A button is offered only where the
  draft then lands.
- **The next pick starts another pair, unless a mate was pressed to be
  picked again.** A click on a mate's name, its kind or its picks makes it
  the one that picks fill. Working the sense or the offset of a mate that
  holds all it reads does not: it is lit, and the next two picks are another
  pair.
- **A change that lands selects the placement**, as any commit selects
  what it wrote. A pick that a row takes answers the row and leaves the
  selection as it is; one that no row takes selects. Where nothing is
  selected when the editor closes, its copy is.
- **Its slides, spins and offsets are the field that every value has**: a
  click selects the text, a bare number is read in the unit shown, and
  text that is refused stays in its field with the reason under it,
  whatever the other fields take, until the field takes a value, Escape,
  or its row goes. Closing the editor over it says so. A drag is taken
  when it is let go. An offset of `0` is no offset.
- **A copy that would not stand is not written.** The draft is held,
  says why, and is not drawn. One that the door would take, and that
  only waits for the picture to catch up, is drawn where the door would
  stand it.

**A placement's target is its own property, and no mate changes it**
(Ev, 2026-11-01). It is the editor's first row. A mate whose `to` is in
another space holds the draft, and the ways to bring the two together
are offered beside it, each saying what it would strand. Its row says
why the draft is held, and no line under the rows says it again. A way
that was tried and refused is said with what refused it, once under the
last of the rows that read that space, and is advised nowhere. Changing the target keeps every number and every mate as
written, so changing it back restores the document. A mate that reads
the old space has to be picked again or removed first.

**A constraint is no node.** So the graph has no box for it, the
placement's row only counts them, and the Properties pane lists them.
Only a mate has a `remove`, since a freedom's value is always set. The
viewer's display state never enters a bundle.

**A placement reads its body through a source** (VARIABLES VR4). A body
that several sources read asks which. A source with no name asks for one
before a second copy shares it.

### Where a new body lands

**A new body lands unplaced** (Ev, 2026-10-31), where DESIGN
`[placement.spaces]` puts it, and no gesture writes a placement in the
world on someone's behalf. An inserted part gets a new space of its own.
It is drawn clear of the rest by a display frame, which is nobody's work:
when it goes, nothing is said, unless a person has moved the part since.

- **A feature takes the place of exactly the bodies it reads, in the
  lists that show them.** A list is a `⊔` or the product. The entry
  of a body that was read, or of a family that was read whole, gives way
  to the result, however the list spells it. A family of which one member
  was read stays, less that member, beside the result, and stays so when
  each of its members has been read in turn: it then shows nothing, and a
  member that a larger count adds is in the list. Every other entry stays
  as it was written, and no member that was not read is dropped. A family
  added to the product after a member of it was used joins less that
  member too, so the order of the two does not matter.
  - **Where the result goes.** It takes the place of one operand, in every
    list that shows that body, and the other operands' entries go, since
    their material is in the result or is only the tool. **Where a result
    stands does not turn on the order in which its operands were picked.**
    - A cut stands where the body cut stood, however the product shows it.
    - A union or an intersection stands in the place of an operand that the
      product lists itself, before one that it shows only through a copy, a
      cut or a piece, and before one that only a list outside the product
      shows. Where the product is empty, each body that nothing reads counts
      as shown.
    - Of several shown alike, one whose place can be written, by the rules
      below and in its space; then one that stands in every list that
      another does and in more; and otherwise the one made first in the
      document. Where none can be written, the press is refused for the one
      made first.
    - A list holds only bodies of its own space, so a result stands in the
      space of the body whose place it takes, and the others come there. Of
      two bodies that no list shows, that is the space of the one made
      first, if the other can go to it, and else the other's. A cut stands
      in the space of the body cut, if its tools can come there.
    - The product shows what its value holds, through a feature of a list as
      well; what an intersection shares, or a cut takes away again, it does
      not hold.
    - In a list that shapes a cut of the product, the result goes on cutting
      with all that it is made of. The press is refused where the cut is one
      of a body that the result is made of.

    So a press that takes a body out of the product shows the result in it,
    though not in each place that the body goes from: of two bodies in two
    placed lists, neither of which has both, one goes from its copy, and the
    result stands in the other.
  - **A list that shapes the product keeps its bodies**: one that a cut's
    tool or an operand of an intersection reads, at any depth, a piece of a
    copy included. The cut or the intersection would change where the body
    was. So a press that takes a body out of it with no result in its place
    is refused, and names the cut. A body that is only the tool of the press
    stays there, and goes on cutting. A cut that the product does not show
    stops nothing.
  - **A list that is itself an operand gives up the others that it shows**,
    and only where nothing else reads it. Where something does, the press
    is refused and names the reader, which would lose the body too.
  - **An operation on each member** puts each result in its own member's
    place, and brings in none that the list did not show, a member it
    leaves out among them. A list that shows none of the members it leaves
    alone, the tool's entry included. A split puts both halves of a member
    there. A mirror's images are bodies beside the family's, and take no
    place.
  - **A pattern of a family** brings into a list the copies of what that
    list held, and no others: of the whole family, all of them; of a member
    alone, that member's. A member that the list leaves out stays out with
    its copies, but where another body stands for it, a fillet of it say:
    then only the copy that would stand on that body does. A list says a
    member's copies as one row of the pattern, so a count changed later
    brings in or takes out the copies of what it holds, and of nothing else.
- **A feature on a copy is about that copy.** It takes over what read
  the copy, and leaves the other copies alone. The pane says so, with a
  button to the original body.
- **A feature on the body itself makes a new body**, and offers to point
  each source that copies the old one at it. The offer stands as long as
  it is true. Not pressing it is declining it. A source for which it
  would refuse is not offered.
- **A split takes over by `above ⊔ below`**, so its halves stand where
  the body stood. In a `⊔`'s own list each half is an entry, as each new
  body is, so no gesture writes a `⊔` inside a `⊔`.

**A relation between two spaces is written only by a press that names
it** (Ev, PRs 6269 and 6600). A tool writes no placement, and changes no
target, that its button does not say. So where a combine's operands are
in two spaces, its button says what it will place or move, and is
live only where that lands with nothing left broken and nothing drawn
moves. Otherwise it is greyed, and the panel says what is in the way.

**A tool of the Combine menu greys its commit where the press would be
refused, and says why under it**, as other controls that cannot be used
do. The press is tried on a scratch copy of the document at each pick. A
missing pick, a count not entered and a run not landed yet grey the
commit in the same way. *Not yet*: the other tools' commits are not tried
(`work/ux/a-tool-outside-the-combine-menu-offers-a-commit-the-door-refuses.md`).

**A delete splices.** Each reader of the deleted node is handed the body
that the node continued (a fillet's input), and a node that continued
nothing takes its readers with it (DM6,
`crates/editor-core/REFERENCES.md`). It is read off the recipe, so
adding a feature and deleting it leaves the document as it was. The
button says what goes and which names it strands.

### The product

**A press that adds or removes one body leaves the rest of the list as it
was written** (`src/lists.rs`).

**A body reaches the product through one door**, **Add to the product**,
and nothing joins unasked, a document's first body included. A copy in
the world is added. A copy elsewhere is moved into the world where
nothing there reads it, and it reads nothing there. Bodies that are
mated together are added together. Any other body is placed in the
world. A press that puts a body into the world says so on its button, in
the words of a combine's commit ("Place Extrude 1 into the world and add
to the product"), wherever the button is drawn. It names the bodies that
the press puts there and no other: a body that stands there already is
said to be added, and alone it has the short label.

**A member of a family goes in and out by itself.** A click on one member
in the picture is about that member. The control names it, says whether
the product has it, and takes out or adds that one and no other, also where
the product lists none of its family. Only a group brings more (below). The
family clicked in the graph is about all of it, and its control names the
family: taking it out takes every member, and adding it brings in each member
that no feature has and nothing else in the product stands for. So a member
that a deleted combine left outside is one press from being back. Where
that leaves nothing to add, the control says which members the product shows
nothing of, and what has those. It says to add that, or, where a body would
then be there twice, the member by itself. A member that is only cut away with
is in nothing. What the product shows is read from its own list and every group
that it has, and an add of a family puts no body there that one of them shows.
An add of a member that a feature still uses, or of a family that a feature
reads whole, says what it will stand beside. A copy of one member in the world is that member, and is
no copy of the family. A pattern of a family has each member of it once where
the member stands: a member that the product has that way is in already.

**An add of a family lists the family, and not its members one by one**, so
the product follows its count. Members that the list has by themselves go into
that one entry.

**A group comes in as its list has it.** Where the member asked for is one
that the list of a group leaves out, and the product does not have that group,
the member goes into the list and the whole group comes in. The button names
what comes. A list that shows one member and nothing else is that member, and
no group. An add of a member that the group in the product shows already is
held, and leaves each member of the family as the list has it.

**An add of one body of several changes nothing in the product but this**: the
body that is asked for comes, and each body that it was made of goes, from
whichever group of the product lists it. A pattern's copy that stands on one
of those is that body. Every other body stays as its list shows it, whatever
features have made of it since. A union takes the place of each of its bodies
that is listed, and of no other member of a family that it takes some of. Of
groups that stand apart, one gives a body up, and the button says that. Where
a listed body gives way and a split on the way from it left another half that
nothing else in the product holds, that half comes with the asked body, and
the button says so; what a cut removed never comes. A cut's tool stays, and so
does the body that an image or a pattern's copy is of. Only an add of a whole
feature, one with a single body too, or of a group that the product does not
have, brings what the listed bodies have become. The product's own list stays
as it was written. *Not yet*:

- An add of a whole feature is read through one group, so where a second one
  shows a member of it, that is there twice
  ([row](../../work/doors/an-add-of-a-whole-feature-over-two-groups-lists-a-body-twice.md)).
- An add of a feature that has one body moves the group's other bodies too
  ([row](../../work/doors/an-add-of-a-feature-with-one-body-sweeps-the-others-of-its-group.md)).

**A family that a person takes out a member at a time is out.** Its entry
goes with the last of them, whatever else the list shows, so a larger count
adds nothing to the product. While a feature still uses a member, the entry
stays, since the feature's result stands for that one in the list.

**Bodies mated together in one space enter another together, as one body
placed once.** Their mates already say how they stand against each
other, so taking them into the world adds only where the lot of them
stands. Today's means is one action: a `⊔` of them in their own space,
and one placement of it in the world. No mate, value or target of a
member is touched. The button names every member.

- **The mates propose the members once, and then the `⊔`'s own list is
  the group.** A body mated on later joins it by another press. A click
  on a member's piece in the picture offers to take it out.
- **Two bodies are mated together where a mate of one reads the other.**
  Two that are mated only to one datum are not.
- **A member is the body that it has become**: the filleted elbow, and
  not the elbow. A group holds each body once, so a press puts the new
  version in the place of the old one, and says which replaces which.
- **A press changes only the placements that its label names**, and takes
  only the body clicked and what is mated to it. Where a click does not
  say which of several is meant, and the choice changes the group, there
  is no button, and the words say what to click.

The cases are in `src/group.rs`.

**Whether a document is a part is said before it matters.** It can be
added as a part exactly when its product reads a body. So its own
toolbar always says what the product is, which is never a finding. In
the other document, the **Add part** chooser lists it greyed with the
reason, and adding it is refused before any node is made.

## Rustdoc posture: the host all-features pass is the link gate

**A lint that cannot tell a broken link from one into code that this
build does not have is the wrong lint for that build.** At the browser
target, and with default features, every link into code that is not
compiled there is unresolved by construction. So:

- **Links are checked in one place**: `scripts/doc-gate.sh` on the host
  with all features, once a day (`nightly.yml`). A pull request
  documents this crate with default features only, and that pass checks
  everything except links (`RUSTDOC_LINTS_INERT`). So a pull request can
  break a link here, and the nightly finds it.
- **Code outside `app` may link into it** (Ev, 2026-09-11), and a doc
  comment that names an item there *links* it, in every grammar of the
  sentence. The cost is accepted: without `app`, such a link reads as
  literal brackets.
- **An item that a path cannot name is named and not linked**: a private
  `const` or `fn` of another module. A private field or method can be
  linked, through its type.
- **An item that the host never builds** is documented for the browser
  alone, and nothing checks that. A link in its docs has to resolve
  there, so name what does not. The test is whether the host's docs have
  a page for it, and not its `cfg`. No browser pass is run, and the gap
  is accepted
  (`work/ciw/wasm-only-doc-comments-are-checked-by-nothing.md`).
