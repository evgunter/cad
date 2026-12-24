//! **The saved layout**: where a document's pictures are drawn,
//! kept beside the document file so a layout outlives the session
//! (IDENTITY DI5: "a free-move may write display metadata … viewer data
//! outside the canonical bytes, never hashed into a `ContentPin` and
//! never read by evaluation").
//!
//! # A file beside the document, not a section of it
//!
//! The layout of `part.pncad` is `part.pncad.layout` ([`path_of`]), a
//! file of its own that only the viewer reads or writes. The document
//! file is the document's state and nothing else (GQ3: its id and its
//! current snapshot; history that outlives a session is a separate
//! store "which the document file never depends on"), so the layout is
//! not a section of it either: the bytes a save writes into the
//! document file are the same with a layout or without one, a document
//! written through the API carries none, and the store's scan, which
//! reads `*.pncad` files alone, never sees it. The canonical bytes and
//! the content pin are a function of the document value
//! (`pncad::document::canonical_bytes`), which a layout never enters.
//!
//! A document written through the API or `crate::docio` over a file
//! the viewer saved leaves that file's layout in place. An open then
//! restores it as it restores any layout: each frame whose space the
//! document still shows with its witness standing in it, or whose free
//! profile it still holds as one, and every other frame dropped and said
//! ([`crate::display::DisplayState::restore`]).
//!
//! # What it holds
//!
//! The document it was written for, by id, and every committed display
//! frame of the session that wrote it ([`SavedFrame`]): the picture the
//! frame is keyed by (DI5) — a space, or a free profile — and the frame.
//! A space's carries a **witness** — a node the saving document drew in
//! that space. The witness is what says the space an id names in the
//! opened document is the space the frame was drawn for: a space id is
//! minted from the document's chain, and an undo followed by another
//! action mints the same id for another space. A free profile's carries
//! none: a node id names one authored node across history (IDENTITY
//! DI1). Each also carries how the saving document said the space or
//! the profile, and the witness, so a frame the opened document cannot
//! hold is said by the names it last had rather than by a bare id. A free-move in flight, a
//! hide and a show are not held: they are session state (G3).
//!
//! A frame is held by its `origin`, its `axis` (where it takes `z`) and
//! its `reference` (where it takes `x`), and read through the door every
//! stated placement is built by
//! ([`RigidMotion::from_axis_and_reference`]), so whatever numbers the
//! file holds, what is read is a rigid motion or a refusal. A layout
//! written by the frame's columns is an older viewer's: each of its
//! frames is skipped and reported.
//!
//! The two directions are written on a grid coarser than the door's
//! rounding (`stated`), so a frame read from a layout is written
//! back in the same numbers: opening and saving over and over moves
//! nothing.
//!
//! # One posture with the preferences file
//!
//! The file is TOML, read through the same dynamic door as the
//! preferences (`crate::prefs`) and kept through the same store
//! (`crate::prefs::file::FileStore`): a missing file is `None`, and a
//! file there that cannot be read is a [`StoreError`]. It is read by the
//! posture the preferences are, for the same reason — viewers of
//! different ages read it, and it holds no work: a key this viewer does
//! not know is reported and the rest applies, and a frame it cannot read
//! (a malformed id or coordinate, a frame on the world, directions
//! that state no frame, two frames for one picture) is skipped and reported while the
//! others apply ([`Skipped`]). A file that is not TOML, or names no
//! document, applies nothing and is reported ([`LayoutFault`]). None of
//! it refuses the open: the document file never depends on its layout.
//!
//! Module kind: **vocabulary** — it names no driver type and no
//! `app`-only crate (`crates/viewer/README.md`, Module boundaries).

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use pncad::document::{DocumentId, MintId, RecipeNodeId, VarId};
use pncad::geom_core::{Band, Point3, RigidMotion, Vec3};

use crate::display::{FrameKey, MovedBy, Unrestored};
use crate::prefs::{PrefsStore, StoreError};

/// The suffix a layout's file name adds to its document's.
pub const LAYOUT_SUFFIX: &str = ".layout";

/// **The layout file of the document at `doc_path`**: the document's
/// own file name with [`LAYOUT_SUFFIX`] after it, in the same folder.
pub fn path_of(doc_path: &Path) -> PathBuf {
    let mut name = doc_path.as_os_str().to_owned();
    name.push(LAYOUT_SUFFIX);
    PathBuf::from(name)
}

