fn main() { for p in [topo::RingPathRead::RingSide.erased(), topo::RingPathRead::RingTied.erased(), topo::ChordJoinRead::RingSide.erased()] { println!("{p} {:?}", topo::decision_words(p)); } }
