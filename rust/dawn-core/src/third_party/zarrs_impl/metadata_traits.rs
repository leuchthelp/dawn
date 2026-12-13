use std::collections::HashMap;

use anyhow::{Result, anyhow};
use async_trait::async_trait;
use zarrs::{
    array::Array,
    storage::{AsyncReadableStorage, AsyncReadableStorageTraits},
};

use crate::{
    dims::Dims,
    metadata::{MetaData, MetaDataTrait},
};

#[async_trait]
impl<const D: usize> MetaDataTrait<D> for Array<dyn AsyncReadableStorageTraits> {
    type Storage = AsyncReadableStorage;

    async fn get_metadata(&self, storage: Self::Storage) -> Result<MetaData<D>> {
        let dim_names = self.dimension_names();

        let names = match dim_names {
            Some(names) => names,
            None => return Err(anyhow!("No dims found")),
        };

        let mut dims: Dims<D> = HashMap::default();
        while let Some(Some(name)) = names.iter().next() {
            let array = Array::async_open(storage.clone(), &name).await?.to_v3()?;
            dims.insert(name.to_string(), Box::new(array));
        }

        Ok(MetaData { dims })
    }

    fn get_dim_names(&self) -> Result<Vec<Option<String>>> {
        match self.dimension_names() {
            Some(names) => Ok(names.to_owned()),
            None => Err(anyhow!("No dims found"))
        }
    }
}
