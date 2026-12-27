use std::{
    collections::HashMap,
    ops::{Range, RangeFrom},
};

use anyhow::{Result, anyhow};
use async_trait::async_trait;
use jiff::civil::DateTime;

use crate::variable::VariableType;

pub type Dims = HashMap<String, VariableType>;

pub enum RangeImpl {
    RangeFull,
    Range(Range<u64>),
    RangeFrom(RangeFrom<u64>),
}

#[async_trait]
pub trait DimsTrait: Sync + Send {
    async fn retrieve_tensor(&self, slice: &Vec<RangeImpl>) -> Result<burn::tensor::TensorData>;
    fn get_dim_names(&self) -> Result<Vec<String>>;
    fn alt_start(&self) -> Result<DateTime> {
        Err(anyhow!("Not implemented"))
    }
}
