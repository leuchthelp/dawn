use anyhow::Result;
use async_trait::async_trait;
use zarrs::{
    array::Array,
    storage::{AsyncReadableStorage, AsyncReadableStorageTraits},
};

use crate::storage::StorageTrait;

#[async_trait]
impl<const D: usize> StorageTrait<D> for AsyncReadableStorage {
    type MetaData = Array<dyn AsyncReadableStorageTraits>;

    async fn async_open(&self, path: &String) -> Result<Self::MetaData> {
        Ok(Array::async_open(self.clone(), path).await?.to_v3()?)
    }
}
