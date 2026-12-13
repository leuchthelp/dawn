use anyhow::Result;
use async_trait::async_trait;

use crate::{
    dims::{Dims, DimsTrait},
    origin::OriginTrait,
};

pub struct MetaData<O, D>
where
    O: OriginTrait,
    D: DimsTrait,
{
    pub(crate) dims: Dims<O, D>,
}

#[async_trait]
pub trait MetaDataTrait<D>: OriginTrait + Sized
where
    D: DimsTrait,
{
    async fn get_metadata(&self, dim_names: Vec<String>) -> Result<MetaData<Self, D>>;
}
