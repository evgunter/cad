//! Viewport input, mapped to camera operations.
//!
//! The toolkit's job is to say *what the pointer did*; this module's
//! job is to say *which operation that is*. Both halves are ordinary
//! values — [`ViewportEvent`] in, [`CameraOp`] out — so the whole
//! mapping is replayable in a headless test. The egui layer above
//! decides which toolkit values reach this vocabulary — for one, that
//! a modified wheel stays a wheel (`pane::viewport::configure_input`)
//! — and none of what an event means.
//!
//! # Screen conventions
//!
//! Pointer deltas arrive in **physical pixels, +x right and +y down**
//! — the convention egui (and every windowing toolkit here) uses.
//! Nothing else in this crate uses a y-down axis; the flip happens
//! once, here.
//!
//! # Which gesture does what
//!
//! That is **data**: [`InputMap::bindings`], a slice of [`Binding`]
//! rows, and [`InputMap::DEFAULT`] is where the starting table and the
//! reason for each of its rows are written. The mapper
//! ([`InputMap::map`], [`InputMap::pick`]) honours a gesture because a
//! row names it, and the controls guide the running viewer shows is
//! the same rows through [`Binding::gesture`] and [`Binding::action`].
//! Nothing in this page says which button or key a gesture is on.
//!
//! What each action does, whichever gesture carries it:
//!
//! - **Orbit**: dragging right spins the model right, i.e. the camera
//!   orbits left; dragging down tips the model's top toward the
//!   viewer, i.e. the camera rises.
//! - **Pan**: the model follows the cursor. A drag of `n` pixels
//!   moves the target by exactly the world distance `n` pixels
//!   subtend *at the target plane*, so the point under the cursor
//!   stays under the cursor.
//! - **Zoom**: a scroll notch is a fixed multiplicative step, so
//!   zooming is scale-invariant and reversible. A pinch is a ratio and
//!   is read as one: spreading the fingers by a factor brings the eye
//!   that factor closer, so the model's apparent size follows the
//!   fingers, with no rate between.
//! - **Tilt**: two fingers moving down tip the model's top toward the
//!   viewer, as a drag down does in an orbit.
//! - **Turn**: the model turns by the angle that the fingers twist
//!   by, the way they twist.
//!
//! # Two mappings over one event stream
//!
//! The same [`ViewportEvent`] stream feeds two independent readings,
//! and neither knows about the other: [`InputMap::map`] says which
//! **camera** operation an event is, and [`InputMap::pick`] says which
//! **cursor** action it is. An event is at most one of the two —
//! a drag moves the camera and picks nothing, a click picks and moves
//! nothing — but that is a property of the default bindings, not an
//! invariant either function enforces on the other.
//!
//! Module kind: **vocabulary** — it names no driver type and no
//! `app`-only crate (`crates/viewer/README.md`, Module boundaries).

use crate::camera::{Camera, CameraOp, Folded};

crate::vocab::vocabulary! {
    /// A pointer button, named rather than numbered.
    #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
    pub enum PointerButton {
        /// Left, on a right-handed mouse.
        Primary,
        /// Right, on a right-handed mouse.
        Secondary,
        /// The wheel button.
        Middle,
    }

    /// Every button a binding can name.
    pub const ALL;
}

/// What the pointer did inside the viewport.
///
/// This is the whole vocabulary the viewport consumes; a toolkit
/// binding produces these and nothing else.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ViewportEvent {
    /// A drag, in physical pixels (+x right, +y down).
    Drag {
        /// Which button is held.
        button: PointerButton,
        /// Whether a shift-style modifier is held ([`Held::shift`]).
        shift: bool,
        /// Whether an alt-style modifier is held ([`Held::alt`]).
        alt: bool,
        /// The motion since the previous event.
        delta_px: [f64; 2],
    },
    /// A wheel notch; positive scrolls "up", which zooms in.
    ///
    /// A wheel turned with ctrl or ⌘ held is one too, read at the same
    /// rate — not a [`ViewportEvent::Pinch`].
    Scroll {
        /// Notches (fractional on a trackpad).
        units: f64,
    },
    /// A pinch: the factor the fingers' spread changed by since the
    /// previous frame — above 1 spreading them (zoom in), below 1
    /// drawing them together.
    ///
    /// A ratio rather than [`ViewportEvent::Scroll`]'s notches, because
    /// that is what a pinch measures: converting it to notches only for
    /// [`InputMap::zoom_rate_per_notch`] to convert it back would put a
    /// rate where the gesture has none.
    Pinch {
        /// The magnification; exactly 1 is no pinch.
        factor: f64,
    },
    /// A drag of one finger, in physical pixels (+x right, +y down).
    TouchDrag {
        /// The motion since the previous event.
        delta_px: [f64; 2],
    },
    /// Two fingers moving up or down together.
    TouchTilt {
        /// How far down they moved since the previous event, in
        /// screen **points**: a finger's travel, which is the same on
        /// a screen of any pixel density.
        down: f64,
    },
    /// Two fingers twisting about each other.
    TouchTurn {
        /// The angle since the previous event, clockwise on the
        /// screen.
        radians: f64,
    },
    /// The pointer is inside the viewport at this position, with no
    /// button held. Physical pixels from the viewport's top-left
    /// corner, the same axes as [`ViewportEvent::Drag`]'s delta.
    Hover {
        /// Where the cursor is.
        pos_px: [f64; 2],
    },
    /// A button was pressed and released without dragging.
    Click {
        /// Which button.
        button: PointerButton,
        /// Where the cursor was.
        pos_px: [f64; 2],
    },
    /// The pointer left the viewport.
    ///
    /// Its own event rather than a `Hover` with no position: "the
    /// cursor is nowhere" is a state the hover highlight has to reach,
    /// and an `Option` inside `Hover` would make every consumer handle
    /// the absent case at the position it reads.
    Leave,
}

/// What a cursor event asks the viewport to pick.
///
/// The **cursor** half of the input mapping, beside [`CameraOp`]'s
/// navigation half: a value naming a query, with no ray and no scene
/// in it. Turning one into a selection needs a camera and an
/// evaluation, which is [`crate::pickindex::PickIndex`]'s job.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PickAction {
    /// Move the transient hover to whatever is under this cursor.
    Hover([f64; 2]),
    /// Make whatever is under this cursor the selection — and, on a
    /// miss, clear it.
    Select([f64; 2]),
    /// The cursor is gone; there is nothing to hover.
    ClearHover,
}

/// The viewport's size in physical pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ViewportSize {
    /// Width in physical pixels.
    pub width_px: f64,
    /// Height in physical pixels.
    pub height_px: f64,
}

