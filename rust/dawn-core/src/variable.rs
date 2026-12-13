use anyhow::Result;
use async_trait::async_trait;

use crate::{dims::DimsTrait, metadata::MetaData, origin::OriginTrait};

pub trait NewVariable<const DIM: usize, O>: Sized
where
    O: OriginTrait<DIM>,
{
    fn new(storage: O, path: String) -> Result<Self>;
}

#[async_trait]
pub trait VariableTrait<const DIM: usize> {
    type O: OriginTrait<DIM>;
    type D: DimsTrait<DIM>;

    async fn get_or_init_metadata(&mut self) -> Result<&MetaData<DIM, Self::O, Self::D>>;
    async fn get_or_init_var(&mut self) -> Result<&(dyn DimsTrait<DIM> + Sync)>;
}

pub struct Variable<const DIM: usize, O, D>
where
    O: OriginTrait<DIM>,
    D: DimsTrait<DIM>,
{
    pub(crate) origin: O,
    pub(crate) var: Option<D>,
    pub(crate) metadata: Option<MetaData<DIM, O, D>>,
    pub(crate) path: String,
}

impl<const DIM: usize, O, D> NewVariable<DIM, O> for Variable<DIM, O, D>
where
    O: OriginTrait<DIM>,
    D: DimsTrait<DIM>,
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
