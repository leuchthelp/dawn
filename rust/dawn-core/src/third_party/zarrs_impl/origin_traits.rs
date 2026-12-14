use anyhow::Result;
use async_trait::async_trait;
use zarrs::{array::Array, storage::AsyncReadableStorage};

use crate::{dims::DimsTrait, origin::OriginTrait};

#[async_trait]
impl OriginTrait for AsyncReadableStorage {
    async fn async_open(&self, path: &String) -> Result<Box<dyn DimsTrait>> {
        Ok(Box::new(
            Array::async_open(self.clone(), path).await?.to_v3()?,
        ))
    }
}