/// **The store a layout is kept in**: the viewer's file store over
/// [`path_of`], whose refusals say it was a layout.
#[cfg(not(target_family = "wasm"))]
pub fn store(doc_path: &Path) -> impl PrefsStore {
    crate::prefs::file::FileStore::with_doing(
        path_of(doc_path),
        crate::prefs::file::Doing {
            read: "read the saved layout",
            write: "write the saved layout",
            create_dir: "create the saved layout's directory",
        },
    )
}

/// **The store a layout is kept in**: none in a build with no
/// filesystem, which says so on a write. No document path reaches it
/// there, since `crate::docio` reads and writes none.
#[cfg(target_family = "wasm")]
pub fn store(_doc_path: &Path) -> impl PrefsStore {
    crate::prefs::Absent
}

/// **One saved display frame**: the picture it is keyed by, the frame,
/// and how the saving document said the picture.
#[derive(Debug, Clone)]
pub struct SavedFrame {
    /// The picture the frame draws (DI5: a frame is keyed by its
    /// picture).
    pub key: SavedKey,
    /// The frame.
    pub frame: pncad::geom_core::RigidMotion<f64>,
    /// How the saving document said the space or the profile.
    pub said: String,
    /// Who wrote it. The file marks an insert's; a frame with no mark is
    /// a person's.
    pub by: MovedBy,
}

/// Two saved frames are one where every part is, the frame bit for bit.
impl PartialEq for SavedFrame {
    fn eq(&self, other: &Self) -> bool {
        let Self {
            key,
            frame,
            said,
            by,
        } = self;
        *key == other.key && frame.bit_eq(&other.frame) && *said == other.said && *by == other.by
    }
}

/// **The picture a saved frame is keyed by**, with what the opened
/// document is asked to tell it is the same one
/// ([`crate::display::DisplayState::restore`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SavedKey {
    /// A space, and the witness that it is the one the frame was drawn
    /// for.
    Space {
        /// The space.
        space: VarId,
        /// A node the saving document drew in `space`
        /// ([`crate::display::DisplayState::saved_frames`]).
        witness: RecipeNodeId,
        /// How the saving document said the witness.
        witness_said: String,
    },
    /// A free profile, by its node: its own witness (IDENTITY DI1).
    Profile(RecipeNodeId),
}

impl SavedKey {
    /// The key a held frame is kept under.
    pub fn frame_key(&self) -> FrameKey {
        match self {
            Self::Space { space, .. } => FrameKey::Space(*space),
            Self::Profile(node) => FrameKey::Profile(*node),
        }
    }
}

/// **A document's saved layout**: the document it was written for and
/// its frames, at most one per picture.
#[derive(Debug, Clone, PartialEq)]
pub struct Layout {
    /// The document the layout was written for.
    pub document: DocumentId,
    /// The frames, in key order.
    pub frames: Vec<SavedFrame>,
}

/// **Part of a layout this viewer did not apply**, and why; the rest of
/// the layout applies.
#[derive(Debug, Clone, PartialEq)]
pub enum Skipped {
    /// A key this viewer does not know, by its dotted path.
    UnknownKey(String),
    /// A frame this viewer cannot read, by its place in the file.
    Frame {
        /// Its index in the file's `frame` array.
        index: usize,
        /// What is wrong with it.
        why: String,
    },
}

impl core::fmt::Display for Skipped {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::UnknownKey(key) => write!(
                f,
                "the saved layout holds a key this viewer does not know, `{key}`, which is \
                 ignored"
            ),
            Self::Frame { index, why } => write!(
                f,
                "saved frame {index} is not read ({why}), so what it moved is drawn at \
                 the identity"
            ),
        }
    }
}

/// **Why a layout as a whole was not read or not written**, said beside
/// an open or a save that otherwise went through.
#[derive(Debug, Clone, PartialEq)]
pub enum LayoutFault {
    /// The layout file is there and could not be read.
    Read(StoreError),
    /// The layout file is not TOML, or names no document.
    Unreadable {
        /// The layout file.
        path: PathBuf,
        /// What is wrong with it.
        message: String,
    },
    /// The layout was written for another document than the one opened.
    OtherDocument {
        /// The layout file.
        path: PathBuf,
        /// The document it names.
        layout: DocumentId,
        /// The document opened.
        document: DocumentId,
    },
    /// The document was saved and its layout could not be written.
    Write(StoreError),
}

