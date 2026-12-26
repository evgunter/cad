//! User preferences: what a viewer remembers between runs.
//!
//! # The shape, and why it is this shape
//!
//! **The format is a value; the storage is one thin edge.** [`Prefs`]
//! parses from and renders to a TOML document as a `&str`, with no
//! filesystem in sight, and a [`PrefsStore`] is the only thing that
//! knows where that string comes from. The currency of that trait is
//! deliberately a `String` and never a `Path`.
//!
//! That single choice is what makes the browser cheap later. eframe's
//! windowing on wasm32 IS the browser and there is no filesystem
//! there, so the web build's store will be `web_sys::Storage` —
//! already re-exported by eframe, so no new dependency — and it is a
//! second impl of two methods rather than a retrofit. Written the
//! other way, as "read the file at this path", every caller would
//! have had to learn about a path that does not exist.
//!
//! # What refuses, and what merely reports
//!
//! A preferences file holds no work. Losing one costs a person their
//! colour scheme, not their model, and it is read by viewers of
//! different ages — so the failure posture here is deliberately
//! softer than the document path's, and each arm says which it is:
//!
//! - **Malformed TOML refuses** ([`PrefsError::Syntax`]). That is a
//!   typo in a file somebody hand-edited, and the whole reason to
//!   choose a hand-editable format is that its errors are worth
//!   showing.
//! - **An unknown key reports** ([`Notice::UnknownKey`]) and the rest
//!   of the file still applies. The document path's posture is the
//!   opposite — an unknown key there is a file this build cannot read
//!   (`editor_core::persist`'s module docs, which are also the one
//!   home for how far that posture is actually enforced) — because a
//!   key nobody understands may mean the geometry is not what it looks
//!   like; nothing here can be that. A newer viewer's key must not
//!   stop an older one from opening.
//! - **An unknown VALUE reports and falls back**
//!   ([`Notice::UnknownTheme`], [`Notice::UnknownPreset`],
//!   [`Notice::UnknownUnit`]) — a theme
//!   may be renamed between versions, and the file is a memory of an
//!   older session rather than an instruction typed just now. **A
//!   name given on the command line is refused instead**, because
//!   that one WAS typed just now and a silent fallback would hide the
//!   typo. Same word, different provenance, different answer.
//! - **A missing file is the default, silently.** Never having set a
//!   preference is not a fault.
//! - **A store that can keep nothing at all reports** — not as the
//!   answer to a write, which is why it is [`PrefsStore::unusable`]
//!   and not a [`StoreError`]. It is true before anything is
//!   attempted and stays true for the run, so a person hears it
//!   before they spend a choice on it rather than after the session
//!   ends. Two builds reach it: one with nowhere to keep preferences
//!   ([`Absent`]) and a native one launched where no config directory
//!   can be named.
//!
//! Every notice is returned, never logged: the caller decides whether
//! a person sees it, the same way every other refusal in this crate
//! is a value.
//!
//! Module kind: **vocabulary** — it names no driver type and no
//! `app`-only crate (`crates/viewer/README.md`, Module boundaries).

use std::path::PathBuf;

use pncad::quantity::{UnitDef, UnitQuantity, unit_by_symbol};

use crate::input::{self, InputMap};
use crate::props::Notation;
use crate::theme::Theme;

/// The TOML table appearance settings live under.
const APPEARANCE: &str = "appearance";
/// The TOML table input settings live under.
const KEYS: &str = "keys";
/// The TOML table file-dialog settings live under.
const FILES: &str = "files";
/// The TOML table the working notation lives under.
const NOTATION: &str = "notation";
/// The key naming the working length unit, by symbol.
const LENGTH: &str = "length";
/// The key naming the working angle unit, by symbol.
const ANGLE: &str = "angle";
/// The key naming a [`Theme`].
const THEME: &str = "theme";
/// The key naming an [`InputMap`] preset.
const PRESET: &str = "preset";
/// The key naming the directory the last file dialog returned a path
/// in.
const LAST_DIR: &str = "last_dir";

