use anyhow::{Result, anyhow};
use async_trait::async_trait;
use zarrs::{
    array::Array,
    storage::{AsyncReadableStorage, AsyncReadableStorageTraits},
};

use crate::{
    dims::DimsTrait,
    metadata::{MetaData, MetaDataTrait},
    origin::OriginTrait,
    variable::{Variable, VariableTrait},
};

#[async_trait]
impl<const DIM: usize> VariableTrait<DIM>
    for Variable<DIM, AsyncReadableStorage, Array<dyn AsyncReadableStorageTraits>>
{
    type O = AsyncReadableStorage;
    type D = Array<dyn AsyncReadableStorageTraits>;

    async fn get_or_init_metadata(&mut self) -> Result<&MetaData<DIM, Self::O, Self::D>> {
        match self.metadata {
            Some(ref metadata) => Ok(metadata),
            None => match self.get_or_init_var().await {
                Err(err) => Err(anyhow!("Could not get metadata: {}", err)),
                Ok(var) => {
                    let dim_names = var.get_dim_names()?;

                    let metadata = self.origin.get_metadata(dim_names).await?;
                    self.metadata = Some(metadata);
                    Ok(self.metadata.as_ref().unwrap())
                }
            },
        }
    }

    async fn get_or_init_var(&mut self) -> Result<&(dyn DimsTrait<DIM> + Sync)> {
        match self.var {
            Some(ref var) => Ok(var),
            None => {
                let variable = <AsyncReadableStorage as OriginTrait<DIM>>::async_open(
                    &self.origin,
                    &self.path,
                )
                .await?;
                self.var = Some(variable);
                Ok(self.var.as_ref().unwrap())
            }
        }
    }
}
