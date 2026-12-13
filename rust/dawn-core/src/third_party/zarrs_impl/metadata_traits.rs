use std::collections::HashMap;

use anyhow::Result;
use async_trait::async_trait;
use zarrs::storage::AsyncReadableStorage;

use crate::{
    dims::{Dims, DimsTrait},
    metadata::{MetaData, MetaDataTrait},
    variable::{NewVariable, Variable},
};

#[async_trait]
impl<const DIM: usize, D> MetaDataTrait<DIM, D> for AsyncReadableStorage
where
    D: DimsTrait<DIM>,
{
    async fn get_metadata(&self, dim_names: Vec<String>) -> Result<MetaData<DIM, Self, D>> {
        let mut dims: Dims<DIM, Self, D> = HashMap::default();
        for name in dim_names {
            dims.insert(name.to_string(), Variable::new(self.clone(), name)?);
        }

        Ok(MetaData { dims })
    }
}