/// What a viewer remembers between runs.
///
/// Names, not values, wherever a registry exists to resolve one: the
/// file records *which* theme, which key preset and which units the
/// working notation reads in (by symbol, against `quantity::UNITS`),
/// and the registry says what each is. A palette copied into the preferences file would be a second
/// definition able to drift from the real one, and would freeze a
/// theme's colours at whatever they were the day it was written. The
/// one value here is [`Self::last_dir`], a directory — there is no
/// registry a directory could be named against, and it is a memory
/// of where a person went rather than a choice among alternatives.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Prefs {
    /// The chosen theme's name, or `None` to take the default.
    pub theme: Option<String>,
    /// The chosen input preset's name, or `None` for the default.
    pub keys: Option<String>,
    /// The directory the last file dialog opened from or saved to, or
    /// `None` while no dialog has returned a path. A memory, never a
    /// promise: the directory may be gone by the next run, and the
    /// dialog policy (`crate::frame::dialog_dir`) falls through it
    /// rather than refusing over it.
    pub last_dir: Option<PathBuf>,
    /// The working notation's length unit, by symbol (`mm`), or `None`
    /// for the default ([`Notation::DEFAULT`]).
    pub length_unit: Option<String>,
    /// The working notation's angle unit, by symbol (`deg`), or `None`
    /// for the default.
    pub angle_unit: Option<String>,
}

/// Something worth telling a person about a file that still loaded.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Notice {
    /// A key this viewer does not know. Carries the dotted path.
    UnknownKey(String),
    /// A key whose value is not the type it should be; the stated
    /// setting is ignored and the default stands.
    WrongType {
        /// The dotted path of the offending key.
        key: String,
        /// What this viewer expected to find there.
        expected: &'static str,
    },
    /// A theme name no longer in the registry.
    UnknownTheme(String),
    /// An input preset name no longer in the registry.
    UnknownPreset(String),
    /// A working-notation unit symbol that names no unit of the
    /// quantity its key is for.
    UnknownUnit {
        /// The quantity the key names a unit of: `length` or `angle`.
        quantity: &'static str,
        /// The symbol the file gave.
        symbol: String,
        /// The default's symbol, which stands instead.
        default: &'static str,
    },
}

impl std::fmt::Display for Notice {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::UnknownKey(key) => {
                write!(f, "preferences: unknown setting `{key}`, ignored")
            }
            Self::WrongType { key, expected } => {
                write!(f, "preferences: `{key}` should be {expected}; ignored")
            }
            Self::UnknownTheme(name) => write!(
                f,
                "preferences: no theme called `{name}`; using `{}`",
                Theme::DEFAULT.name
            ),
            Self::UnknownPreset(name) => {
                write!(
                    f,
                    "preferences: no input preset called `{name}`; using the default"
                )
            }
            Self::UnknownUnit {
                quantity,
                symbol,
                default,
            } => write!(
                f,
                "preferences: no {quantity} unit called `{symbol}`; using `{default}`"
            ),
        }
    }
}

/// A preferences document that could not be read at all.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PrefsError {
    /// The document is not TOML. Carries the parser's own message,
    /// which names the line.
    Syntax(String),
    /// The document parsed but its root is not a table.
    NotATable,
}

impl std::fmt::Display for PrefsError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Syntax(message) => write!(f, "preferences are not valid TOML: {message}"),
            Self::NotATable => write!(f, "preferences must be a TOML table"),
        }
    }
}

impl std::error::Error for PrefsError {}

