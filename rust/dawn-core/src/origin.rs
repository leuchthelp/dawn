use std::fmt::Debug;

use anyhow::Result;
use async_trait::async_trait;

use crate::{dims::DimsTrait, metadata::ProvideMetaDataTrait};


#[async_trait]
pub trait OriginTrait: ProvideMetaDataTrait + Send + Sync {
    async fn async_open(&self, path: &String) -> Result<Box<dyn DimsTrait>>;
}