impl ViewportSize {
    /// **The one home for the pixel→NDC conversion**, y-flip included.
    ///
    /// A cursor arrives in physical pixels from the pane's top-left
    /// corner with `+y` DOWN (this module's screen convention); the
    /// projection maps the frustum onto `x, y ∈ [−1, 1]` with `+y` UP.
    /// The flip is one subtraction and it was written independently in
    /// the camera's un-projection, in the id pass's query and twice in
    /// tests — four spellings of one convention, where a y-flip drift
    /// between any two is exactly the disagreement the id/ray
    /// comparison would misdiagnose as a GPU fault.
    ///
    /// `None` for a viewport with no area, which has no NDC at all.
    pub fn ndc_of(&self, cursor_px: [f64; 2]) -> Option<[f64; 2]> {
        if self.width_px > 0.0 && self.height_px > 0.0 {
            Some([
                2.0 * cursor_px[0] / self.width_px - 1.0,
                1.0 - 2.0 * cursor_px[1] / self.height_px,
            ])
        } else {
            None
        }
    }

    /// The inverse of [`ViewportSize::ndc_of`]: which cursor position
    /// names this NDC point. `None` for a viewport with no area.
    ///
    /// Here because a test that wants "the cursor over this world
    /// point" projects and then converts, and deriving that inverse at
    /// each call site is how the fourth spelling of the flip appeared.
    pub fn cursor_of(&self, ndc: [f64; 2]) -> Option<[f64; 2]> {
        if self.width_px > 0.0 && self.height_px > 0.0 {
            Some([
                (ndc[0] + 1.0) * 0.5 * self.width_px,
                (1.0 - ndc[1]) * 0.5 * self.height_px,
            ])
        } else {
            None
        }
    }

    /// The aspect ratio, or `None` when the viewport has no area —
    /// which happens for real, on the frame a pane is first laid out
    /// and whenever one is dragged shut.
    pub fn aspect(&self) -> Option<f64> {
        if self.width_px > 0.0 && self.height_px > 0.0 {
            Some(self.width_px / self.height_px)
        } else {
            None
        }
    }
}

impl PointerButton {
    /// The button as a person names it, on a right-handed mouse.
    pub fn name(self) -> &'static str {
        match self {
            Self::Primary => "left",
            Self::Secondary => "right",
            Self::Middle => "middle",
        }
    }
}

/// The modifier keys a drag binding requires.
///
/// The two [`ViewportEvent::Drag`] carries. A requirement, not an
/// exact state: a key this does not name is not asked about.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Held {
    /// The shift-style modifier must be down.
    pub shift: bool,
    /// The alt-style modifier must be down.
    pub alt: bool,
}

impl Held {
    /// No modifier required.
    pub const NONE: Self = Self {
        shift: false,
        alt: false,
    };
    /// Shift required.
    pub const SHIFT: Self = Self {
        shift: true,
        alt: false,
    };
    /// Alt required.
    pub const ALT: Self = Self {
        shift: false,
        alt: true,
    };

    /// Whether a drag with these keys down meets the requirement:
    /// every key named here is down, and no other key is asked about.
    pub fn met_by(self, shift: bool, alt: bool) -> bool {
        (!self.shift || shift) && (!self.alt || alt)
    }

    /// How many keys are required — a drag's most demanding matching
    /// row is the one it denotes.
    fn required(self) -> usize {
        usize::from(self.shift) + usize::from(self.alt)
    }
}

/// How a bound drag moves the camera.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Navigation {
    /// Turn the camera about its target ([`CameraOp::Orbit`]).
    Orbit,
    /// Slide the target in the view plane ([`CameraOp::Pan`]).
    Pan,
}

crate::vocab::vocabulary! {
    /// What a bound gesture does.
    #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
    pub enum Action {
        /// [`CameraOp::Orbit`].
        Orbit,
        /// [`CameraOp::Pan`].
        Pan,
        /// [`CameraOp::Orbit`], in pitch alone.
        Tilt,
        /// [`CameraOp::Orbit`], in yaw alone.
        Turn,
        /// [`CameraOp::Dolly`].
        Zoom,
        /// [`PickAction::Select`].
        Select,
        /// [`PickAction::Hover`].
        Highlight,
    }

    /// Every action a binding can have.
    pub const ALL;
}

impl Action {
    /// The action, as the controls guide names it.
    pub fn label(self) -> &'static str {
        match self {
            Self::Orbit => "orbit",
            Self::Pan => "pan",
            Self::Tilt => "tilt",
            Self::Turn => "turn",
            Self::Zoom => "zoom",
            Self::Select => "select what is under the pointer",
            Self::Highlight => "highlight what is under the pointer",
        }
    }
}

/// One row of the binding table: a gesture and what it does.
///
/// Each variant is a gesture together with the only kinds of action
/// that gesture can carry, so a row pairing a gesture with an action
/// of another kind — a scroll that orbits, a click that pans — cannot
/// be written. The type does not make rows distinct: of two rows for
/// one gesture, [`InputMap::bindings`]' rule honours one.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Binding {
    /// A drag of `button` with at least `held` down navigates.
    Drag {
        /// The button held.
        button: PointerButton,
        /// The modifiers required.
        held: Held,
        /// The camera motion.
        moves: Navigation,
    },
    /// The wheel zooms, at [`InputMap::zoom_rate_per_notch`].
    Scroll,
    /// A pinch zooms by its own ratio.
    Pinch,
    /// A drag of one finger pans.
    TouchDrag,
    /// Two fingers moving up or down together tilt the view.
    TouchTilt,
    /// Two fingers twisting turn the view.
    TouchTurn,
    /// A click of `button`, or a tap for the primary one, selects
    /// ([`PickAction::Select`]).
    Click {
        /// The button clicked.
        button: PointerButton,
    },
    /// The pointer over the viewport hovers ([`PickAction::Hover`]),
    /// and leaving it clears the hover ([`PickAction::ClearHover`]).
    Hover,
}

impl Binding {
    /// The gesture, as the controls guide names it.
    pub fn gesture(&self) -> String {
        match *self {
            Self::Drag { button, held, .. } => {
                let button = button.name();
                match (held.shift, held.alt) {
                    (false, false) => format!("{} drag", capitalized(button)),
                    (true, false) => format!("Shift + {button} drag"),
                    (false, true) => format!("Alt + {button} drag"),
                    (true, true) => format!("Shift + Alt + {button} drag"),
                }
            }
            Self::Scroll => "Scroll".to_owned(),
            Self::Pinch => "Pinch".to_owned(),
            Self::TouchDrag => "One finger dragged".to_owned(),
            Self::TouchTilt => "Two fingers moved up or down".to_owned(),
            Self::TouchTurn => "Two fingers twisted".to_owned(),
            Self::Click { button } => format!("{} click", capitalized(button.name())),
            Self::Hover => "Hover".to_owned(),
        }
    }

    /// Whether the gesture is one of fingers alone, which the viewport
    /// reads only in a browser's page.
    pub fn is_touch(&self) -> bool {
        matches!(self, Self::TouchDrag | Self::TouchTilt | Self::TouchTurn)
    }

