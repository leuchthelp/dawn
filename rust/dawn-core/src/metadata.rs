use std::collections::hash_map::Keys;

use anyhow::{Result, anyhow};
use async_trait::async_trait;

use crate::{
    dims::Dims,
    variable::{Variable, VariableTrait},
};

#[async_trait]
pub trait ProvideMetaDataTrait {
    async fn get_metadata(&self, dim_names: Vec<String>) -> Result<MetaData>;
}

#[async_trait]
pub trait MetaDataTrait {
    fn get_dim_names(&self) -> Result<Keys<'_, String, Variable>>;
    async fn retrieve_tensor(&mut self, name: &String) -> Result<burn::Tensor<1>>;
}

#[derive(Clone)]
pub struct MetaData {
    pub(crate) dims: Dims,
}

#[async_trait]
impl MetaDataTrait for MetaData {
    fn get_dim_names(&self) -> Result<Keys<'_, String, Variable>> {
        Ok(self.dims.keys())
    }
    async fn retrieve_tensor(&mut self, name: &String) -> Result<burn::Tensor<1>> {
        match self.dims.get_mut(name) {
            Some(data) => data.retrieve_tensor().await,
            None => Err(anyhow!("No dim with name: {} for this variable.", name)),
        }
    }
}
