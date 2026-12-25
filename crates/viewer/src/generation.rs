//! A request's identity across the three seams, a monotone counter, and
//! the memos the session keeps: [`GenerationMemo`], one slot, and
//! [`RunMemo`], every key asked of one document and one run, both keyed
//! by it, and [`KeyedMemo`], whose key alone says when to ask again.
//!
//! **This module depends on nothing** — not the kernel, not another
//! module of this crate — and that is the whole reason it is a module
//! rather than a type inside one. [`Generation`] is what every seam
//! keys its answers by and what the session, the frame policies, the
//! pick index and the app all compare; sited inside either seam it
//! makes every one of those readers import a seam to name a counter,
//! and it made `evalseam` and `pickcache` import each other
//! (`crates/viewer/README.md`, *Module boundaries*).
//!
//! Module kind: **vocabulary** — it names no driver type and no
//! `app`-only crate (`crates/viewer/README.md`, Module boundaries).

/// A request's identity: a monotone counter minted by the session on
/// every submit, and compared by every seam.
///
/// Distinct from the shipped evaluation `Epoch`, which identifies the
/// RUN. This identifies the REQUEST, and the session mints a fresh one
/// for every submit — including a re-submit of an unchanged document
/// (`SessionOp::Reevaluate`). That is deliberately stricter than
/// "identifies the document version": a result may land only against
/// the request that asked for it, so a run canceled and then re-asked
/// can never have its abandoned answer accepted for the new ask.
///
/// The counter is not readable: every consumer compares generations
/// and none displays one, so `Debug` is the only door to the number.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Generation(u64);

impl Generation {
    /// The first generation.
    pub const FIRST: Self = Self(0);

    /// The next generation after this one.
    ///
    /// Saturating, not wrapping. A wrap would make a stale result
    /// compare equal to the current request — the one thing this type
    /// exists to prevent — so the arithmetic that cannot produce that
    /// failure is the one to write. The ceiling it saturates at is not
    /// reachable: [`Generation::FIRST`] is zero and this is the only
    /// way to advance one, so getting there is 2^64 submits.
    pub fn next(self) -> Self {
        Self(self.0.saturating_add(1))
    }
}

/// **A value derived once per generation and key, and kept**: one slot,
/// answered while both still match and derived again otherwise — what
/// the session keeps for a question the panes ask every frame of the
/// committed document alone (one that reads the landed run too is a
/// [`RunMemo`]'s). Behind a mutex because the panes ask through a
/// shared borrow.
pub struct GenerationMemo<K, V>(std::sync::Mutex<Option<(Generation, K, V)>>);

impl<K, V> Default for GenerationMemo<K, V> {
    fn default() -> Self {
        Self(std::sync::Mutex::new(None))
    }
}

impl<K: PartialEq + Clone, V: Clone> GenerationMemo<K, V> {
    /// The value last kept, of any generation, where `admits` its key:
    /// what a surface goes on showing until the next is derived, or
    /// while the document moves under a drag.
    pub fn last(&self, admits: impl FnOnce(&K) -> bool) -> Option<V> {
        self.0
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .as_ref()
            .filter(|(_, key, _)| admits(key))
            .map(|(_, _, value)| value.clone())
    }

    /// The value kept for `generation` and `key`, or `derive`'s, kept.
    pub fn get_or(&self, generation: Generation, key: &K, derive: impl FnOnce() -> V) -> V {
        let mut memo = self
            .0
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if let Some((at, kept, value)) = memo.as_ref()
            && *at == generation
            && kept == key
        {
            return value.clone();
        }
        let value = derive();
        *memo = Some((generation, key.clone(), value.clone()));
        value
    }
}

/// **A value derived once per key, and kept**: one slot, for a question
/// whose key says all it reads, so neither a document edited elsewhere nor
/// a run landing asks it again.
pub struct KeyedMemo<K, V>(std::sync::Mutex<Option<(K, V)>>);

impl<K, V> Default for KeyedMemo<K, V> {
    fn default() -> Self {
        Self(std::sync::Mutex::new(None))
    }
}

