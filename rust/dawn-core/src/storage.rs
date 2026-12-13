use anyhow::Result;
use async_trait::async_trait;

use crate::metadata::MetaDataTrait;

#[async_trait]
pub trait StorageTrait<const D: usize> {
    type MetaData: MetaDataTrait<D>;

    async fn async_open(&self, path: &String) -> Result<Self::MetaData>;
}
