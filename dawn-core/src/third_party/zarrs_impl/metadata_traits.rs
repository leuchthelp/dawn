use std::{collections::HashMap, sync::Arc};

use anyhow::Result;
use async_trait::async_trait;
use zarrs::storage::{AsyncReadableListableStorage, AsyncReadableStorage};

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
            dims.insert(name.clone(), Variable::new(Arc::new(self.clone()), name)?);
        }

        Ok(MetaData { dims })
    }
}

#[async_trait]
impl ProvideMetaDataTrait for AsyncReadableStorage {
    async fn get_metadata(&self, dim_names: Vec<String>) -> Result<MetaData> {
        let mut dims: Dims = HashMap::default();
        for name in dim_names {
            dims.insert(name.clone(), Variable::new(Arc::new(self.clone()), name)?);
        }

        Ok(MetaData { dims })
    }
}

#[cfg(test)]
mod metadata_async_readable_storage {
    use std::{collections::HashMap, sync::Arc};

    use anyhow::Result;
    use opendal::{Operator, services::Gcs};
    use zarrs::storage::AsyncReadableListableStorage;
    use zarrs_opendal::AsyncOpendalStore;

    use crate::{
        addons::Addons,
        metadata::MetaDataTrait,
        variable::{NewVariable, Variable, VariableTrait},
    };

    #[tokio::test]
    async fn create_metadata() -> Result<()> {
        let builder = Gcs::default()
            .bucket("gcp-public-data-arco-era5")
            .root("/ar/full_37-1h-0p25deg-chunk-1.zarr-v3")
            .skip_signature();

        let expected: HashMap<String, i32> = HashMap::from([
            ("latitude".to_string(), 721),
            ("longitude".to_string(), 1440),
            ("level".to_string(), 37),
        ]);

        let operator = Operator::new(builder)?;

        let storage: AsyncReadableListableStorage = Arc::new(AsyncOpendalStore::new(operator));
        let path = "temperature";

        let mut temp_var: Variable = Variable::new(Arc::new(storage.clone()), path.to_string())?;

        let mut binding = temp_var.clone();
        let test = binding.get_or_init_metadata().await?;

        let dims = test.get_dim_names()?;

        for dim_name in dims {
            if let Some(val) = expected.get(dim_name) {
                let res = temp_var.retrieve_dim_tensor(dim_name).await?;
                assert_eq!(res.shape().to_vec(), vec![*val as usize])
            }
        }

        let Addons::Time(mut addon) = test.dims.get_mut("time").unwrap().clone().try_into()?;
        let (start, _) = addon.valid_from().await?;
        assert_eq!(start, "1900-01-01".parse()?);

        Ok(())
    }
}
