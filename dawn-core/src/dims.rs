use std::{
    collections::HashMap,
    ops::{Bound, Range, RangeBounds, RangeFrom, RangeInclusive},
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

pub trait IntoRange {
    type Number: Clone;
    fn try_into_range(self, end: Self::Number) -> Result<Range<Self::Number>>;
}

impl IntoRange for RangeImpl<u64> {
    type Number = u64;

    fn try_into_range(self, end: Self::Number) -> Result<Range<Self::Number>> {
        match self {
            RangeImpl::Range(range) => Ok(range),
            RangeImpl::RangeFrom(range) => {
                let start = match range.start_bound() {
                    Bound::Included(val) => val.clone(),
                    _ => return Err(anyhow!("Somehow received unexpected bound.")),
                };

                Ok(Range { start, end })
            }
            RangeImpl::RangeFull => Ok(Range { start: 0, end }),
            RangeImpl::RangeToInc(range) => {
                let start = match range.start_bound() {
                    Bound::Included(val) => val.clone(),
                    _ => return Err(anyhow!("Somehow received unexpected bound.")),
                };

                let end = match range.end_bound() {
                    Bound::Included(val) => val.clone(),
                    _ => return Err(anyhow!("Somehow received unexpected bound.")),
                };

                Ok(Range { start, end })
            }
        }
    }
}

#[async_trait]
pub trait DimsTrait: Sync + Send {
    async fn retrieve_tensor(
        &self,
        slice: &Vec<RangeImpl<u64>>,
    ) -> Result<burn::tensor::TensorData>;
    fn get_dim_names(&self) -> Result<Vec<String>>;
    fn alt_start(&self) -> Result<DateTime> {
        Err(anyhow!("Not implemented"))
    }
}