    /// What the gesture does.
    pub fn does(&self) -> Action {
        match *self {
            Self::Drag {
                moves: Navigation::Orbit,
                ..
            } => Action::Orbit,
            Self::Drag {
                moves: Navigation::Pan,
                ..
            }
            | Self::TouchDrag => Action::Pan,
            Self::TouchTilt => Action::Tilt,
            Self::TouchTurn => Action::Turn,
            Self::Scroll | Self::Pinch => Action::Zoom,
            Self::Click { .. } => Action::Select,
            Self::Hover => Action::Highlight,
        }
    }

    /// What the gesture does, as the controls guide names it.
    pub fn action(&self) -> &'static str {
        self.does().label()
    }
}

/// `word` with its first letter in upper case.
fn capitalized(word: &str) -> String {
    let mut letters = word.chars();
    letters
        .next()
        .map(|first| first.to_uppercase().chain(letters).collect())
        .unwrap_or_default()
}

/// The bindings and their rates.
///
/// A value rather than a set of constants because rates are the one
/// thing a user is entitled to disagree with, and because a test that
/// wants a round number can say so.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct InputMap {
    /// Radians of turntable rotation per pixel dragged, and per point
    /// that two fingers tilt by.
    pub orbit_radians_per_px: f64,
    /// Multiplicative distance step per scroll notch. `0.1` means one
    /// notch toward the viewer multiplies the distance by `e^-0.1`.
    pub zoom_rate_per_notch: f64,
    /// Which gesture does what: every gesture this map honours, and
    /// the rows the controls guide shows.
    ///
    /// A drag denotes the matching [`Binding::Drag`] row that requires
    /// the most modifiers, so a row naming one takes the drag from
    /// the row on that button naming none; between rows requiring
    /// equally many, the earlier.
    pub bindings: &'static [Binding],
}

impl Default for InputMap {
    fn default() -> Self {
        Self::DEFAULT
    }
}

impl InputMap {
    /// The bindings a viewer starts with.
    ///
    /// A `const` so [`PRESETS`] can name it, with [`Default`] above
    /// returning it: one set of numbers, reachable both ways, rather
    /// than a registry entry that can drift from the default it
    /// claims to be.
    pub const DEFAULT: Self = Self {
        // A full turn across roughly 800 px of drag.
        orbit_radians_per_px: 0.008,
        zoom_rate_per_notch: 0.1,
        bindings: &[
            // Mainstream CAD: rotate on this button, pan on it with a
            // modifier (the fourth row), zoom on the wheel.
            Binding::Drag {
                button: PointerButton::Middle,
                held: Held::NONE,
                moves: Navigation::Orbit,
            },
            // A trackpad has no practical drag of the first row's
            // button (first light, #1097), and the select button's
            // plain drag has to stay inert; a modifier gives it an
            // orbit without taking that.
            Binding::Drag {
                button: PointerButton::Primary,
                held: Held::ALT,
                moves: Navigation::Orbit,
            },
            // A second pan, for a mouse whose wheel does not click.
            Binding::Drag {
                button: PointerButton::Secondary,
                held: Held::NONE,
                moves: Navigation::Pan,
            },
            Binding::Drag {
                button: PointerButton::Middle,
                held: Held::SHIFT,
                moves: Navigation::Pan,
            },
            Binding::Scroll,
            Binding::Pinch,
            // As on a map.
            Binding::TouchDrag,
            Binding::TouchTilt,
            Binding::TouchTurn,
            // Click-to-select, the first of
            // `crates/viewer/GUI-DESIGN.md` G3's four items.
            Binding::Click {
                button: PointerButton::Primary,
            },
            Binding::Hover,
        ],
    };

    /// The camera motion a drag of `button` with these modifiers down
    /// denotes, by the rule [`InputMap::bindings`] states.
    fn drag_navigation(&self, button: PointerButton, shift: bool, alt: bool) -> Option<Navigation> {
        self.bindings
            .iter()
            .filter_map(|binding| match *binding {
                Binding::Drag {
                    button: bound,
                    held,
                    moves,
                } if bound == button && held.met_by(shift, alt) => Some((held.required(), moves)),
                _ => None,
            })
            .reduce(|best, next| if next.0 > best.0 { next } else { best })
            .map(|(_, moves)| moves)
    }
}

/// The registered input presets, by the name a preferences file uses.
///
/// **A registry of one, and deliberately shaped like
/// [`crate::theme::Theme::ALL`]** — same lookup, same refusal on a
/// name nobody registered, same place a second entry goes.
///
/// It is worth being exact about what this does and does not reserve,
/// because the name "preset" invites the wrong reading. [`InputMap`]
/// binds POINTERS: two rate scalars and a table of pointer gestures
/// ([`Binding`]). **There is no keyboard-binding vocabulary in this
/// crate** — no table of keys a preset could rearrange — so a modal or
/// vim-shaped preset is not a row that can be added here. It needs
/// that vocabulary built first: which key means which
/// `CameraOp`/`SessionOp`, how modal state is held, how a chord is
/// represented.
///
/// **One key is bound all the same, hard-coded and outside any
/// preset: Escape**, every read of it in [`crate::widgets::escape`].
/// Most of its readers follow the toolkit:
/// [`crate::widgets::drag_gesture_ops`] asks whether Escape ended a
/// drag (`egui` ends a drag on Escape and on nothing else, and the
/// chrome would otherwise report that as a release), and a field
/// holding refused text puts back the held value. One is a binding in
/// its own right: an Escape nothing else took closes the floating
/// windows (`app::Floating`). None of it is something a preset can
/// change.
///
/// What this reserves is the door and the naming: a preferences file
/// may say which preset it wants, an unknown name is refused rather
/// than silently ignored, and the day a real second preset exists it
/// plugs in here without the file format changing shape.
pub const PRESETS: &[(&str, InputMap)] = &[("default", InputMap::DEFAULT)];

/// The registered preset called `name`, if there is one.
///
/// `None` rather than a fallback, for [`crate::theme::Theme::by_name`]'s
/// reason: a name nobody registered is a typo, and silently binding
/// something else would hide it.
pub fn preset_by_name(name: &str) -> Option<InputMap> {
    PRESETS
        .iter()
        .find(|(registered, _)| *registered == name)
        .map(|(_, map)| *map)
}

