use std::sync::Arc;

use anyhow::{Result, anyhow};
use async_trait::async_trait;
use jiff::civil::DateTime;
use zarrs::{
    array::Array,
    group::Group,
    storage::{AsyncReadableListableStorage, AsyncReadableStorage},
};

use crate::{dims::DimsTrait, origin::OriginTrait};

#[async_trait]
impl OriginTrait for AsyncReadableListableStorage {
    async fn async_open(&self, path: &String) -> Result<Arc<dyn DimsTrait>> {
        Ok(Arc::new(
            Array::async_open(self.clone(), &format!("/{}", path))
                .await?
                .to_v3()?,
        ))
    }
    async fn valid_from(&self) -> Result<(DateTime, DateTime)> {
        let group = Group::async_open(self.clone(), "/").await?.to_v3();
        let attr = group.attributes();

        match (attr.get("valid_time_start"), attr.get("valid_time_stop")) {
            (Some(serde_json::Value::String(start)), Some(serde_json::Value::String(stop))) => {
                Ok((start.parse()?, stop.parse()?))
            }
            _ => Err(anyhow!("No reference to valid range found")),
        }
    }
}

#[async_trait]
impl OriginTrait for AsyncReadableStorage {
    async fn async_open(&self, path: &String) -> Result<Arc<dyn DimsTrait>> {
        Ok(Arc::new(
            Array::async_open(self.clone(), &format!("/{}", path))
                .await?
                .to_v3()?,
        ))
    }
    async fn valid_from(&self) -> Result<(DateTime, DateTime)> {
        let group = Group::async_open(self.clone(), "/").await?.to_v3();
        let attr = group.attributes();

        match (attr.get("valid_time_start"), attr.get("valid_time_stop")) {
            (Some(serde_json::Value::String(start)), Some(serde_json::Value::String(stop))) => {
                Ok((start.parse()?, stop.parse()?))
            }
            _ => Err(anyhow!("No reference to valid range found")),
        }
    }
}
