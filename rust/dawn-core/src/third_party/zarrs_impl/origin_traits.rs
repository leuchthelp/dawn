use anyhow::Result;
use async_trait::async_trait;
use zarrs::{
    array::Array,
    storage::{AsyncReadableStorage, AsyncReadableStorageTraits},
};

use crate::origin::OriginTrait;

#[async_trait]
impl<const DIM: usize> OriginTrait<DIM> for AsyncReadableStorage {
    type Dims = Array<dyn AsyncReadableStorageTraits>;

    async fn async_open(&self, path: &String) -> Result<Self::Dims> {
        Ok(Array::async_open(self.clone(), path).await?.to_v3()?)
    }
}
