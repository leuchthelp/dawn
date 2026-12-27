use std::collections::HashMap;

use anyhow::{Result, anyhow};
use async_trait::async_trait;
use jiff::civil::DateTime;

use crate::variable::VariableType;

pub type Dims = HashMap<String, VariableType>;

#[async_trait]
pub trait DimsTrait: Sync + Send {
    async fn retrieve_tensor(&self, slice: &mut [&[u64]]) -> Result<burn::tensor::TensorData>;
    fn get_dim_names(&self) -> Result<Vec<String>>;
    fn alt_start(&self) -> Result<DateTime> {
        Err(anyhow!("Not implemented"))
    }
}
