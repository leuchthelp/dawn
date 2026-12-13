use std::collections::HashMap;

use anyhow::Result;
use async_trait::async_trait;

pub type Dims<const D: usize> = HashMap<String, Box<dyn DimsTrait<D>>>;

#[async_trait]
pub trait DimsTrait<const D: usize>: Send {
    async fn retrieve_tensor(&self) -> Result<burn::Tensor<D>>;
}
