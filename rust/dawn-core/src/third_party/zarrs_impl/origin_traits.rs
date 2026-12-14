use anyhow::Result;
use async_trait::async_trait;
use zarrs::{array::Array, storage::AsyncReadableListableStorage};

use crate::{dims::DimsTrait, origin::OriginTrait};

#[async_trait]
impl OriginTrait for AsyncReadableListableStorage {
    async fn async_open(&self, path: &String) -> Result<Box<dyn DimsTrait>> {
        Ok(Box::new(
            Array::async_open(self.clone(), &format!("/{}", path))
                .await?
                .to_v3()?,
        ))
    }
}
