//! **What a reader carries at a fit** ([`FitAllowance`]): the one home of
//! "a decision about the model read off a fit" (DL5.2), shared by the
//! spline joint gap, the trim side and the seam's sheet pick.

use geom_core::{Band, Real};

use super::Pcurve;

/// **The bound a fit's check gave, as a reader carries it** (DL5.2). A fit
/// ([`Pcurve::Fitted`]) is certified within its envelope of the carrier it
/// stands for, and its check decided that envelope within the zero
/// threshold of the band it was certified at (`envelope_verdict`). So a
/// point or a boundary read off a fit may lie that far from the one the
/// model states, and another admitted fit may lie that far the other way.
///
/// The band is the stored value's (DL5.3). Every stored row is certified
/// at the run's band, the one its readers are handed: the mint, the
/// carried rows, a split's children and a row read at rest each check at
/// the band of the pass that reads them, so the reader's band is the
/// stored value's. No reader is handed a row certified at another
/// band; one that is would read the row's own band, which its certificate
/// records, not its own.
///
/// Read only off the arm ([`FitAllowance::of_image`]), so a reader asks
/// the image what it is and no flag restates it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FitAllowance {
    /// The zero threshold the fit's envelope was decided within, in
    /// metres.
    pad: f64,
}

impl FitAllowance {
    /// The allowance of `image` read at `band`: `Some` for a fit, `None`
    /// for every stated image (a closed form or a stated net, whose
    /// reading is the model's own).
    #[must_use]
    pub fn of_image<T: Real>(image: &Pcurve<T>, band: Band) -> Option<Self> {
        matches!(image, Pcurve::Fitted(_)).then(|| Self::of(band))
    }

    /// The allowance of a fit certified at `band`.
    #[must_use]
    pub fn of(band: Band) -> Self {
        Self { pad: band.zero() }
    }

    /// **The allowance of one decision several fits can move**, from each
    /// one's own (`None` where that image is stated): their sum, since
    /// each may move the read by its own and all the same way; `None`
    /// where none is a fit's. The seam between two fits' faces
    /// (`classify_seam`), a fit's ring placed in a fit's trim and the
    /// joint two fits meet at each read two images in one decision, and
    /// this is the one way they combine them.
    #[must_use]
    pub fn together(each: impl IntoIterator<Item = Option<Self>>) -> Option<Self> {
        each.into_iter()
            .flatten()
            .reduce(|a, b| Self { pad: a.pad + b.pad })
    }

    /// **A band whose every verdict is a clearance**, read about a point
    /// a fit placed: both thresholds moved out by the pad
    /// ([`Band::padded`]), so "clear" is decided only where every admitted
    /// fit is clear. Right for a reader whose every decided answer is a
    /// clearance and whose in-band answer is a refusal (the trim side:
    /// `In` and `Out` are both "clear of the boundary past the band", and
    /// the boundary may lie the pad further).
    #[must_use]
    pub fn clearance_band(self, band: Band) -> Band {
        match band.padded(self.pad) {
            Ok(padded) => padded,
            Err(_) => unreachable!("a band's zero threshold is finite and non-negative"),
        }
    }

    /// **A band for a reader that decides a zero as well as a clearance**,
    /// read about a point a fit placed: the escalation moved out by the
    /// pad, so a positive verdict is every admitted fit's. A zero verdict
    /// would need the margin within the zero threshold less the pad, and
    /// the pad is that threshold, so no zero is every admitted fit's: the
    /// reader refuses one ([`FitAllowance::admits_zero`] answers `false`).
    #[must_use]
    pub fn positive_band(self, band: Band) -> Band {
        match Band::new(band.zero(), band.escalate() + self.pad) {
            Ok(padded) => padded,
            Err(_) => unreachable!("moving the escalation out keeps a band a band"),
        }
    }

    /// Whether a zero verdict read about a point a fit placed is every
    /// admitted fit's: never, the pad being the whole zero threshold
    /// ([`FitAllowance::positive_band`]).
    #[must_use]
    pub fn admits_zero(self) -> bool {
        false
    }
}
