use anyhow::Result;
use async_trait::async_trait;

use crate::{
    metadata::{MetaData, MetaDataTrait},
    storage::StorageTrait,
};

pub trait NewVariable<S, const D: usize>: Sized
where
    S: StorageTrait<D>,
{
    fn new(path: String, storage: S) -> Result<Self>;
}

#[async_trait]
pub trait VariableTrait<const D: usize> {
    async fn get_or_init_metadata(&mut self) -> Result<MetaData<D>>;
}

pub struct Variable<S, M, const D: usize>
where
    S: StorageTrait<D>,
    M: MetaDataTrait<D, Storage = S>,
{
    pub(crate) storage: S,
    pub(crate) metadata: Option<M>,
    pub(crate) path: String,
}

impl<S, M, const D: usize> NewVariable<S, D> for Variable<S, M, D>
where
    S: StorageTrait<D>,
    M: MetaDataTrait<D, Storage = S>,
{
    fn new(path: String, storage: S) -> Result<Self> {
        Ok(Variable {
            storage,
            metadata: None,
            path,
        })
    }
}
