use std::collections::HashMap;

use anyhow::Result;
use async_trait::async_trait;
use zarrs::storage::AsyncReadableListableStorage;

use crate::{
    dims::Dims,
    metadata::{MetaData, ProvideMetaDataTrait},
    variable::{NewVariable, Variable},
};

#[async_trait]
impl ProvideMetaDataTrait for AsyncReadableListableStorage {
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

#[cfg(test)]
mod metadata_async_readable_storage {
    use std::sync::Arc;

    use anyhow::Result;
    use opendal::{Operator, services::Gcs};
    use zarrs::storage::AsyncReadableListableStorage;
    use zarrs_opendal::AsyncOpendalStore;

    use crate::{
        metadata::MetaDataTrait,
        variable::{NewVariable, Variable, VariableTrait},
    };

    #[tokio::test]
    async fn create_metadata() -> Result<()> {
        let builder = Gcs::default()
            .bucket("gcp-public-data-arco-era5")
            .root("/ar/full_37-1h-0p25deg-chunk-1.zarr-v3")
            .skip_signature();

        let operator = Operator::new(builder)?;

        let storage: AsyncReadableListableStorage = Arc::new(AsyncOpendalStore::new(operator));
        let path = "temperature";

        let mut temp_var: Variable = Variable::new(Box::new(storage.clone()), path.to_string())?;

        let test = temp_var.get_or_init_metadata().await?;

        let dims = test.get_dim_names()?;
        println!("dim_names: {:#?}", dims);
        println!("dim: {:#?}", dims.clone().into_iter().next().unwrap());

        let dim_name = dims.into_iter().next().unwrap().clone();
        println!("dim_data: {:#?}", test.retrieve_tensor(&dim_name).await?);

        Ok(())
    }
}