impl InputMap {
    /// The operation an event denotes, or `None` when this event is
    /// bound to no operation (a gesture no [`InputMap::bindings`] row
    /// names, a drag or scroll of exactly zero, a pinch of exactly 1,
    /// or a viewport with no area).
    ///
    /// `camera` and `viewport` enter because pan is defined in world
    /// units: the conversion from pixels needs the distance to the
    /// target and the height the field of view subtends there.
    pub fn map(
        &self,
        event: &ViewportEvent,
        viewport: ViewportSize,
        camera: &Camera,
    ) -> Option<CameraOp> {
        match *event {
            ViewportEvent::Drag {
                button,
                shift,
                alt,
                delta_px: [dx, dy],
            } => {
                if dx == 0.0 && dy == 0.0 {
                    return None;
                }
                match self.drag_navigation(button, shift, alt)? {
                    Navigation::Pan => self.pan([dx, dy], viewport, camera),
                    Navigation::Orbit => Some(CameraOp::Orbit {
                        yaw: -dx * self.orbit_radians_per_px,
                        pitch: dy * self.orbit_radians_per_px,
                    }),
                }
            }
            ViewportEvent::Scroll { units } => {
                if units == 0.0 || !self.bindings.contains(&Binding::Scroll) {
                    return None;
                }
                Some(CameraOp::Dolly {
                    factor: libm::exp(-units * self.zoom_rate_per_notch),
                })
            }
            ViewportEvent::Pinch { factor } => {
                if factor == 1.0 || !self.bindings.contains(&Binding::Pinch) {
                    return None;
                }
                // Apparent size goes as the reciprocal of distance, so
                // the distance scales by the reciprocal of the spread.
                // A factor that is not a positive number is passed on:
                // `camera::apply` refuses it.
                Some(CameraOp::Dolly {
                    factor: factor.recip(),
                })
            }
            ViewportEvent::TouchDrag { delta_px } => {
                if delta_px == [0.0, 0.0] || !self.bindings.contains(&Binding::TouchDrag) {
                    return None;
                }
                self.pan(delta_px, viewport, camera)
            }
            ViewportEvent::TouchTilt { down } => {
                if down == 0.0 || !self.bindings.contains(&Binding::TouchTilt) {
                    return None;
                }
                Some(CameraOp::Orbit {
                    yaw: 0.0,
                    pitch: down * self.orbit_radians_per_px,
                })
            }
            ViewportEvent::TouchTurn { radians } => {
                if radians == 0.0 || !self.bindings.contains(&Binding::TouchTurn) {
                    return None;
                }
                // Seen from above, the model turns clockwise as the eye
                // goes round counterclockwise. Seen from below, it is
                // the other way.
                Some(CameraOp::Orbit {
                    yaw: if camera.pitch() < 0.0 {
                        -radians
                    } else {
                        radians
                    },
                    pitch: 0.0,
                })
            }
            // Cursor events move no camera. They are not "unbound":
            // they are the other mapping's subject, and `pick` below
            // is where they are read.
            ViewportEvent::Hover { .. } | ViewportEvent::Click { .. } | ViewportEvent::Leave => {
                None
            }
        }
    }

    /// The cursor action an event denotes, or `None` when this event
    /// asks for no pick — every drag, scroll, pinch and motion of
    /// fingers, and a click or hover no [`InputMap::bindings`] row names.
    ///
    /// Needs no camera and no viewport: a cursor action names a screen
    /// position, and what lies under it is a question for the scene.
    pub fn pick(&self, event: &ViewportEvent) -> Option<PickAction> {
        match *event {
            ViewportEvent::Hover { pos_px } => self
                .bindings
                .contains(&Binding::Hover)
                .then_some(PickAction::Hover(pos_px)),
            ViewportEvent::Click { button, pos_px } => self
                .bindings
                .contains(&Binding::Click { button })
                .then_some(PickAction::Select(pos_px)),
            ViewportEvent::Leave => self
                .bindings
                .contains(&Binding::Hover)
                .then_some(PickAction::ClearHover),
            ViewportEvent::Drag { .. }
            | ViewportEvent::Scroll { .. }
            | ViewportEvent::Pinch { .. }
            | ViewportEvent::TouchDrag { .. }
            | ViewportEvent::TouchTilt { .. }
            | ViewportEvent::TouchTurn { .. } => None,
        }
    }

    /// The pan that keeps the point under the cursor under it.
    ///
    /// The model follows the cursor, so the target moves the other
    /// way; +y is down on screen and up is +y in the camera frame,
    /// hence the signs.
    fn pan(&self, [dx, dy]: [f64; 2], viewport: ViewportSize, camera: &Camera) -> Option<CameraOp> {
        let world_per_px = self.world_per_px(viewport, camera)?;
        Some(CameraOp::Pan {
            right: -dx * world_per_px,
            up: dy * world_per_px,
        })
    }

    /// World units per physical pixel, measured in the plane through
    /// the target perpendicular to the view.
    ///
    /// **`None` is this door's refusal — there is no viewport to scale
    /// against** — and a height that is not a number is one of those.
    /// `height_px <= 0.0` alone does not say so: it is FALSE for a
    /// `NaN`, and an ordering is not a domain test on a value that has
    /// no order, so the height is asked whether it is a number before
    /// the bound on it is read as one. [`Camera`]'s own `finite` and
    /// `crate::screen::View::screen_metres_at` ask it the same way.
    ///
    /// **And the quotient is asked as well as the height**, because a
    /// height that is a positive number does not make every division
    /// by it one: the visible height is `2 · distance · tan(fov/2)`,
    /// which overflows for a camera standing off far enough, and a
    /// subnormal height divides a perfectly ordinary one to infinity.
    /// A scale of infinity is not a scale, and the pan below is
    /// `delta_px` times this — so without the second check the door
    /// hands a rate to an arithmetic whose product only
    /// [`Camera`]'s op guard would catch, one refusal away from the
    /// question the user actually asked.
    fn world_per_px(&self, viewport: ViewportSize, camera: &Camera) -> Option<f64> {
        if !(viewport.height_px.is_finite() && viewport.height_px > 0.0) {
            return None;
        }
        let visible_height =
            2.0 * camera.distance() * pncad::geom_core::Real::tan(camera.fov_y() * 0.5);
        let scale = visible_height / viewport.height_px;
        scale.is_finite().then_some(scale)
    }
}

/// Fold an event stream through the camera: map each event to the
/// operation it denotes, apply it, and stop at the first refusal —
/// **recording** it rather than discarding the progress.
///
/// The camera advances between events, which is what makes the answer
/// faithful: a pan's world-per-pixel rate depends on the distance a
/// preceding scroll left behind. Events bound to no operation are
/// dropped, which is the mapping's own answer and not a refusal
/// ([`InputMap::map`] returns `None` for them).
///
/// **This is the fold the viewport runs.** It is also, through
/// [`map_stream`]'s `Result` view, the fold the tests run — one
/// implementation, so the shipped path and the tested path cannot
/// diverge in semantics the way three hand-rolled copies did.
pub fn fold_events<'a>(
    map: &InputMap,
    camera: &Camera,
    viewport: ViewportSize,
    events: impl IntoIterator<Item = &'a ViewportEvent>,
) -> Folded {
    let mut current = *camera;
    let mut applied = Vec::new();
    for event in events {
        let Some(op) = map.map(event, viewport, &current) else {
            continue;
        };
        match crate::camera::apply(&current, &op) {
            Ok(next) => {
                current = next;
                applied.push(op);
            }
            Err(error) => {
                return Folded {
                    camera: current,
                    applied,
                    refused: Some((op, error)),
                };
            }
        }
    }
    Folded {
        camera: current,
        applied,
        refused: None,
    }
}

