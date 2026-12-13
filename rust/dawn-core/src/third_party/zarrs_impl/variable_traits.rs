use std::sync::Arc;

use anyhow::Result;
use async_trait::async_trait;
use zarrs::{
    array::Array,
    storage::{AsyncReadableStorage, AsyncReadableStorageTraits},
};

use crate::{
    metadata::{MetaData, MetaDataTrait},
    storage::StorageTrait,
    variable::{Variable, VariableTrait},
};

#[async_trait]
impl<const D: usize> VariableTrait<D>
    for Variable<AsyncReadableStorage, Array<dyn AsyncReadableStorageTraits>, D>
{
    async fn get_or_init_metadata(&mut self) -> Result<MetaData<D>> {
        match self.metadata {
            Some(ref metadata) => metadata.get_metadata(self.storage.clone()).await,
            None => {
                let metadata =
                    <Arc<dyn AsyncReadableStorageTraits> as StorageTrait<D>>::async_open(
                        &self.storage,
                        &self.path,
                    )
                    .await?;
                self.metadata = Some(metadata);
                self.metadata
                    .as_ref()
                    .unwrap()
                    .get_metadata(self.storage.clone())
                    .await
            }
        }
    }
}
