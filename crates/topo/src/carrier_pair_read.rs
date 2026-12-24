//! **What the face-pair door decides** ([`CarrierPairRead`]): the names of
//! its readings of a face against the other face's carrier, at topo's root
//! because the split, the census and the readers outside topo match on them
//! as well as the door ([`crate::boolean::carrier_pair_decided`]).

geom_core::decisions! {
    /// What the face-pair door decides of a face against the other face's
    /// carrier, and of the points that it looks for inside a face.
    pub enum CarrierPairRead {
        /// Every point of the face lies on the carrier.
        EveryPoint,
        /// Every point of the face stands clear of the carrier.
        EveryFloor,
        /// A point known on the face stands clear of the carrier.
        SomePoint,
        /// A candidate for a point inside a plane face lies on that face's
        /// own plane. A curved face's candidate is placed under the
        /// placement door's own names.
        InsidePoint,
    }
}