/// Map a whole event stream to the operations it denotes, dropping
/// the events bound to none.
///
/// The `Result` view of [`fold_events`], for callers that only need
/// the verdict.
///
/// # Errors
///
/// The first [`crate::CameraOpError`] the produced operations provoke.
/// **The `Err` arm carries the refusal and nothing else** — a caller
/// that also needs the camera the fold reached before it, or the
/// operations that did apply, calls [`fold_events`], which returns
/// both. (This sentence used to promise a camera the type does not
/// carry; `fold_events` is the door that keeps the promise.)
pub fn map_stream<'a>(
    map: &InputMap,
    camera: &Camera,
    viewport: ViewportSize,
    events: impl IntoIterator<Item = &'a ViewportEvent>,
) -> Result<(Camera, Vec<CameraOp>), crate::CameraOpError> {
    let folded = fold_events(map, camera, viewport, events);
    match folded.refused {
        Some((_, error)) => Err(error),
        None => Ok((folded.camera, folded.applied)),
    }
}

/// The cursor actions an event stream denotes, in order.
///
/// The pick-side counterpart of [`fold_events`], and deliberately not
/// a fold: a cursor action carries no state that the next one depends
/// on, so there is nothing to accumulate. **This is the sequence the
/// viewport runs and the sequence the tests run**, for the same
/// reason the camera has one fold.
pub fn pick_stream<'a>(
    map: &InputMap,
    events: impl IntoIterator<Item = &'a ViewportEvent>,
) -> Vec<PickAction> {
    events
        .into_iter()
        .filter_map(|event| map.pick(event))
        .collect()
}

/// How far fingers move, in screen points, before each of their
/// motions begins.
///
/// Fingers never keep still, so a motion of two of them always holds a
/// little of the others. Nothing moves until one passes its threshold,
/// and one that has begun goes on until the fingers lift.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TouchThresholds {
    /// One finger's travel before it pans. The toolkit's own distance
    /// between a click and a drag, so that a tap never pans.
    pub drag: f64,
    /// The change in the distance between two fingers.
    pub pinch: f64,
    /// The arc that each finger travels about the point between them.
    /// An arc and not an angle, since a finger's jitter turns the line
    /// between two close fingers a long way.
    pub twist: f64,
    /// The travel up or down that both fingers make: the lesser of the
    /// two, so that a pinch against a still thumb is none.
    pub tilt: f64,
    /// How many times its threshold a pinch needs to join a twist, or a
    /// twist to join a pinch.
    pub joins: f64,
}

impl TouchThresholds {
    /// The thresholds a viewer runs with.
    pub const DEFAULT: Self = Self {
        drag: 6.0,
        pinch: 12.0,
        twist: 12.0,
        tilt: 12.0,
        joins: 2.0,
    };
}

/// The viewport that fingers are on, as [`Touches::step`] needs it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TouchView {
    /// Its middle, in the points that a [`Touch`] is in.
    pub middle: [f64; 2],
    /// Physical pixels per point.
    pub pixels_per_point: f64,
}

/// What one finger did.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Touch {
    /// Which finger, for as long as it is down.
    pub finger: u64,
    /// What it did.
    pub phase: TouchPhase,
    /// Where it is, in screen points (+x right, +y down).
    pub at: [f64; 2],
}

/// The three things a finger does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TouchPhase {
    /// It came down.
    Down,
    /// It moved.
    Moved,
    /// It lifted, or the system took it away.
    Up,
}

/// The fingers on the viewport, and which of their motions have begun.
///
/// [`Touches::step`] is the whole of it: a fold over what the fingers
/// did, with no toolkit and no clock in it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Touches {
    /// Each finger that is down and where it is, the first down first.
    fingers: Vec<(u64, [f64; 2])>,
    /// What the first two fingers, or the only one, are doing. It
    /// starts afresh whenever a finger comes down or lifts, so neither
    /// makes the view jump.
    motion: Motion,
    /// Whether the first finger came down on the viewport.
    ours: bool,
    /// Whether two fingers have been down since the first came down.
    several: bool,
}

/// A motion of the fingers that are down.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Motion {
    /// No finger is down.
    #[default]
    Nothing,
    /// One finger, last read at `from`.
    One { from: [f64; 2], begun: bool },
    /// Two fingers, which came together at `start` and were last read
    /// at `last`, having twisted by `turned` in between.
    Two {
        start: Pair,
        last: Pair,
        turned: f64,
        begun: Begun,
    },
}

/// Which motions of two fingers have begun. A tilt excludes the others.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Begun {
    Nothing,
    Tilt,
    Pinch,
    Twist,
    PinchAndTwist,
}

/// Where two fingers are.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Pair([[f64; 2]; 2]);

impl TouchView {
    /// The drag of a finger that moved by this many points.
    fn drag(self, [dx, dy]: [f64; 2]) -> ViewportEvent {
        ViewportEvent::TouchDrag {
            delta_px: [dx * self.pixels_per_point, dy * self.pixels_per_point],
        }
    }
}

impl Pair {
    /// The point between the two.
    fn middle(self) -> [f64; 2] {
        let Self([a, b]) = self;
        [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0]
    }

    /// The distance between the two.
    fn spread(self) -> f64 {
        let Self([a, b]) = self;
        libm::hypot(b[0] - a[0], b[1] - a[1])
    }

    /// The angle from `before` to here of the line between the two,
    /// clockwise on the screen, by the shorter way round.
    fn twist_since(self, before: Self) -> f64 {
        let line = |Self([a, b]): Self| [b[0] - a[0], b[1] - a[1]];
        let ([x, y], [u, v]) = (line(before), line(self));
        // atan2: turn — the angle between two directions, atan2(cross, dot)
        pncad::geom_core::Real::atan2(x * v - y * u, x * u + y * v)
    }

    /// How far each of the two moved since `before`.
    fn moved_since(self, before: Self) -> [[f64; 2]; 2] {
        let (Self([a, b]), Self([c, d])) = (self, before);
        [[a[0] - c[0], a[1] - c[1]], [b[0] - d[0], b[1] - d[1]]]
    }

    /// How far up or down both have moved since `before`: nothing where
    /// they went opposite ways, or more sideways than up or down.
    fn rise_since(self, before: Self) -> f64 {
        let [a, b] = self.moved_since(before);
        if a[1] * b[1] > 0.0 && (a[1] + b[1]).abs() > (a[0] + b[0]).abs() {
            a[1].abs().min(b[1].abs())
        } else {
            0.0
        }
    }
}

impl Begun {
    /// What has begun once two fingers that started at `start` are at
    /// `now`, having twisted by `turned`.
    fn next(self, start: Pair, now: Pair, turned: f64, least: &TouchThresholds) -> Self {
        // Each as a multiple of its threshold, so that they compare.
        let pinch = (now.spread() - start.spread()).abs() / least.pinch;
        let radius = now.spread().min(start.spread()) / 2.0;
        let twist = turned.abs() * radius / least.twist;
        let tilt = now.rise_since(start) / least.tilt;
        match self {
            Self::Nothing if pinch.max(twist).max(tilt) < 1.0 => Self::Nothing,
            Self::Nothing if tilt > pinch.max(twist) => Self::Tilt,
            Self::Nothing if pinch >= twist => Self::Pinch,
            Self::Nothing => Self::Twist,
            Self::Pinch if twist >= least.joins => Self::PinchAndTwist,
            Self::Twist if pinch >= least.joins => Self::PinchAndTwist,
            Self::Tilt | Self::Pinch | Self::Twist | Self::PinchAndTwist => self,
        }
    }

