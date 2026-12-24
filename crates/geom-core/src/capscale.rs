//! **Scratch: the switch that scales every cap, and the recorders beside it.**
//!
//! Never merged. `CAP_SCALE=NUM/DEN` scales every [`Cap`] whose name
//! `CAP_ONLY` (comma separated, all if unset) holds; `CAP_LOG=<dir>` has each
//! process write a file of the calls of its doors and of what its caps spent.
//!
//! A line is `D door depth in out-kind out`, with `A`nswered, `R`efused; or
//! `C name cap spent`, the largest spent so far, written at each rise.

use core::fmt::{Debug, Write as _};
use core::sync::atomic::{AtomicU64, Ordering};
use std::cell::Cell;
use std::collections::HashSet;
use std::io::Write as _;
use std::sync::{Mutex, OnceLock};

/// A cap that the switch scales.
pub struct Cap {
    name: &'static str,
    stated: u64,
    scaled: OnceLock<u64>,
    most: AtomicU64,
}

fn factor() -> (u64, u64) {
    static F: OnceLock<(u64, u64)> = OnceLock::new();
    *F.get_or_init(|| {
        let Ok(s) = std::env::var("CAP_SCALE") else {
            return (1, 1);
        };
        let (n, d) = s.split_once('/').unwrap_or((&s, "1"));
        (n.parse().unwrap(), d.parse().unwrap())
    })
}

fn only() -> Option<&'static Vec<String>> {
    static O: OnceLock<Option<Vec<String>>> = OnceLock::new();
    O.get_or_init(|| {
        std::env::var("CAP_ONLY")
            .ok()
            .map(|s| s.split(',').map(str::to_owned).collect())
    })
    .as_ref()
}

impl Cap {
    /// A cap of `stated`, by its name.
    pub const fn new(name: &'static str, stated: u64) -> Self {
        Self {
            name,
            stated,
            scaled: OnceLock::new(),
            most: AtomicU64::new(0),
        }
    }

    /// The cap at the run's factor.
    pub fn get(&self) -> u64 {
        *self.scaled.get_or_init(|| {
            let (n, d) = factor();
            if only().is_some_and(|o| !o.iter().any(|x| x == self.name)) {
                return self.stated;
            }
            (self.stated.saturating_mul(n) / d).max(1)
        })
    }

    /// `spent` of the cap was spent by one question.
    pub fn spent(&self, spent: u64) {
        let before = self.most.fetch_max(spent, Ordering::Relaxed);
        if spent > before && 32 * spent / self.get().max(1) > 32 * before / self.get().max(1)
            || before == 0 && spent > 0
        {
            line(&format!("C {} {} {}\n", self.name, self.get(), spent));
        }
    }

    /// `it`, each step taken recorded.
    pub fn along<I: Iterator>(&'static self, it: I) -> impl Iterator<Item = I::Item> {
        let mut n = 0;
        it.inspect(move |_| {
            n += 1;
            self.spent(n);
        })
    }

    /// `x`, a count compared with the cap, recorded.
    pub fn see<N: Count>(&self, x: N) -> N {
        self.spent(x.count());
        x
    }
}

impl PartialEq for Cap {
    fn eq(&self, o: &Self) -> bool {
        core::ptr::eq(self, o)
    }
}
impl Eq for Cap {}
impl Debug for Cap {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(self.name)
    }
}

/// A count that a loop compares with its cap.
pub trait Count: Copy {
    /// It, as the caps count.
    fn count(self) -> u64;
}
macro_rules! counts { ($($t:ty),*) => { $(impl Count for $t { #[allow(clippy::cast_sign_loss, clippy::cast_lossless, trivial_numeric_casts)] fn count(self) -> u64 { self.max(0) as u64 } })* } }
impl Count for f64 { #[allow(clippy::cast_sign_loss, clippy::cast_possible_truncation)] fn count(self) -> u64 { self.max(0.0) as u64 } }
counts!(u8, u16, u32, u64, usize, i32, i64);

fn line(s: &str) {
    static F: OnceLock<Option<Mutex<(std::fs::File, HashSet<u64>)>>> = OnceLock::new();
    let f = F.get_or_init(|| {
        let dir = std::env::var("CAP_LOG").ok()?;
        let args: Vec<String> = std::env::args().collect();
        let mut f = std::fs::OpenOptions::new()
            .append(true)
            .create(true)
            .open(format!("{dir}/{}", std::process::id()))
            .ok()?;
        // nextest: `<binary> --exact <test> --nocapture`.
        let test = args.iter().skip(1).find(|a| !a.starts_with('-'));
        writeln!(
            f,
            "T {} {}",
            std::env::var("NEXTEST_BINARY_ID").unwrap_or_default(),
            test.map_or("?", |s| s)
        )
        .ok()?;
        Some(Mutex::new((f, HashSet::new())))
    });
    if let Some(f) = f {
        let mut f = f
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let mut h = Digest::default();
        let _ = h.write_str(s);
        if f.1.insert(h.0) {
            let _ = f.0.write_all(s.as_bytes());
        }
    }
}

/// Whether the doors record.
pub fn on() -> bool {
    static O: OnceLock<bool> = OnceLock::new();
    *O.get_or_init(|| std::env::var_os("CAP_LOG").is_some())
}

/// FNV over what `Debug` writes: a float's shortest round-trip figures are
/// its bits.
pub struct Digest(u64);

impl Default for Digest {
    fn default() -> Self {
        Self(0xcbf2_9ce4_8422_2325)
    }
}

impl core::fmt::Write for Digest {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        for b in s.bytes() {
            self.0 = (self.0 ^ u64::from(b)).wrapping_mul(0x0000_0100_0000_01b3);
        }
        Ok(())
    }
}

/// The digest of a value's figures.
pub fn digest(x: &dyn Debug) -> u64 {
    let mut h = Digest::default();
    let _ = write!(h, "{x:?}");
    h.0
}

thread_local! {
    static DEPTH: Cell<u32> = const { Cell::new(0) };
}

/// A door's call, from its inputs to its outcome.
pub struct Call {
    door: &'static str,
    input: u64,
    depth: u32,
}

/// Opens a call of `door` on `input`. A symbolic scalar's names are the
/// session's, so its calls are not recorded.
pub fn enter<T: ?Sized>(door: &'static str, input: &dyn Debug) -> Option<Call> {
    if !on() {
        return None;
    }
    let mut h = Digest::default();
    let _ = write!(h, "{}|{input:?}", core::any::type_name::<T>());
    let depth = DEPTH.replace(DEPTH.get() + 1);
    Some(Call {
        door,
        input: h.0,
        depth,
    })
}

impl Call {
    /// The call's outcome.
    pub fn leave(self, answered: bool, out: &dyn Debug) {
        let kind = if answered { 'A' } else { 'R' };
        line(&format!(
            "D {} {} {:016x} {kind} {:016x}\n",
            self.door,
            self.depth,
            self.input,
            digest(out)
        ));
        if let Ok(want) = std::env::var("CAP_SHOW")
            && u64::from_str_radix(&want, 16) == Ok(self.input)
        {
            eprintln!("CAP_SHOW {} {kind} {out:#?}", self.door);
        }
    }
}

impl Drop for Call {
    fn drop(&mut self) {
        DEPTH.set(DEPTH.get().saturating_sub(1));
    }
}
