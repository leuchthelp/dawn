use std::collections::HashMap;

use anyhow::Result;
use async_trait::async_trait;

use crate::variable::Variable;

pub type Dims<const DIM: usize, O, D> = HashMap<String, Variable<DIM, O, D>>;

#[async_trait]
pub trait DimsTrait<const DIM: usize>: Send {
    async fn retrieve_tensor(&self) -> Result<burn::Tensor<DIM>>;
    fn get_dim_names(&self) -> Result<Vec<String>>;
}