impl Prefs {
    /// Read a preferences document.
    ///
    /// # Errors
    ///
    /// [`PrefsError`] when the text is not a TOML table at all —
    /// everything short of that is a [`Notice`] beside a usable value.
    pub fn from_toml(text: &str) -> Result<(Self, Vec<Notice>), PrefsError> {
        let table: toml::Table = text
            .parse()
            .map_err(|e: toml::de::Error| PrefsError::Syntax(e.message().to_owned()))?;
        let mut prefs = Self::default();
        let mut notices = Vec::new();
        for (key, value) in &table {
            match key.as_str() {
                APPEARANCE => {
                    [prefs.theme] = section(value, APPEARANCE, [THEME], &mut notices);
                }
                KEYS => {
                    [prefs.keys] = section(value, KEYS, [PRESET], &mut notices);
                }
                FILES => {
                    let [dir] = section(value, FILES, [LAST_DIR], &mut notices);
                    prefs.last_dir = dir.map(PathBuf::from);
                }
                NOTATION => {
                    [prefs.length_unit, prefs.angle_unit] =
                        section(value, NOTATION, [LENGTH, ANGLE], &mut notices);
                }
                other => notices.push(Notice::UnknownKey(other.to_owned())),
            }
        }
        Ok((prefs, notices))
    }

    /// Render these preferences as a TOML document.
    ///
    /// Hand-written rather than serialized, and the comments are why:
    /// this file's whole justification over an opaque blob is that a
    /// person can open it, so what it says about itself is part of
    /// the output. A `Serialize` derive would emit the keys and none
    /// of the sentences.
    pub fn to_toml(&self) -> String {
        let mut out = String::from(
            "# pncad viewer preferences.\n\
             #\n\
             # The theme and the key preset are NAMES, resolved against\n\
             # the viewer's own registries, and so are the notation's\n\
             # unit symbols — an unknown name is reported and the default\n\
             # stands. The last directory is a path, and\n\
             # one that has gone is passed over. Either way an old file\n\
             # never stops a new viewer opening.\n",
        );
        out.push_str(&format!("\n[{APPEARANCE}]\n"));
        out.push_str("# One of: ");
        let names: Vec<&str> = Theme::ALL.iter().map(|t| t.name).collect();
        out.push_str(&names.join(", "));
        out.push('\n');
        match &self.theme {
            Some(name) => out.push_str(&format!("{THEME} = {}\n", toml_string(name))),
            None => out.push_str(&format!("# {THEME} = \"{}\"\n", Theme::DEFAULT.name)),
        }
        out.push_str(&format!("\n[{KEYS}]\n"));
        out.push_str(
            "# Mouse bindings, by preset name. There is one preset today;\n\
             # a keyboard-binding vocabulary does not exist yet, so this\n\
             # reserves the door rather than offering a choice.\n",
        );
        match &self.keys {
            Some(name) => out.push_str(&format!("{PRESET} = {}\n", toml_string(name))),
            None => {
                let (default, _) = input::PRESETS[0];
                out.push_str(&format!("# {PRESET} = \"{default}\"\n"));
            }
        }
        out.push_str(&format!("\n[{FILES}]\n"));
        out.push_str(
            "# Where the last file dialog opened from or saved to. The next\n\
             # one opens there when no document says otherwise, or falls\n\
             # through to the launch directory if this one has gone.\n",
        );
        match self.last_dir.as_deref().map(std::path::Path::to_str) {
            Some(Some(dir)) => out.push_str(&format!("{LAST_DIR} = {}\n", toml_string(dir))),
            // The directory exists and cannot be spelled in a TOML
            // string. Said in the file rather than silently dropped,
            // and never rendered lossily: a path with a character
            // replaced is a different directory.
            Some(None) => out.push_str(&format!(
                "# {LAST_DIR} not kept: the directory's name is not UTF-8\n"
            )),
            None => out.push_str(&format!("# {LAST_DIR} = \"\"\n")),
        }
        out.push_str(&format!("\n[{NOTATION}]\n"));
        out.push_str(
            "# The working notation: the units a value nobody wrote reads\n\
             # in, and the creation forms write in. By symbol.\n",
        );
        for (key, unit, quantity, default) in [
            (
                LENGTH,
                &self.length_unit,
                UnitQuantity::Length,
                Notation::DEFAULT.length.symbol(),
            ),
            (
                ANGLE,
                &self.angle_unit,
                UnitQuantity::Angle,
                Notation::DEFAULT.angle.symbol(),
            ),
        ] {
            out.push_str("# One of: ");
            let symbols: Vec<&str> = quantity.units().map(|row| row.symbol()).collect();
            out.push_str(&symbols.join(", "));
            out.push('\n');
            match unit {
                Some(symbol) => out.push_str(&format!("{key} = {}\n", toml_string(symbol))),
                None => out.push_str(&format!("# {key} = \"{default}\"\n")),
            }
        }
        out
    }