    /// What two fingers going from `last` to `now` denote, by what has
    /// begun.
    fn events(self, last: Pair, now: Pair, twist: f64, view: TouchView) -> Vec<ViewportEvent> {
        // Two fingers read at one point have no ratio to the next.
        let (before, after) = (last.spread(), now.spread());
        let pinch = (before > 0.0 && after > 0.0).then(|| ViewportEvent::Pinch {
            factor: after / before,
        });
        let turn = ViewportEvent::TouchTurn { radians: twist };
        // A zoom and a turn are about the view's middle. So what was
        // between the fingers is brought there for them, and then to
        // where the fingers are.
        let ([x, y], [u, v], [p, q]) = (last.middle(), now.middle(), view.middle);
        let (there, back) = (view.drag([p - x, q - y]), view.drag([u - p, v - q]));
        match self {
            Self::Nothing => Vec::new(),
            Self::Tilt => {
                let [a, b] = now.moved_since(last);
                vec![ViewportEvent::TouchTilt {
                    down: (a[1] + b[1]) / 2.0,
                }]
            }
            Self::Pinch => [there].into_iter().chain(pinch).chain([back]).collect(),
            Self::Twist => vec![there, turn, back],
            Self::PinchAndTwist => [there]
                .into_iter()
                .chain(pinch)
                .chain([turn, back])
                .collect(),
        }
    }
}

impl Touches {
    /// Whether any finger is down.
    pub fn any(&self) -> bool {
        !self.fingers.is_empty()
    }

    /// Whether the release of these fingers can be a tap: only one has
    /// been down since the first came down, and that one came down on the
    /// viewport.
    pub fn may_tap(&self) -> bool {
        self.ours && !self.several
    }

    /// The fingers after one frame's `touches`, and the events that
    /// their motion denotes.
    ///
    /// `on_viewport` says whether a finger that comes down at a point
    /// comes down on the viewport. The first finger's answer holds until all
    /// have lifted, so a gesture that began on another pane, or on a
    /// box over the picture, moves nothing.
    ///
    /// The moves between two changes of which fingers are down are read
    /// as one motion: a toolkit reports one finger at a time, and half
    /// of a parallel move is a twist.
    pub fn step(
        mut self,
        touches: impl IntoIterator<Item = Touch>,
        on_viewport: impl Fn([f64; 2]) -> bool,
        view: TouchView,
        least: &TouchThresholds,
    ) -> (Self, Vec<ViewportEvent>) {
        let mut events = Vec::new();
        if !self.any() {
            self.several = false;
        }
        for Touch { finger, phase, at } in touches {
            match phase {
                TouchPhase::Down => {
                    self.settle(view, least, &mut events);
                    if !self.any() {
                        self.ours = on_viewport(at);
                    }
                    self.fingers.retain(|(id, _)| *id != finger);
                    self.fingers.push((finger, at));
                    self.several |= self.fingers.len() > 1;
                    self.motion = Motion::starting(&self.fingers);
                }
                TouchPhase::Moved => {
                    if let Some(moved) = self.fingers.iter_mut().find(|(id, _)| *id == finger) {
                        moved.1 = at;
                    }
                }
                TouchPhase::Up => {
                    self.settle(view, least, &mut events);
                    self.fingers.retain(|(id, _)| *id != finger);
                    self.motion = Motion::starting(&self.fingers);
                }
            }
        }
        self.settle(view, least, &mut events);
        (self, events)
    }

    /// Read the motion up to where the fingers are now.
    fn settle(
        &mut self,
        view: TouchView,
        least: &TouchThresholds,
        events: &mut Vec<ViewportEvent>,
    ) {
        let (motion, read) = self.motion.next(&self.fingers, view, least);
        self.motion = motion;
        if self.ours {
            events.extend(read);
        }
    }
}

impl Motion {
    /// The motion that `fingers` start from where they are.
    fn starting(fingers: &[(u64, [f64; 2])]) -> Self {
        match *fingers {
            [] => Self::Nothing,
            [(_, from)] => Self::One { from, begun: false },
            [(_, a), (_, b), ..] => Self::Two {
                start: Pair([a, b]),
                last: Pair([a, b]),
                turned: 0.0,
                begun: Begun::Nothing,
            },
        }
    }

    /// This motion once its fingers are at `fingers`, and the events
    /// that getting there denotes.
    fn next(
        self,
        fingers: &[(u64, [f64; 2])],
        view: TouchView,
        least: &TouchThresholds,
    ) -> (Self, Vec<ViewportEvent>) {
        match (self, fingers) {
            (Self::One { from, begun }, &[(_, at), ..]) => {
                let [dx, dy] = [at[0] - from[0], at[1] - from[1]];
                let still = if begun { 0.0 } else { least.drag };
                if libm::hypot(dx, dy) <= still {
                    return (self, Vec::new());
                }
                // The whole way from where the finger came down, so
                // that the point it came down on is under it.
                let event = view.drag([dx, dy]);
                let next = Self::One {
                    from: at,
                    begun: true,
                };
                (next, vec![event])
            }
            (
                Self::Two {
                    start,
                    last,
                    turned,
                    begun,
                },
                &[(_, a), (_, b), ..],
            ) => {
                let now = Pair([a, b]);
                if now == last {
                    return (self, Vec::new());
                }
                let twist = now.twist_since(last);
                let turned = turned + twist;
                let begun = begun.next(start, now, turned, least);
                let next = Self::Two {
                    start,
                    last: now,
                    turned,
                    begun,
                };
                (next, begun.events(last, now, twist, view))
            }
            _ => (self, Vec::new()),
        }
    }
}

#[cfg(test)]
mod tests {
    // Panicking is a test's failure mechanism (workspace lint note).
    #![allow(clippy::expect_used, clippy::panic)]

    use super::{
        InputMap, Touch, TouchPhase, TouchThresholds, TouchView, Touches, ViewportEvent,
        ViewportSize, fold_events,
    };
    use crate::camera::Camera;

    type At = [f64; 2];

    /// A viewport of 800x600 points at one pixel per point.
    const VIEW: TouchView = TouchView {
        middle: [400.0, 300.0],
        pixels_per_point: 1.0,
    };

    /// Two fingers side by side.
    const PAIR: [At; 2] = [[300.0, 300.0], [500.0, 300.0]];

    /// One frame, every finger of which is on the viewport.
    fn step(touches: Touches, frame: &[(u64, TouchPhase, At)]) -> (Touches, Vec<ViewportEvent>) {
        let frame = frame
            .iter()
            .map(|&(finger, phase, at)| Touch { finger, phase, at });
        touches.step(frame, |_| true, VIEW, &TouchThresholds::DEFAULT)
    }

