use anyhow::{Result, anyhow};
use async_trait::async_trait;
use zarrs::{array::Array, storage::AsyncReadableListableStorageTraits};

use crate::{convert::IntoBurnTensor, dims::DimsTrait};

#[async_trait]
impl DimsTrait for Array<dyn AsyncReadableListableStorageTraits> {
    async fn retrieve_tensor(&self) -> Result<burn::tensor::TensorData> {
        let end = self.shape();
        let origin: zarrs::array::Tensor = self.async_retrieve_array_subset(&[0..end[0]]).await?;

        Ok(origin.try_into_burn_tensor_data()?)
    }
    fn get_dim_names(&self) -> Result<Vec<String>> {
        let mut dims = Vec::default();

        let names = match self.attributes().get("_ARRAY_DIMENSIONS") {
            Some(serde_json::Value::Array(names)) => names,
            _ => return Err(anyhow!("No dims found")),
        };

        for name in names {
            if let serde_json::Value::String(name) = name {
                dims.push(name.clone());
            }
        }

        Ok(dims)
    }
    fn alt_start(&self) -> Result<jiff::civil::DateTime> {
        let attr = self.attributes();

        match attr.get("units") {
            Some(serde_json::Value::String(val)) => {
                let pot: Vec<&str> = val.split(" ").collect();
                let applied = pot.iter().find_map(|split| split.parse().ok());

                match applied {
                    Some(val) => Ok(val),
                    None => Err(anyhow!(
                        "None the of the substrings found mapped cleanly into DateTime."
                    )),
                }
            }
            _ => Err(anyhow!("Did not find alternative existence of start time.")),
        }
    }
}
