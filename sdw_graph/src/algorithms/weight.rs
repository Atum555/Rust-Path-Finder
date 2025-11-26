#[derive(Debug, Clone, Copy)]
pub struct Distance(i64);

pub trait HasDistance {
    fn distance(&self) -> Distance;
}