    /// The theme these preferences name, with a notice if the name is
    /// not one the registry knows.
    pub fn resolve_theme(&self) -> (Theme, Option<Notice>) {
        match &self.theme {
            None => (Theme::DEFAULT, None),
            Some(name) => match Theme::by_name(name) {
                Some(theme) => (theme, None),
                None => (Theme::DEFAULT, Some(Notice::UnknownTheme(name.clone()))),
            },
        }
    }

    /// The working notation these preferences name, with a notice for
    /// each unit symbol that names no unit of its quantity — and that
    /// unit alone falls back to the default, as an unknown theme does.
    pub fn resolve_notation(&self) -> (Notation, Vec<Notice>) {
        let mut notation = Notation::DEFAULT;
        let mut notices = Vec::new();
        if let Some(symbol) = &self.length_unit {
            match unit_by_symbol(symbol).and_then(UnitDef::as_length) {
                Some(unit) => notation.length = unit,
                None => notices.push(Notice::UnknownUnit {
                    quantity: LENGTH,
                    symbol: symbol.clone(),
                    default: Notation::DEFAULT.length.symbol(),
                }),
            }
        }
        if let Some(symbol) = &self.angle_unit {
            match unit_by_symbol(symbol).and_then(UnitDef::as_angle) {
                Some(unit) => notation.angle = unit,
                None => notices.push(Notice::UnknownUnit {
                    quantity: ANGLE,
                    symbol: symbol.clone(),
                    default: Notation::DEFAULT.angle.symbol(),
                }),
            }
        }
        (notation, notices)
    }

    /// The input preset these preferences name, with a notice if the
    /// name is not one the registry knows.
    pub fn resolve_keys(&self) -> (InputMap, Option<Notice>) {
        match &self.keys {
            None => (InputMap::DEFAULT, None),
            Some(name) => match input::preset_by_name(name) {
                Some(map) => (map, None),
                None => (InputMap::DEFAULT, Some(Notice::UnknownPreset(name.clone()))),
            },
        }
    }
}

/// A value spelled as a TOML string by the TOML library, never by
/// hand: every value written here — a name read back from a file, a
/// directory a person chose — may hold a quote or a backslash, and a
/// bare `"{value}"` would write a document the parser refuses.
fn toml_string(value: &str) -> toml::Value {
    toml::Value::String(value.to_owned())
}

/// One `[section]` holding the string keys `wanted`, answered in that
/// order, reporting anything else it finds rather than refusing over
/// it.
fn section<const N: usize>(
    value: &toml::Value,
    section: &str,
    wanted: [&str; N],
    notices: &mut Vec<Notice>,
) -> [Option<String>; N] {
    let mut found = [const { None }; N];
    let Some(table) = value.as_table() else {
        notices.push(Notice::WrongType {
            key: section.to_owned(),
            expected: "a table",
        });
        return found;
    };
    for (key, value) in table {
        match wanted.iter().position(|wanted| wanted == key) {
            Some(at) => match value.as_str() {
                Some(name) => found[at] = Some(name.to_owned()),
                None => notices.push(Notice::WrongType {
                    key: format!("{section}.{key}"),
                    expected: "a string",
                }),
            },
            None => notices.push(Notice::UnknownKey(format!("{section}.{key}"))),
        }
    }
    found
}

