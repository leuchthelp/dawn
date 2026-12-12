use anyhow::Result;
use async_trait::async_trait;
use zarrs::{
    array::Array,
    storage::{
        AsyncReadableListableStorage, AsyncReadableListableStorageTraits, AsyncReadableStorage,
        AsyncReadableStorageTraits,
    },
};

use crate::metadata::MetaDataTrait;

#[async_trait]
pub trait StorageTrait {
    type ImplMetaDataTrait: MetaDataTrait;

    async fn async_open(&self, path: &String) -> Result<Self::ImplMetaDataTrait>;
}

#[async_trait]
impl StorageTrait for AsyncReadableStorage {
    type ImplMetaDataTrait = Array<dyn AsyncReadableStorageTraits>;

    async fn async_open(&self, path: &String) -> Result<Self::ImplMetaDataTrait> {
        Ok(Array::async_open(self.clone(), path).await?.to_v3()?)
    }
}

#[async_trait]
impl StorageTrait for AsyncReadableListableStorage {
    type ImplMetaDataTrait = Array<dyn AsyncReadableListableStorageTraits>;

    async fn async_open(&self, path: &String) -> Result<Self::ImplMetaDataTrait> {
        Ok(Array::async_open(self.clone(), path).await?.to_v3()?)
    }
}
