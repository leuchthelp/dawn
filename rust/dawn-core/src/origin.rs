use anyhow::Result;
use async_trait::async_trait;

use crate::dims::DimsTrait;

#[async_trait]
pub trait OriginTrait<const DIM: usize> {
    type Dims: DimsTrait<DIM>;

    async fn async_open(&self, path: &String) -> Result<Self::Dims>;
}