/// Where a preferences document is kept.
///
/// **Two methods over a `String`, and nothing about a filesystem.**
/// The native store is a file; the browser's will be `localStorage`;
/// a store that cannot reach either is [`Absent`] and says so. See
/// this module's header for why the currency is the document rather
/// than a path.
pub trait PrefsStore {
    /// The stored document, or `None` where nothing has been saved.
    ///
    /// # Errors
    ///
    /// [`StoreError`] when the backing store exists but could not be
    /// read — which is not the same as nothing having been saved, and
    /// is why this is not simply `Option`.
    fn load(&self) -> Result<Option<String>, StoreError>;

    /// Replace the stored document.
    ///
    /// # Errors
    ///
    /// [`StoreError`] when the store could not be written.
    fn save(&self, document: &str) -> Result<(), StoreError>;

    /// **Why this store can hold nothing at all**, and `None` when it
    /// can hold something.
    ///
    /// A read of the store's own STATE, not the outcome of a write:
    /// it is decided when the store is built and answers the same on
    /// every frame of a run. A caller shows the difference between
    /// "not saved yet" and "cannot save here" — and it needs the
    /// store's own words to do it, which is why this hands back a
    /// [`Unusable`] rather than a bool. With a bool the only party
    /// able to say WHY was the store, and the only party with a
    /// person to say it to was the caller, so the sentence a reader
    /// saw had to be composed somewhere that did not know it.
    fn unusable(&self) -> Option<Unusable> {
        None
    }
}

/// A store that could not do what was asked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoreError {
    /// What was being attempted, for the message.
    pub doing: &'static str,
    /// The backing store's own words.
    pub because: String,
}

/// **Destructured rather than field-read**, so a field added to
/// [`StoreError`] is E0027 here rather than landing in a value whose
/// only public face is this sentence and going unsaid in it.
impl std::fmt::Display for StoreError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let Self { doing, because } = self;
        write!(f, "preferences: could not {doing} ({because})")
    }
}

impl std::error::Error for StoreError {}

/// **Why a store keeps nothing at all**, in the store's own words.
///
/// A [`StoreError`] is the outcome of a write that was attempted; this
/// is a standing fact about the store, true from the moment it is
/// built and answered the same on every frame of a run. Nothing has to
/// happen for it to be so, which is what makes it a read a reader
/// consults — `crate::frame::prefs_badge` is that read's one home in
/// the chrome.
///
/// **What is held is that the two renderings cannot DIVERGE**, not
/// that the condition has one spelling. The chrome shows these words
/// and [`Self::refusal`] renders them for a caller that asks such a
/// store to save anyway; `tests/prefs.rs`'s
/// `the_words_a_store_shows_and_the_words_it_refuses_with_are_one`
/// asserts the two are EQUAL, so a second, hand-written spelling reds
/// the moment it says something different — and stays green while it
/// says the same thing. Re-introducing an identical literal at a
/// `save` is not caught; that limit was measured rather than assumed.
/// **The words are a `String` and not a `&'static str`**, which costs
/// this type `Copy` and costs an allocation per frame in a build that
/// keeps nothing. The reason is what the field IS: the backing store's
/// own words, exactly as [`StoreError::because`] is, and a store need
/// not know them statically — a browser store refused by a privacy
/// mode is handed a message. [`crate::platform::ChooserBackend`]
/// answers the same question with the same polarity and stays `Copy`,
/// and is NOT the precedent for the words' type: it is a probe over a
/// closed three-value vocabulary whose one unusable arm has one fixed
/// sentence, so [`crate::platform::ChooserBackend::unusable`] hands
/// back a `&'static str`. That a store's words are its own is the
/// whole of this type.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unusable {
    /// The backing store's own words for why it can hold nothing.
    pub because: String,
}

/// **Destructured rather than field-read**, for [`StoreError`]'s
/// reason: a field added to [`Unusable`] is E0027 here rather than
/// being silently dropped from the sentence a reader sees.
/// [`Unusable::refusal`] destructures for the same reason, so a second
/// field breaks BOTH renderings rather than one — a guard over
/// `Display` alone would leave the refusal quietly saying less than
/// the badge, which is the divergence this type exists to prevent.
impl std::fmt::Display for Unusable {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let Self { because } = self;
        write!(f, "not kept in this session ({because})")
    }
}