    /// Two fingers down at the first of `path`, then a frame for each of
    /// the rest: every event read.
    fn two(path: &[[At; 2]]) -> (Touches, Vec<ViewportEvent>) {
        let (first, rest) = path.split_first().expect("a path");
        let (mut touches, mut all) = step(
            Touches::default(),
            &[
                (0, TouchPhase::Down, first[0]),
                (1, TouchPhase::Down, first[1]),
            ],
        );
        for [a, b] in rest {
            let (next, events) = step(
                touches,
                &[(0, TouchPhase::Moved, *a), (1, TouchPhase::Moved, *b)],
            );
            touches = next;
            all.extend(events);
        }
        (touches, all)
    }

    /// `n` frames between [`PAIR`] and `to`, evenly, each finger off
    /// its line by a jitter of up to `jitter` points that differs from
    /// frame to frame and from finger to finger.
    fn towards(to: impl Fn(f64) -> [At; 2], n: u32, jitter: f64) -> Vec<[At; 2]> {
        (0..=n)
            .map(|i| {
                let off = |k: u32| {
                    let sign = |bit: u32| [1.0, -1.0][((i / 2 + k * i) >> bit) as usize % 2];
                    [jitter * sign(0), jitter * sign(1)]
                };
                let [a, b] = to(f64::from(i) / f64::from(n));
                let (p, q) = (off(1), off(2));
                [[a[0] + p[0], a[1] + p[1]], [b[0] + q[0], b[1] + q[1]]]
            })
            .collect()
    }

    fn about(centre: At, radius: f64, angle: f64) -> At {
        [
            centre[0] + radius * libm::cos(angle),
            centre[1] + radius * libm::sin(angle),
        ]
    }

    /// [`PAIR`] twisted clockwise by `angle` about its middle.
    fn twisted(angle: f64) -> [At; 2] {
        let turn = std::f64::consts::PI;
        [
            about([400.0, 300.0], 100.0, turn + angle),
            about([400.0, 300.0], 100.0, angle),
        ]
    }

    /// The product of the pinches, and the sums of the tilts and turns.
    fn sums(events: &[ViewportEvent]) -> (f64, f64, f64) {
        events
            .iter()
            .fold((1.0, 0.0, 0.0), |(pinch, tilt, turn), event| match *event {
                ViewportEvent::Pinch { factor } => (pinch * factor, tilt, turn),
                ViewportEvent::TouchTilt { down } => (pinch, tilt + down, turn),
                ViewportEvent::TouchTurn { radians } => (pinch, tilt, turn + radians),
                // A pinch follows the fingers' middle.
                ViewportEvent::TouchDrag { .. } => (pinch, tilt, turn),
                other => panic!("two fingers gave {other:?}"),
            })
    }

    /// One finger pans by its whole travel once it has gone further than
    /// a tap, in physical pixels, and not at all before.
    #[test]
    fn one_finger_pans_from_where_it_came_down() {
        let least = TouchThresholds::DEFAULT;
        let run = |touches: Touches, phase, at| {
            touches.step(
                [Touch {
                    finger: 7,
                    phase,
                    at,
                }],
                |_| true,
                TouchView {
                    pixels_per_point: 3.0,
                    ..VIEW
                },
                &least,
            )
        };
        let (touches, events) = run(Touches::default(), TouchPhase::Down, [10.0, 10.0]);
        assert_eq!(events, vec![], "down");
        let (touches, events) = run(touches, TouchPhase::Moved, [14.0, 10.0]);
        assert_eq!(events, vec![], "a tap's wobble");
        let (touches, events) = run(touches, TouchPhase::Moved, [20.0, 5.0]);
        let delta_px = [30.0, -15.0];
        assert_eq!(events, vec![ViewportEvent::TouchDrag { delta_px }]);
        let (_, events) = run(touches, TouchPhase::Moved, [21.0, 5.0]);
        let delta_px = [3.0, 0.0];
        assert_eq!(events, vec![ViewportEvent::TouchDrag { delta_px }]);
    }

    /// A pinch whose fingers jitter only zooms, whether both fingers
    /// move or the thumb stays, and drifts with the hand or not.
    #[test]
    fn a_jittery_pinch_neither_tilts_nor_turns() {
        let [a, b] = PAIR;
        let ways: [(&str, [At; 2]); 4] = [
            ("both fingers", [[-90.0, 0.0], [90.0, 0.0]]),
            ("a still thumb", [[0.0, 0.0], [180.0, 0.0]]),
            ("a drifting hand", [[-90.0, 25.0], [90.0, 25.0]]),
            ("fingers drawn together", [[70.0, 0.0], [-70.0, 0.0]]),
        ];
        for (way, [p, q]) in ways {
            let to = |t: f64| {
                [
                    [a[0] + p[0] * t, a[1] + p[1] * t],
                    [b[0] + q[0] * t, b[1] + q[1] * t],
                ]
            };
            let (_, events) = two(&towards(to, 30, 2.0));
            let (pinch, tilt, turn) = sums(&events);
            assert_eq!((tilt, turn), (0.0, 0.0), "{way}");
            let spread = (200.0 + q[0] - p[0]) / 200.0;
            assert!(
                (pinch / spread - 1.0).abs() < 0.12,
                "{way}: {pinch} against {spread}"
            );
        }
    }

    /// Two fingers moved up or down together tilt and nothing else, the
    /// spread's jitter however long they go on included.
    #[test]
    fn two_fingers_up_or_down_only_tilt() {
        for way in [150.0, -150.0] {
            let to = |t: f64| PAIR.map(|[x, y]| [x + 40.0 * t, y + way * t]);
            let (_, events) = two(&towards(to, 30, 3.0));
            let (pinch, tilt, turn) = sums(&events);
            assert_eq!((pinch, turn), (1.0, 0.0), "{way}");
            assert!((tilt - way).abs() < 20.0, "{tilt} of {way}");
        }
    }

    /// Two fingers moved sideways together do nothing.
    #[test]
    fn two_fingers_sideways_do_nothing() {
        let to = |t: f64| PAIR.map(|[x, y]| [x + 150.0 * t, y + 20.0 * t]);
        assert_eq!(two(&towards(to, 30, 2.0)).1, vec![]);
    }

    /// A twist turns by the fingers' angle, clockwise positive, and past
    /// a half turn as well.
    #[test]
    fn a_twist_turns_by_the_fingers_angle() {
        for angle in [1.0, -1.0, 4.0] {
            let (_, events) = two(&towards(|t| twisted(angle * t), 60, 0.0));
            let (pinch, tilt, turn) = sums(&events);
            assert_eq!((pinch, tilt), (1.0, 0.0), "{angle}");
            assert!((turn - angle).abs() < 0.2, "{turn} of {angle}");
        }
    }

