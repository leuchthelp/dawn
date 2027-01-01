use std::sync::Arc;

use anyhow::Result;
use async_trait::async_trait;
use jiff::civil::DateTime;

use crate::{dims::Data, metadata::ProvideMetaDataTrait, variable::Providers};

pub type Origin = Arc<dyn OriginTrait>;

#[async_trait]
pub trait OriginTrait: ProvideMetaDataTrait + Send + Sync {
    async fn async_open(&self, path: &String) -> Result<Data>;
    async fn valid_from(&self) -> Result<(DateTime, DateTime)>;
}

pub trait TryIntoOrigin {
    fn try_into_origin(self, provider: Providers) -> Result<Origin>;
}
