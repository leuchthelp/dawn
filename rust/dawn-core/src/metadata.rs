use anyhow::Result;
use async_trait::async_trait;

use crate::dims::Dims;

#[async_trait]
pub trait ProvideMetaDataTrait {
    async fn get_metadata(&self, dim_names: Vec<String>) -> Result<MetaData>;
}

pub trait MetaDataTrait {
    
}

pub struct MetaData {
    pub(crate) dims: Dims,
}

