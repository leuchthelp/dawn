use anyhow::Result;
use async_trait::async_trait;
use jiff::civil::DateTime;

use crate::{metadata::ProvideMetaDataTrait, variable::Data};

#[async_trait]
pub trait OriginTrait: ProvideMetaDataTrait + Send + Sync {
    async fn async_open(&self, path: &String) -> Result<Data>;
    async fn valid_from(&self) -> Result<(DateTime, DateTime)>;
}