impl core::fmt::Display for LayoutFault {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Read(StoreError { doing, because }) => write!(
                f,
                "could not {doing} ({because}), so every space is drawn at the identity"
            ),
            Self::Unreadable { path, message } => write!(
                f,
                "the saved layout {} is not one this viewer reads ({message}), so every space \
                 is drawn at the identity",
                path.display()
            ),
            Self::OtherDocument {
                path,
                layout,
                document,
            } => write!(
                f,
                "the saved layout {} is of document {layout}, not of the opened document \
                 {document}, so every space is drawn at the identity",
                path.display()
            ),
            Self::Write(StoreError { doing, because }) => write!(
                f,
                "the document was saved, and could not {doing} ({because}). Any layout saved \
                 there before is left as it was, and a reopen draws by it"
            ),
        }
    }
}

impl core::error::Error for LayoutFault {}

/// **What a saved layout came to** on an open or a save — the news
/// [`crate::session::OpOutcome::layout`] carries to the chrome. Empty
/// on every other operation, and on an open or a save whose layout went
/// through whole (or that had none).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LayoutReport {
    /// Saved frames the opened document cannot hold, each with why
    /// ([`crate::display::DisplayState::restore`]).
    pub dropped: Vec<Unrestored>,
    /// Keys and frames of the layout this viewer did not read.
    pub skipped: Vec<Skipped>,
    /// The layout as a whole not read or not written.
    pub fault: Option<LayoutFault>,
}

impl Layout {
    /// The layout as the text its file holds: TOML, the document id and
    /// each id in the document format's own spelling
    /// ([`DocumentId::hex`], `MintId`'s `Display`), each frame's
    /// origin, axis and reference as floats, which the TOML writer spells
    /// so they read back bit for bit.
    pub fn to_text(&self) -> String {
        let text = |value: String| toml::Value::String(value);
        let floats = |values: &[f64]| {
            toml::Value::Array(values.iter().map(|&v| toml::Value::Float(v)).collect())
        };
        let frames = self
            .frames
            .iter()
            .map(|saved| {
                // In the order a space's frame has always been written:
                // its key, the frame, then how the key was said.
                let mut entry = toml::Table::new();
                let said = match &saved.key {
                    SavedKey::Space {
                        space,
                        witness,
                        witness_said,
                    } => {
                        entry.insert("space".into(), text(space.0.to_string()));
                        entry.insert("witness".into(), text(witness.0.to_string()));
                        vec![
                            ("space_said", saved.said.clone()),
                            ("witness_said", witness_said.clone()),
                        ]
                    }
                    SavedKey::Profile(node) => {
                        entry.insert("profile".into(), text(node.0.to_string()));
                        vec![("profile_said", saved.said.clone())]
                    }
                };
                let (axis, reference) = stated(&saved.frame);
                entry.insert("origin".into(), floats(&saved.frame.origin().to_array()));
                entry.insert("axis".into(), floats(&axis));
                entry.insert("reference".into(), floats(&reference));
                if saved.by == MovedBy::Insert {
                    entry.insert(PLACED.into(), toml::Value::Boolean(true));
                }
                for (key, value) in said {
                    entry.insert(key.into(), text(value));
                }
                toml::Value::Table(entry)
            })
            .collect();
        let mut top = toml::Table::new();
        top.insert("document".into(), text(self.document.hex()));
        top.insert("frame".into(), toml::Value::Array(frames));
        top.to_string()
    }

