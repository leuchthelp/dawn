use anyhow::Result;
use async_trait::async_trait;

use crate::{
    dims::{Dims, DimsTrait},
    origin::OriginTrait,
};

pub struct MetaData<const DIM: usize, O, D>
where
    O: OriginTrait<DIM>,
    D: DimsTrait<DIM>,
{
    pub(crate) dims: Dims<DIM, O, D>,
}

#[async_trait]
pub trait MetaDataTrait<const DIM: usize, D>: OriginTrait<DIM> + Sized
where
    D: DimsTrait<DIM>,
{
    async fn get_metadata(&self, dim_names: Vec<String>) -> Result<MetaData<DIM, Self, D>>;
}