impl<K: PartialEq, V: Clone> KeyedMemo<K, V> {
    /// The value kept for `key`, or `derive`'s, kept.
    pub fn get_or(&self, key: K, derive: impl FnOnce() -> V) -> V {
        let mut memo = self
            .0
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if let Some((_, value)) = memo.as_ref().filter(|(kept, _)| *kept == key) {
            return value.clone();
        }
        let value = derive();
        *memo = Some((key, value.clone()));
        value
    }
}

/// **When a question was asked**: the document it was asked of, and the
/// run that had landed. A run lands generations after the document that
/// asked for it, so an answer read off both is told by both.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Moment {
    /// The shown document's generation.
    pub document: Generation,
    /// The landed run's, where one has landed.
    pub run: Option<Generation>,
}

/// What one moment answered, each value beside its key.
type Answers<K, V> = Vec<(K, V)>;

/// **Answers read off a run as well as a document**, every key asked at
/// one [`Moment`] kept: a run landing asks each again. What the moment
/// before answered is kept beside them, for a control to go on drawing
/// while its question has no answer yet ([`Self::last`]).
///
/// Keys are found by equality, and one moment holds them all: a key that
/// is a draft moving each frame belongs in a [`GenerationMemo`]. One that
/// moves by a click holds an answer a click.
pub struct RunMemo<K, V>(std::sync::Mutex<Kept<K, V>>);

struct Kept<K, V> {
    now: Option<(Moment, Answers<K, V>)>,
    before: Answers<K, V>,
}

impl<K, V> Default for RunMemo<K, V> {
    fn default() -> Self {
        Self(std::sync::Mutex::new(Kept {
            now: None,
            before: Vec::new(),
        }))
    }
}

impl<K: PartialEq + Clone, V: Clone> RunMemo<K, V> {
    /// The value kept for `moment` and `key`, or `derive`'s, kept.
    pub fn get_or(&self, moment: Moment, key: &K, derive: impl FnOnce() -> V) -> V {
        if let Some(value) = self.at(moment, key) {
            return value;
        }
        let value = derive();
        self.keep(moment, key.clone(), value.clone());
        value
    }

    /// The value kept for `moment` and `key`.
    pub fn at(&self, moment: Moment, key: &K) -> Option<V> {
        let kept = self.kept();
        let (_, answers) = kept.now.as_ref().filter(|(at, _)| *at == moment)?;
        answers
            .iter()
            .find(|(held, _)| held == key)
            .map(|(_, value)| value.clone())
    }

    /// `value` kept for `moment` and `key`: the first of a moment puts
    /// the answers of the one before beside it.
    pub fn keep(&self, moment: Moment, key: K, value: V) {
        let mut kept = self.kept();
        match kept.now.as_mut() {
            Some((at, answers)) if *at == moment => answers.push((key, value)),
            _ => {
                let gone = kept.now.replace((moment, vec![(key, value)]));
                kept.before = gone.map(|(_, answers)| answers).unwrap_or_default();
            }
        }
    }

    /// The last value kept for `key`, at the last moment asked or the one
    /// before it.
    pub fn last(&self, key: &K) -> Option<V> {
        let kept = self.kept();
        let now = kept.now.iter().flat_map(|(_, answers)| answers);
        now.chain(&kept.before)
            .find(|(held, _)| held == key)
            .map(|(_, value)| value.clone())
    }

    fn kept(&self) -> std::sync::MutexGuard<'_, Kept<K, V>> {
        self.0
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }
}

/// **An answer, and what it waits for**: a control draws it either way,
/// live only where it waits for nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Settled<V> {
    /// The answer: this moment's, or the last there was.
    pub answer: V,
    /// What this moment's answer waits for; `None` where `answer` is it.
    pub waits: Option<Waits>,
}

/// **What an answer read off a run waits for.**
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Waits {
    /// The run: the one landed is of an earlier document.
    Run,
    /// The trial of the act, which is running or queued.
    Trial,
}

impl Waits {
    /// The words a greyed control says it in.
    pub fn words(self) -> &'static str {
        match self {
            Self::Run => "the last change has not been evaluated yet",
            Self::Trial => "checking what this would do",
        }
    }
}
