//! A request's identity across the three seams, a monotone counter, and
//! the memos the session keys by it: [`GenerationMemo`], one slot, and
//! [`GenerationMap`], every key asked this generation, and [`RunMemo`],
//! every key asked of one document and one run.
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
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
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

/// **Values derived once per generation and key, every key kept**: a
/// [`GenerationMemo`] for a question several rows of one frame ask under
/// different keys, which one slot would answer by deriving each again
/// every frame. A new generation clears every key, so it holds one
/// value per key asked since the document last changed: a memo whose key
/// is a draft that moves each frame within one generation (a bundle, a
/// proposal) keeps one slot instead.
pub struct GenerationMap<K, V>(
    std::sync::Mutex<Option<(Generation, std::collections::BTreeMap<K, V>)>>,
);

impl<K, V> Default for GenerationMap<K, V> {
    fn default() -> Self {
        Self(std::sync::Mutex::new(None))
    }
}

impl<K: Ord + Clone, V: Clone> GenerationMap<K, V> {
    /// The value kept for `generation` and `key`, or `derive`'s, kept.
    pub fn get_or(&self, generation: Generation, key: &K, derive: impl FnOnce() -> V) -> V {
        let mut memo = self
            .0
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let kept = match memo.as_mut() {
            Some((at, kept)) if *at == generation => kept,
            _ => {
                &mut memo
                    .insert((generation, std::collections::BTreeMap::new()))
                    .1
            }
        };
        kept.entry(key.clone()).or_insert_with(derive).clone()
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
/// is a draft moving each frame belongs in a [`GenerationMemo`].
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
        let mut kept = self.kept();
        match kept.now.as_ref() {
            Some((at, answers)) if *at == moment => {
                if let Some((_, value)) = answers.iter().find(|(held, _)| held == key) {
                    return value.clone();
                }
            }
            _ => {
                let gone = kept.now.replace((moment, Vec::new()));
                kept.before = gone.map(|(_, answers)| answers).unwrap_or_default();
            }
        }
        let value = derive();
        if let Some((_, answers)) = kept.now.as_mut() {
            answers.push((key.clone(), value.clone()));
        }
        value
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

/// **An answer, and whether it is the shown document's**: a control draws
/// it either way, live only where it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Settled<V> {
    /// The answer.
    pub answer: V,
    /// `false` while the run it reads is of an earlier document, and
    /// `answer` is the last one there was.
    pub settled: bool,
}
