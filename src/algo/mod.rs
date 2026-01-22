use crate::{BitGrid, Rect};

mod bitset;
#[cfg(feature = "simd")]
mod bitset_simd;
mod naive;
mod runlength;

#[derive(Debug, Clone, Copy)]
pub enum AlgoKind {
    Naive,
    RunLength,
    Bitset,
    #[cfg(feature = "simd")]
    BitsetSimd,
}

impl AlgoKind {
    pub fn find(&self, g: &BitGrid) -> Option<Rect> {
        match self {
            AlgoKind::Naive => naive::find(g),
            AlgoKind::RunLength => runlength::find(g),
            AlgoKind::Bitset => bitset::find(g),
            #[cfg(feature = "simd")]
            AlgoKind::BitsetSimd => bitset_simd::find(g),
        }
    }
}
