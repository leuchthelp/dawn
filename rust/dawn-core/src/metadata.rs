use anyhow::Result;
use async_trait::async_trait;

use crate::{dims::Dims, storage::StorageTrait};

pub struct MetaData<const D: usize> {
    pub(crate) dims: Dims<D>,
}

#[async_trait]
pub trait MetaDataTrait<const D: usize> {
    type Storage: StorageTrait<D>;

    async fn get_metadata(&self, storage: Self::Storage) -> Result<MetaData<D>>;

    fn get_dim_names(&self) -> Result<Vec<Option<String>>>;
}
