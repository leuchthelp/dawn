use std::{
    collections::HashMap,
    ops::{Add, Bound, Range, RangeBounds},
    sync::Arc,
};

use anyhow::{Result, anyhow};
use async_trait::async_trait;
use jiff::civil::DateTime;

use crate::variable::Variable;

pub type Dims = HashMap<String, Variable>;

pub trait IntoRange<T>
where
    T: Default + Add<Output = T> + From<u8>,
{
    fn try_into_range(&self, end: T) -> Result<Range<T>>;
}

impl<T> IntoRange<T> for (Bound<T>, Bound<T>)
where
    T: Clone + Default + Add<Output = T> + From<u8>,
{
    fn try_into_range(&self, end: T) -> Result<Range<T>> {
        match self {
            // Equivalent to RangeFull
            (Bound::Unbounded, Bound::Unbounded) => Ok(Range {
                start: T::default(),
                end,
            }),
            // Equivalent to RangeFrom
            (Bound::Included(start), Bound::Unbounded) => Ok(Range {
                start: start.clone(),
                end,
            }),
            // Equivalent to RangeToInclusive
            (Bound::Unbounded, Bound::Included(end)) => Ok(Range {
                start: T::default() + 1.into(),
                end: end.clone(),
            }),
            (Bound::Excluded(start), Bound::Unbounded) => Ok(Range {
                start: start.clone() + 1.into(),
                end,
            }),
            // Equivalent to RangeTo
            (Bound::Unbounded, Bound::Excluded(end)) => Ok(Range {
                start: T::default(),
                end: end.clone(),
            }),
            // Equivalent to RangeInclusive
            (Bound::Included(start), Bound::Included(end)) => Ok(Range {
                start: start.clone(),
                end: end.clone() + 1.into(),
            }),
            // Equivalent to RangeBetween if it would exist
            (Bound::Excluded(start), Bound::Excluded(end)) => Ok(Range {
                start: start.clone() + 1.into(),
                end: end.clone(),
            }),
            // Equivalent to Range
            (Bound::Included(start), Bound::Excluded(end)) => Ok(Range {
                start: start.clone(),
                end: end.clone(),
            }),
            // Equivalent to RangeReversed if it would exist
            (Bound::Excluded(start), Bound::Included(end)) => Ok(Range {
                start: start.clone() + 1.into(),
                end: end.clone(),
            }),
        }
    }
}

// IntoBounds placeholder trait until std's IntoBounds becomes stable: https://github.com/rust-lang/rust/issues/136903
// Might have to use this forever anyway as IntoBounds won't be dyn compatible
pub trait IntoBound<T>: Send + Sync
where
    T: Send + Sync,
{
    fn into_bound(&self) -> (Bound<T>, Bound<T>);
}

impl<T, U: RangeBounds<T>> IntoBound<T> for U
where
    T: Clone + Send + Sync,
    U: Send + Sync,
{
    fn into_bound(&self) -> (Bound<T>, Bound<T>) {
        (self.start_bound().cloned(), self.end_bound().cloned())
    }
}

pub type Data = Arc<dyn DimsTrait>;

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
