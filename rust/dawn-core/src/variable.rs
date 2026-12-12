use anyhow::Result;
use async_trait::async_trait;
use zarrs::{
    array::Array,
    storage::{
        AsyncReadableListableStorage, AsyncReadableListableStorageTraits, AsyncReadableStorage,
        AsyncReadableStorageTraits,
    },
};

use crate::{
    metadata::{MetaData, MetaDataTrait},
    storage::StorageTrait,
};

pub trait NewVariable<S>: Sized
where
    S: StorageTrait,
{
    fn new(path: String, storage: S) -> Result<Self>;
}

#[async_trait]
pub trait VariableTrait {
    async fn get_or_init_metadata(&mut self) -> Result<MetaData>;
}

pub struct Variable<S, M>
where
    S: StorageTrait,
    M: MetaDataTrait<Storage = S>,
{
    storage: S,
    metadata: Option<M>,
    path: String,
}

impl<S, M> NewVariable<S> for Variable<S, M>
where
    S: StorageTrait,
    M: MetaDataTrait<Storage = S>,
{
    fn new(path: String, storage: S) -> Result<Self> {
        Ok(Variable {
            storage,
            metadata: None,
            path,
        })
    }
}

#[async_trait]
impl VariableTrait for Variable<AsyncReadableStorage, Array<dyn AsyncReadableStorageTraits>> {
    async fn get_or_init_metadata(&mut self) -> Result<MetaData> {
        match self.metadata {
            Some(ref metadata) => metadata.get_metadata(self.storage.clone()).await,
            None => {
                let metadata = self.storage.async_open(&self.path).await?;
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

#[async_trait]
impl VariableTrait
    for Variable<AsyncReadableListableStorage, Array<dyn AsyncReadableListableStorageTraits>>
{
    async fn get_or_init_metadata(&mut self) -> Result<MetaData> {
        match self.metadata {
            Some(ref metadata) => metadata.get_metadata(self.storage.clone()).await,
            None => {
                let metadata = self.storage.async_open(&self.path).await?;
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
