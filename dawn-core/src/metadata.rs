use anyhow::{Result, anyhow};
use async_trait::async_trait;

use crate::dims::{Dims, RangeImpl};

#[async_trait]
pub trait ProvideMetaDataTrait {
    async fn get_metadata(&self, dim_names: Vec<String>) -> Result<MetaData>;
}

#[async_trait]
pub trait MetaDataTrait {
    fn get_dim_names(&self) -> Result<Vec<&String>>;
    async fn retrieve_tensor(&mut self, name: &String) -> Result<burn::tensor::TensorData>;
}

#[derive(Clone)]
pub struct MetaData {
    pub(crate) dims: Dims,
}

#[async_trait]
impl MetaDataTrait for MetaData {
    fn get_dim_names(&self) -> Result<Vec<&String>> {
        Ok(self.dims.keys().collect())
    }
    async fn retrieve_tensor(&mut self, name: &String) -> Result<burn::tensor::TensorData> {
        match self.dims.get_mut(name) {
            Some(data) => data.retrieve_tensor(&vec![RangeImpl::RangeFull]).await,
            None => Err(anyhow!("No dim with name: {} for this variable.", name)),
        }
    }
}
