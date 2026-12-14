use anyhow::{Result, anyhow};
use async_trait::async_trait;

use crate::{dims::DimsTrait, metadata::MetaData, origin::OriginTrait};

pub trait NewVariable: Sized {
    fn new(origin: Box<dyn OriginTrait>, path: String) -> Result<Self>;
}

#[async_trait]
pub trait VariableTrait {
    async fn get_or_init_metadata(&mut self) -> Result<&MetaData>;
    async fn get_or_init_var(&mut self) -> Result<&Box<dyn DimsTrait>>;
}

pub struct Variable {
    pub(crate) origin: Box<dyn OriginTrait>,
    pub(crate) var: Option<Box<dyn DimsTrait>>,
    pub(crate) metadata: Option<MetaData>,
    pub(crate) path: String,
}

impl NewVariable for Variable {
    fn new(origin: Box<dyn OriginTrait>, path: String) -> Result<Self> {
        Ok(Variable {
            origin,
            var: None,
            metadata: None,
            path,
        })
    }
}

#[async_trait]
impl VariableTrait for Variable {
    async fn get_or_init_metadata(&mut self) -> Result<&MetaData> {
        match self.metadata {
            Some(ref metadata) => Ok(metadata),
            None => match self.get_or_init_var().await {
                Err(err) => Err(anyhow!("Could not get metadata: {}", err)),
                Ok(var) => {
                    let dim_names = var.get_dim_names()?;

                    let metadata = self.origin.get_metadata(dim_names).await?;
                    self.metadata = Some(metadata);
                    Ok(self.metadata.as_ref().unwrap())
                }
            },
        }
    }

    async fn get_or_init_var(&mut self) -> Result<&Box<dyn DimsTrait>> {
        match self.var {
            Some(ref var) => Ok(var),
            None => {
                let variable = self.origin.async_open(&self.path).await?;
                self.var = Some(variable);
                Ok(self.var.as_ref().unwrap())
            }
        }
    }
}

