use std::collections::HashMap;

use anyhow::Result;
use async_trait::async_trait;
use zarrs::storage::AsyncReadableStorage;

use crate::{
    dims::Dims,
    metadata::{MetaData, ProvideMetaDataTrait},
    variable::{NewVariable, Variable},
};

#[async_trait]
impl ProvideMetaDataTrait for AsyncReadableStorage {
    async fn get_metadata(&self, dim_names: Vec<String>) -> Result<MetaData> {
        let mut dims: Dims = HashMap::default();
        for name in dim_names {
            dims.insert(
                name.to_string(),
                Variable::new(Box::new(self.clone()), name)?,
            );
        }

        Ok(MetaData { dims })
    }
}
