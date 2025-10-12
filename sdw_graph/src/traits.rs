use crate::Weight;

pub trait Weighted {
    fn weight(&self) -> Weight;
}
