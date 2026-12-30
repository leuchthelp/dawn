use std::sync::Arc;

use anyhow::Result;
use async_trait::async_trait;
use jiff::civil::DateTime;

use crate::{dims::DimsTrait, metadata::ProvideMetaDataTrait};

#[async_trait]
pub trait OriginTrait: ProvideMetaDataTrait + Send + Sync {
    async fn async_open(&self, path: &String) -> Result<Arc<dyn DimsTrait>>;
    async fn valid_from(&self) -> Result<(DateTime, DateTime)>;
}

pub trait TryIntoOrigin<O>
where
    O: OriginTrait,
{
    fn try_into_origin(self) -> Result<O>;
}