    /// **The layout `text` spells**, and what of it this viewer skipped
    /// (module docs: a key it does not know, a frame it cannot read —
    /// every frame of a picture given two — each skipped and reported,
    /// the rest applied).
    ///
    /// # Errors
    ///
    /// Text that is not TOML or names no document, as the sentence
    /// [`LayoutFault::Unreadable`] carries.
    pub fn parse(text: &str) -> Result<(Self, Vec<Skipped>), String> {
        let top: toml::Table = text
            .parse()
            .map_err(|error: toml::de::Error| error.message().to_owned())?;
        let mut skipped: Vec<Skipped> = top
            .keys()
            .filter(|key| !["document", "frame"].contains(&key.as_str()))
            .map(|key| Skipped::UnknownKey(key.clone()))
            .collect();
        let document = string(&top, "document")
            .ok()
            .and_then(DocumentId::parse_hex)
            .ok_or("it names no document by `document`")?;
        let raw: &[toml::Value] = match top.get("frame") {
            None => &[],
            Some(toml::Value::Array(raw)) => raw,
            Some(_) => {
                skipped.push(Skipped::Frame {
                    index: 0,
                    why: "`frame` is not an array of tables".into(),
                });
                &[]
            }
        };
        let mut read = Vec::new();
        for (index, entry) in raw.iter().enumerate() {
            match saved_frame(entry, index, &mut skipped) {
                Ok(saved) => read.push((index, saved)),
                Err(why) => skipped.push(Skipped::Frame { index, why }),
            }
        }
        let mut per_key: BTreeMap<FrameKey, usize> = BTreeMap::new();
        for (_, saved) in &read {
            *per_key.entry(saved.key.frame_key()).or_default() += 1;
        }
        let mut frames = Vec::with_capacity(read.len());
        for (index, saved) in read {
            if per_key
                .get(&saved.key.frame_key())
                .is_some_and(|&count| count > 1)
            {
                skipped.push(Skipped::Frame {
                    index,
                    why: format!("the layout gives {} another frame too", saved.said),
                });
            } else {
                frames.push(saved);
            }
        }
        frames.sort_by_key(|saved| saved.key.frame_key());
        Ok((Self { document, frames }, skipped))
    }
}

/// The keys a space's saved frame is written with, besides the frame's.
const SPACE_KEYS: [&str; 4] = ["space", "witness", "space_said", "witness_said"];

/// The keys a free profile's saved frame is written with, besides the
/// frame's.
const PROFILE_KEYS: [&str; 2] = ["profile", "profile_said"];

/// The keys every saved frame is written with.
const FRAME_KEYS: [&str; 4] = ["origin", "axis", "reference", PLACED];

/// The steps to one in the grid a saved direction is written on, `2⁴⁸`:
/// half a step is sixteen units of roundoff, and what the door returns
/// of a written direction stands a few off it.
const DIRECTION_STEPS: f64 = (1_u64 << 48) as f64;

/// **The axis and the reference a frame is written by**: each a
/// direction over its largest entry, so the pair is four ratios on the
/// grid of [`DIRECTION_STEPS`]. The reference is the frame's `x` slid
/// along the axis until its entry where the axis is largest is zero,
/// which the door's projection undoes. Reading the pair and writing what
/// was read gives the same pair, which the frame's own columns do not:
/// each reading projects the reference's last places off the axis again.
fn stated(frame: &RigidMotion<f64>) -> ([f64; 3], [f64; 3]) {
    let largest = |v: [f64; 3]| (0..3).fold(0, |k, i| if v[i].abs() > v[k].abs() { i } else { k });
    let on_the_grid = |v: [f64; 3]| {
        let top = v[largest(v)].abs();
        // The sum folds a negative zero into zero.
        v.map(|x| (x / top * DIRECTION_STEPS).round() / DIRECTION_STEPS + 0.0)
    };
    let (w, u) = (frame.w().get().to_array(), frame.u().get().to_array());
    let k = largest(w);
    let slide = u[k] / w[k];
    let slid = core::array::from_fn(|i| if i == k { 0.0 } else { u[i] - slide * w[i] });
    (on_the_grid(w), on_the_grid(slid))
}

/// What a saved frame's axis is called where its reading refuses.
const SAVED_AXIS: &str = "saved frame's axis";

/// The key that marks a frame an insert wrote, `true` where it is there.
const PLACED: &str = "placed_by_insert";

