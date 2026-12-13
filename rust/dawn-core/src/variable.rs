use anyhow::Result;
use async_trait::async_trait;

use crate::{dims::DimsTrait, metadata::MetaData, origin::OriginTrait};

pub trait NewVariable<O>: Sized
where
    O: OriginTrait,
{
    fn new(storage: O, path: String) -> Result<Self>;
}

#[async_trait]
pub trait VariableTrait {
    type O: OriginTrait;
    type D: DimsTrait;

    async fn get_or_init_metadata(&mut self) -> Result<&MetaData<Self::O, Self::D>>;
    async fn get_or_init_var(&mut self) -> Result<&(dyn DimsTrait + Sync)>;
}

pub struct Variable<O, D>
where
    O: OriginTrait,
    D: DimsTrait,
{
    pub(crate) origin: O,
    pub(crate) var: Option<D>,
    pub(crate) metadata: Option<MetaData<O, D>>,
    pub(crate) path: String,
}

impl<O, D> NewVariable<O> for Variable<O, D>
where
    O: OriginTrait,
    D: DimsTrait,
{
    fn new(origin: O, path: String) -> Result<Self> {
        Ok(Variable {
            origin,
            var: None,
            metadata: None,
            path,
        })
    }
}