    /// A pinch that is then clearly twisted does both.
    #[test]
    fn a_clear_twist_joins_a_pinch() {
        let to = |t: f64| {
            let (angle, radius) = ((t - 0.5).max(0.0) * 2.0, 100.0 + 80.0 * t.min(0.5));
            let turn = std::f64::consts::PI;
            [turn, 0.0].map(|side| about([400.0, 300.0], radius, side + angle))
        };
        let (pinch, tilt, turn) = sums(&two(&towards(to, 60, 0.0)).1);
        assert!(pinch > 1.2 && turn > 0.6, "{pinch} and {turn}");
        assert_eq!(tilt, 0.0);
    }

    /// Lifting one of two fingers moves nothing and is no tap. The other
    /// pans again once it goes further than a tap, from where it was.
    #[test]
    fn lifting_one_of_two_fingers_moves_nothing() {
        let to = |t: f64| PAIR.map(|[x, y]| [x, y + 60.0 * t]);
        for (lifted, stays) in [(0, 1), (1, 0)] {
            let (touches, _) = two(&towards(to, 10, 0.0));
            let at = to(1.0);
            let (up, rest) = (at[lifted], at[stays]);
            let [lifted, stays] = [lifted, stays].map(|i| u64::try_from(i).expect("small"));
            let (touches, events) = step(touches, &[(lifted, TouchPhase::Up, up)]);
            assert_eq!(events, vec![], "the lift");
            assert!(!touches.may_tap());
            let near = [rest[0] + 3.0, rest[1]];
            let (touches, events) = step(touches, &[(stays, TouchPhase::Moved, near)]);
            assert_eq!(events, vec![], "a finger that settles");
            let far = [rest[0] + 30.0, rest[1]];
            let (touches, events) = step(touches, &[(stays, TouchPhase::Moved, far)]);
            let delta_px = [30.0, 0.0];
            assert_eq!(events, vec![ViewportEvent::TouchDrag { delta_px }]);
            let (touches, _) = step(touches, &[(stays, TouchPhase::Up, far)]);
            assert!(!touches.any() && !touches.may_tap(), "the last lift");
            let (touches, _) = step(touches, &[(9, TouchPhase::Down, far)]);
            assert!(touches.may_tap(), "the next touch is its own");
        }
    }

    /// A gesture that began off the viewport moves nothing, wherever its
    /// second finger comes down.
    #[test]
    fn a_gesture_begun_elsewhere_moves_nothing() {
        let least = TouchThresholds::DEFAULT;
        let down = |finger, at| Touch {
            finger,
            phase: TouchPhase::Down,
            at,
        };
        let moved = Touch {
            finger: 1,
            phase: TouchPhase::Moved,
            at: [700.0, 300.0],
        };
        let (touches, _) = Touches::default().step([down(0, PAIR[0])], |_| false, VIEW, &least);
        assert!(!touches.may_tap(), "its lift is no tap here");
        let (_, events) = touches.step([down(1, PAIR[1]), moved], |_| true, VIEW, &least);
        assert_eq!(events, vec![]);
    }

    /// Two fingers keep what is between them there: a point of the
    /// target's plane stays under their middle, off the view's own and
    /// as it moves, through a pinch, a twist and both, past the closest
    /// zoom, and seen from any height.
    #[test]
    fn a_pinch_and_a_twist_are_about_the_fingers_middle_and_follow_it() {
        let viewport = ViewportSize {
            width_px: 800.0,
            height_px: 600.0,
        };
        let middle = |[a, b]: [At; 2]| [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0];
        // The world point of the target's plane at a pixel.
        let at = |camera: &Camera, [x, y]: At| {
            let high = 2.0 * camera.distance() * libm::tan(camera.fov_y() / 2.0);
            let (right, up) = ((x - 400.0) * high / 600.0, (300.0 - y) * high / 600.0);
            let (r, u, t) = (camera.right(), camera.up(), camera.target());
            [
                t.x + r.x * right + u.x * up,
                t.y + r.y * right + u.y * up,
                t.z + r.z * right + u.z * up,
            ]
        };
        // How many times wider the fingers spread, and how far they
        // twist.
        for (wider, angle) in [
            (3.0, 0.0),
            (400.0, 0.0),
            (1.0, 0.8),
            (1.0, -2.0),
            (3.0, 0.8),
        ] {
            // The fingers' middle goes from (200, 200) to (260, 230).
            let to = |t: f64| {
                let radius = 60.0 * (1.0 + (wider - 1.0) * t);
                let centre = [200.0 + 60.0 * t, 200.0 + 30.0 * t];
                [std::f64::consts::PI, 0.0].map(|side| about(centre, radius, side + angle * t))
            };
            let path = towards(to, 40, 0.0);
            // Where the fingers were at the frame before the first event.
            let began = (1..path.len())
                .find(|&frames| !two(&path[..=frames]).1.is_empty())
                .map(|frames| path[frames - 1])
                .expect("the fingers begin a motion");
            let (_, events) = two(&path);
            let (pinch, _, turn) = sums(&events);
            assert_eq!(
                (pinch != 1.0, turn != 0.0),
                (wider != 1.0, angle != 0.0),
                "{wider} wider and {angle} rad"
            );
            for tilt in [0.0, 1.0e4, -1.0e4] {
                let tilt = [ViewportEvent::TouchTilt { down: tilt }];
                let map = InputMap::DEFAULT;
                let start = fold_events(&map, &Camera::default(), viewport, &tilt).camera;
                let end = fold_events(&map, &start, viewport, &events).camera;
                let (was, is) = (at(&start, middle(began)), at(&end, middle(to(1.0))));
                for (was, is) in was.into_iter().zip(is) {
                    assert!(
                        (was - is).abs() < 1.0e-9 * start.distance(),
                        "{wider} wider and {angle} rad from pitch {}: {was} went to {is}",
                        start.pitch()
                    );
                }
            }
        }
    }

    /// The picture goes the way the fingers do: a point of the model
    /// beside the target, seen from above and from below, turns on the
    /// screen the way that the fingers twist, and two fingers moving
    /// down raise the eye.
    #[test]
    fn the_model_follows_two_fingers() {
        let viewport = ViewportSize {
            width_px: 800.0,
            height_px: 600.0,
        };
        let after = |camera: &Camera, event| {
            fold_events(&InputMap::DEFAULT, camera, viewport, &[event]).camera
        };
        let start = Camera::default();
        let raised = after(&start, ViewportEvent::TouchTilt { down: 20.0 });
        assert!(raised.pitch() > start.pitch() && raised.yaw() == start.yaw());
        // The angle on the screen, clockwise, of the model's x axis.
        let seen = |camera: &Camera| {
            let (right, up) = (camera.right(), camera.up());
            libm::atan2(-up.x, right.x)
        };
        for tilt in [1.0e4, -1.0e4] {
            let steep = after(&start, ViewportEvent::TouchTilt { down: tilt });
            let turned = after(&steep, ViewportEvent::TouchTurn { radians: 0.3 });
            let by = seen(&turned) - seen(&steep);
            let by = libm::atan2(libm::sin(by), libm::cos(by));
            assert!((by - 0.3).abs() < 0.02, "{by} from pitch {}", steep.pitch());
        }
    }
}
