use std::{
    collections::HashMap,
    fmt::Debug,
    ops::{Bound, Range, RangeBounds, RangeFrom, RangeFull, RangeInclusive, Sub},
};

use anyhow::{Result, anyhow};
use async_trait::async_trait;
use jiff::civil::DateTime;

use crate::variable::VariableType;

pub type Dims = HashMap<String, VariableType>;

#[derive(Clone)]
pub enum RangeImpl<T>
where
    T: Clone,
{
    RangeFull,
    Range(Range<T>),
    RangeFrom(RangeFrom<T>),
    RangeToInc(RangeInclusive<T>),
}

pub trait IntoRange<T>
where
    T: Clone,
{
    fn try_into_range(&self, end: T) -> Result<Range<T>>;
}

impl<T> IntoRange<T> for (Bound<T>, Bound<T>)
where
    T: Debug + Clone + Default + Sub<Output = T>,
{
    fn try_into_range(&self, end: T) -> Result<Range<T>> {
        match self {
            (Bound::Unbounded, Bound::Unbounded) => Ok(Range {
                start: T::default(),
                end,
            }),
            (Bound::Included(start), Bound::Unbounded) => Ok(Range {
                start: start.clone(),
                end,
            }),
            (Bound::Unbounded, Bound::Included(end)) => Ok(Range {
                start: T::default(),
                end: end.clone(),
            }),
            (Bound::Excluded(start), Bound::Unbounded) => Ok(Range {
                start: start.clone(),
                end,
            }),
            (Bound::Unbounded, Bound::Excluded(end)) => Ok(Range {
                start: T::default(),
                end: end.clone(),
            }),
            _ => Err(anyhow!("IntoRange not implement for {:#?}", self)),
        }
    }
}

pub trait IntoBound<T>: Send + Sync
where
    T: Clone,
{
    fn into_bound(&self) -> (Bound<T>, Bound<T>);
}

impl<T> IntoBound<T> for Range<T>
where
    T: Clone + Send + Sync,
{
    fn into_bound(&self) -> (Bound<T>, Bound<T>) {
        (self.start_bound().cloned(), self.end_bound().cloned())
    }
}

impl<T> IntoBound<T> for RangeFull
where
    T: Clone,
{
    fn into_bound(&self) -> (Bound<T>, Bound<T>) {
        (self.start_bound().cloned(), self.end_bound().cloned())
    }
}

#[async_trait]
pub trait DimsTrait: Sync + Send {
    async fn retrieve_tensor(
        &self,
        slice: &Vec<&dyn IntoBound<u64>>,
    ) -> Result<burn::tensor::TensorData>;
    fn get_dim_names(&self) -> Result<Vec<String>>;
    fn alt_start(&self) -> Result<DateTime> {
        Err(anyhow!("Not implemented"))
    }
}