impl Unusable {
    /// This standing fact as the refusal a `save` on such a store
    /// answers with.
    ///
    /// **The one place the words become an error.** A store that keeps
    /// nothing is asked nothing by this crate —
    /// [`crate::app::ViewerApp::remember_prefs`] reads
    /// [`PrefsStore::unusable`] and does not call `save` — but the
    /// trait's `save` is total and public, so it still owes an honest
    /// answer to a caller that did not ask first. Composing that answer
    /// here rather than at each impl is what stops it being a second,
    /// drifting statement of a condition the read already states.
    #[must_use]
    pub fn refusal(&self) -> StoreError {
        let Self { because } = self;
        StoreError {
            doing: "save preferences",
            because: because.clone(),
        }
    }

    /// This standing fact, from the store's own words.
    ///
    /// The one constructor, so a store that keeps nothing states a
    /// reason rather than repeating a shape.
    #[must_use]
    pub fn new(because: impl Into<String>) -> Self {
        Self {
            because: because.into(),
        }
    }
}

/// The store for a build with nowhere to keep preferences.
///
/// **Reports rather than pretends.** It says why it keeps nothing
/// ([`PrefsStore::unusable`]) and the chrome puts those words beside
/// the control they bear on, so a preference is never offered and then
/// silently dropped.
///
/// **Annotated, not disabled**, and that is where this parts company
/// with [`crate::platform::chooser_backend`]'s posture for Open…/Save As…. A file
/// dialog with no backend can do nothing at all, so the control is
/// disabled with a reason. The palette picker still works: the theme
/// applies to the screen on the frame it is chosen and only the
/// memory of it is lost, so refusing the switch would cost a reader
/// the part that works to protect the part that does not.
///
/// It is what the browser build uses until a `web_sys::Storage` store
/// is written.
#[derive(Debug, Clone, Copy, Default)]
pub struct Absent;

impl Absent {
    /// Why this store keeps nothing, in its own words — read by the
    /// chrome through [`PrefsStore::unusable`] and rendered into a
    /// refusal by [`Unusable::refusal`] for a caller that saves
    /// without asking.
    fn keeps_nothing() -> Unusable {
        Unusable::new("this build has nowhere to keep them")
    }
}

impl PrefsStore for Absent {
    fn load(&self) -> Result<Option<String>, StoreError> {
        Ok(None)
    }

    fn save(&self, _document: &str) -> Result<(), StoreError> {
        Err(Self::keeps_nothing().refusal())
    }

    fn unusable(&self) -> Option<Unusable> {
        Some(Self::keeps_nothing())
    }
}

/// The native store: one TOML file under the user's config directory.
#[cfg(not(target_family = "wasm"))]
pub mod file {
    use std::io::Write as _;
    use std::path::{Path, PathBuf};
    use std::sync::atomic::{AtomicU64, Ordering};

    use super::{PrefsStore, StoreError, Unusable};

