use anyhow::{Result, anyhow};
use async_trait::async_trait;
use zarrs::{array::Array, storage::AsyncReadableStorageTraits};

use crate::{convert::IntoBurnTensor, dims::DimsTrait};

#[async_trait]
impl<const DIM: usize> DimsTrait<DIM> for Array<dyn AsyncReadableStorageTraits> {
    async fn retrieve_tensor(&self) -> Result<burn::Tensor<DIM>> {
        let end = self.shape();
        let origin: zarrs::array::Tensor = self.async_retrieve_array_subset(&[0..end[0]]).await?;

        Ok(origin.try_into_burn_tensor()?)
    }

    fn get_dim_names(&self) -> Result<Vec<String>> {
        let mut dims = Vec::default();

        let names = match self.dimension_names() {
            Some(names) => names,
            None => return Err(anyhow!("No dims found")),
        };

        while let Some(Some(name)) = names.iter().next() {
            dims.push(name.clone());
        }

        Ok(dims)
    }
}
