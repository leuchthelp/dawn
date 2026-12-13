use std::collections::HashMap;

use anyhow::Result;
use async_trait::async_trait;

use crate::variable::Variable;

pub type Dims<O, D> = HashMap<String, Variable<O, D>>;

#[async_trait]
pub trait DimsTrait: Send {
    async fn retrieve_tensor(&self) -> Result<burn::tensor::TensorData>;
    fn get_dim_names(&self) -> Result<Vec<String>>;
}
