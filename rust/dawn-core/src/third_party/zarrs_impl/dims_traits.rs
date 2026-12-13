use anyhow::Result;
use async_trait::async_trait;
use zarrs::{
    array::{Array, Tensor},
    storage::AsyncReadableStorageTraits,
};

use crate::{convert::IntoBurnTensor, dims::DimsTrait};

#[async_trait]
impl<const D: usize> DimsTrait<D> for Array<dyn AsyncReadableStorageTraits> {
    async fn retrieve_tensor(&self) -> Result<burn::Tensor<D>> {
        let end = self.shape();
        let origin: Tensor = self.async_retrieve_array_subset(&[0..end[0]]).await?;

        Ok(origin.try_into_burn_tensor()?)
    }
}