    /// **What a file store's refusals say it was doing** — the
    /// [`StoreError::doing`] of each of its acts, so one store serves
    /// every viewer file and each refusal names its own.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub struct Doing {
        /// A read that failed.
        pub read: &'static str,
        /// A write that failed.
        pub write: &'static str,
        /// The file's directory not made.
        pub create_dir: &'static str,
    }

    /// The preferences file's acts.
    pub const PREFERENCES: Doing = Doing {
        read: "read preferences",
        write: "write preferences",
        create_dir: "create the preferences directory",
    };

    /// A viewer file: preferences ([`FileStore::new`]), or another the
    /// viewer keeps, such as a document's saved layout
    /// (`crate::layout`, [`FileStore::with_doing`]).
    #[derive(Debug, Clone)]
    pub struct FileStore {
        /// The document's path; `None` in an environment that names
        /// no config directory, which makes this store unusable
        /// rather than making it guess.
        path: Option<PathBuf>,
        /// What its refusals say it was doing.
        doing: Doing,
    }

    impl FileStore {
        /// A store at `path`, or an unusable one where the caller
        /// found no config directory.
        ///
        /// **The path is handed in, never discovered here.** Finding
        /// it means reading the environment, and every ambient read
        /// this crate performs lives in `crate::platform`
        /// (`crate::platform::prefs_path`) — the one-door rule
        /// `scripts/gates/no-ambient-env.sh` enforces. It also keeps this
        /// module a pure value over a document and a store, which is
        /// what lets the suite exercise the real read and write
        /// against a temporary path rather than a stand-in.
        #[must_use]
        pub fn new(path: Option<PathBuf>) -> Self {
            Self {
                path,
                doing: PREFERENCES,
            }
        }

        /// A store of another viewer file at `path`, whose refusals say
        /// `doing`.
        #[must_use]
        pub fn with_doing(path: PathBuf, doing: Doing) -> Self {
            Self {
                path: Some(path),
                doing,
            }
        }

        /// A store at an explicit path.
        #[must_use]
        pub fn at(path: PathBuf) -> Self {
            Self::new(Some(path))
        }

        /// The file this store writes, if it has one — carried into
        /// every refusal so a failure names what it could not write.
        #[must_use]
        pub fn path(&self) -> Option<&std::path::Path> {
            self.path.as_deref()
        }

        /// Why a store with no path keeps nothing, in its own words.
        ///
        /// A store states its own reason and nothing else states it:
        /// [`super::PrefsStore::unusable`] hands it to the chrome and
        /// [`Unusable::refusal`] renders it for a caller that saves
        /// without asking.
        fn keeps_nothing() -> Unusable {
            Unusable::new("no config directory in this environment")
        }
    }

    /// Writes `bytes` at `path` whole: into a temporary file in the
    /// same folder, flushed to disk, then renamed onto `path`. A write
    /// that fails at any step leaves the file there before as it was,
    /// and removes its temporary. Where `path` is a link to a file, the
    /// file it names is the one replaced, and the link stays.
    fn write_whole(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let target = match std::fs::canonicalize(path) {
            Ok(target) => target,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => path.to_path_buf(),
            Err(e) => return Err(e),
        };
        // Named apart from the target, whose own name may leave no room
        // for a longer one.
        let tmp = target.with_file_name(format!(
            ".pncad-{}.{}.tmp",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        let written = (|| {
            {
                // Closed at the block's end, before the rename.
                let mut file = std::fs::File::create(&tmp)?;
                file.write_all(bytes)?;
                file.sync_all()?;
            }
            std::fs::rename(&tmp, &target)
        })();
        if written.is_err() {
            // The write's own refusal is the one reported; removing the
            // temporary is owed besides.
            let _ = std::fs::remove_file(&tmp);
        }
        written
    }

    impl PrefsStore for FileStore {
        fn load(&self) -> Result<Option<String>, StoreError> {
            let Some(path) = &self.path else {
                return Ok(None);
            };
            match std::fs::read_to_string(path) {
                Ok(text) => Ok(Some(text)),
                // Never having saved is not a failure — it is the
                // ordinary state of a viewer someone just installed.
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
                Err(e) => Err(StoreError {
                    doing: self.doing.read,
                    because: format!("{}: {e}", path.display()),
                }),
            }
        }

        fn save(&self, document: &str) -> Result<(), StoreError> {
            let Some(path) = &self.path else {
                return Err(Self::keeps_nothing().refusal());
            };
            if let Some(parent) = path.parent() {
                std::fs::create_dir_all(parent).map_err(|e| StoreError {
                    doing: self.doing.create_dir,
                    because: e.to_string(),
                })?;
            }
            write_whole(path, document.as_bytes()).map_err(|e| StoreError {
                doing: self.doing.write,
                because: format!("{}: {e}", path.display()),
            })
        }

        fn unusable(&self) -> Option<Unusable> {
            self.path.is_none().then(Self::keeps_nothing)
        }
    }
}
