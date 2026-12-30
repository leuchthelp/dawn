use std::ops::Range;

use anyhow::{Result, anyhow};
use async_trait::async_trait;
use zarrs::{
    array::Array,
    storage::{AsyncReadableListableStorageTraits, AsyncReadableStorageTraits},
};

use crate::{
    convert::IntoBurnTensor,
    dims::{DimsTrait, IntoBound, IntoRange},
};

#[async_trait]
impl DimsTrait for Array<dyn AsyncReadableListableStorageTraits> {
    async fn retrieve_tensor(
        &self,
        slice: &Vec<&dyn IntoBound<u64>>,
    ) -> Result<burn::tensor::TensorData> {
        let ranges = slice
            .iter()
            .enumerate()
            .map(|(idx, slice)| match self.shape().get(idx) {
                Some(total_len) => slice.into_bound().try_into_range(*total_len),
                _ => Err(anyhow!(
                    "To many slices! Got idx: {}, but only have: {}",
                    idx,
                    self.shape().len()
                )),
            })
            .collect::<Result<Vec<Range<u64>>>>()?;

        let origin: zarrs::array::Tensor = self.async_retrieve_array_subset(&ranges).await?;
        origin.try_into_burn_tensor_data()
    }
    fn get_dim_names(&self) -> Result<Vec<String>> {
        let names = match self.attributes().get("_ARRAY_DIMENSIONS") {
            Some(serde_json::Value::Array(names)) => names,
            _ => return Err(anyhow!("No dims found")),
        };

        let dims = names
            .iter()
            .filter_map(|name| serde_json::from_value(name.clone()).ok())
            .collect();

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

#[async_trait]
impl DimsTrait for Array<dyn AsyncReadableStorageTraits> {
    async fn retrieve_tensor(
        &self,
        slice: &Vec<&dyn IntoBound<u64>>,
    ) -> Result<burn::tensor::TensorData> {
        let ranges = slice
            .iter()
            .enumerate()
            .map(|(idx, slice)| match self.shape().get(idx) {
                Some(total_len) => slice.into_bound().try_into_range(*total_len),
                _ => Err(anyhow!(
                    "To many slices! Got idx: {}, but only have: {}",
                    idx,
                    self.shape().len()
                )),
            })
            .collect::<Result<Vec<Range<u64>>>>()?;

        let origin: zarrs::array::Tensor = self.async_retrieve_array_subset(&ranges).await?;
        origin.try_into_burn_tensor_data()
    }
    fn get_dim_names(&self) -> Result<Vec<String>> {
        let names = match self.attributes().get("_ARRAY_DIMENSIONS") {
            Some(serde_json::Value::Array(names)) => names,
            _ => return Err(anyhow!("No dims found")),
        };

        let dims = names
            .iter()
            .filter_map(|name| serde_json::from_value(name.clone()).ok())
            .collect();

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
