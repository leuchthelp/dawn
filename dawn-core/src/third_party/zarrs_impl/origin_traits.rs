use std::sync::Arc;

use anyhow::{Result, anyhow};
use async_trait::async_trait;
use jiff::civil::DateTime;
use opendal::{Operator, services::Gcs};
use zarrs::{
    array::Array,
    group::Group,
    storage::{AsyncReadableListableStorage, AsyncReadableStorage},
};
use zarrs_opendal::AsyncOpendalStore;

use crate::{dims::DimsTrait, origin::OriginTrait, variable::Providers};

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

impl TryInto<AsyncReadableListableStorage> for Providers {
    type Error = anyhow::Error;

    fn try_into(self) -> std::prelude::v1::Result<AsyncReadableListableStorage, Self::Error> {
        match self {
            Providers::Bucket { bucket, root } => {
                let builder = Gcs::default().bucket(&bucket).root(&root).skip_signature();

                let operator = Operator::new(builder)?;
                let store: AsyncReadableListableStorage =
                    Arc::new(AsyncOpendalStore::new(operator));
                Ok(Arc::new(store))
            }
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

impl TryInto<AsyncReadableStorage> for Providers {
    type Error = anyhow::Error;

    fn try_into(self) -> std::prelude::v1::Result<AsyncReadableStorage, Self::Error> {
        match self {
            Providers::Bucket { bucket, root } => {
                let builder = Gcs::default().bucket(&bucket).root(&root).skip_signature();

                let operator = Operator::new(builder)?;
                let store: AsyncReadableStorage = Arc::new(AsyncOpendalStore::new(operator));
                Ok(Arc::new(store))
            }
        }
    }
}