/// One entry of a layout's `frame` array, or why it is not read; a key
/// it does not know goes on `skipped` and the entry still reads.
fn saved_frame(
    entry: &toml::Value,
    index: usize,
    skipped: &mut Vec<Skipped>,
) -> Result<SavedFrame, String> {
    let toml::Value::Table(entry) = entry else {
        return Err("not a table".into());
    };
    if entry.contains_key("columns") {
        return Err("it is written by its columns, as an older viewer wrote it".into());
    }
    skipped.extend(
        entry
            .keys()
            .filter(|key| {
                ![&FRAME_KEYS[..], &SPACE_KEYS[..], &PROFILE_KEYS[..]]
                    .iter()
                    .any(|keys| keys.contains(&key.as_str()))
            })
            .map(|key| Skipped::UnknownKey(format!("frame.{index}.{key}"))),
    );
    let written = |key: &'static str| {
        let value = entry.get(key).ok_or(format!("missing `{key}`"))?;
        floats(value, key)
    };
    let origin = Point3::from_array(written("origin")?);
    let axis = Vec3::from_array(written("axis")?);
    let reference = Vec3::from_array(written("reference")?);
    // One frame is one picture's: a key of the other arm's is a frame
    // that names two.
    let holds = |keys: &[&'static str]| keys.iter().find(|key| entry.contains_key(**key)).copied();
    if let (Some(space), Some(profile)) = (holds(&SPACE_KEYS), holds(&PROFILE_KEYS)) {
        return Err(format!("it carries both `{space}` and `{profile}`"));
    }
    let (key, said) = match (entry.contains_key("space"), entry.contains_key("profile")) {
        (true, false) => {
            let space = VarId(id(entry, "space")?);
            if space == VarId::WORLD {
                return Err("a frame on the world, which no gesture writes".into());
            }
            let key = SavedKey::Space {
                space,
                witness: RecipeNodeId(id(entry, "witness")?),
                witness_said: string(entry, "witness_said")?.to_owned(),
            };
            (key, string(entry, "space_said")?)
        }
        (false, true) => (
            SavedKey::Profile(RecipeNodeId(id(entry, "profile")?)),
            string(entry, "profile_said")?,
        ),
        _ => return Err("it names neither one `space` nor one `profile`".into()),
    };
    let frame =
        RigidMotion::from_axis_and_reference(origin, axis, reference, SAVED_AXIS, Band::least())
            .map_err(|error| error.to_string())?;
    let by = match entry.get(PLACED) {
        None | Some(toml::Value::Boolean(false)) => MovedBy::Person,
        Some(toml::Value::Boolean(true)) => MovedBy::Insert,
        Some(_) => return Err(format!("`{PLACED}` is not true or false")),
    };
    Ok(SavedFrame {
        key,
        frame,
        said: said.to_owned(),
        by,
    })
}

/// The string at `key` of `table`.
fn string<'a>(table: &'a toml::Table, key: &str) -> Result<&'a str, String> {
    match table.get(key) {
        Some(toml::Value::String(text)) => Ok(text),
        _ => Err(format!("missing `{key}`, a string")),
    }
}

/// The id at `key` of `table`, in the document format's spelling.
fn id(table: &toml::Table, key: &str) -> Result<MintId, String> {
    MintId::parse(string(table, key)?).ok_or_else(|| format!("`{key}` is not an id"))
}

/// Three floats, the shape of a frame's origin or of a direction.
fn floats(value: &toml::Value, key: &str) -> Result<[f64; 3], String> {
    let bad = || format!("`{key}` holds something other than three floats");
    let toml::Value::Array(values) = value else {
        return Err(bad());
    };
    let [
        toml::Value::Float(x),
        toml::Value::Float(y),
        toml::Value::Float(z),
    ] = values.as_slice()
    else {
        return Err(bad());
    };
    Ok([*x, *y, *z])
}

/// **The layout saved beside the document at `doc_path`**, and what of
/// it was skipped, or `None` when there is none — a document drawn at
/// the identity, which is no fault.
///
/// # Errors
///
/// [`LayoutFault::Read`] and [`LayoutFault::Unreadable`].
pub fn read(doc_path: &Path) -> Result<Option<(Layout, Vec<Skipped>)>, LayoutFault> {
    let Some(text) = store(doc_path).load().map_err(LayoutFault::Read)? else {
        return Ok(None);
    };
    Layout::parse(&text)
        .map(Some)
        .map_err(|message| LayoutFault::Unreadable {
            path: path_of(doc_path),
            message,
        })
}

/// **Write `layout` beside the document at `doc_path`.** A layout with
/// no frame is written only over one already there, so a layout from an
/// earlier save cannot draw the document by frames its session no
/// longer holds, and a document never given a frame gets no file.
///
/// # Errors
///
/// [`LayoutFault::Write`]; the file there before, if any, is left as it
/// was.
pub fn write(doc_path: &Path, layout: &Layout) -> Result<(), LayoutFault> {
    let store = store(doc_path);
    if layout.frames.is_empty() && matches!(store.load(), Ok(None)) {
        return Ok(());
    }
    store.save(&layout.to_text()).map_err(LayoutFault::Write)
}
