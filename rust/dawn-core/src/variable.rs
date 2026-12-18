use std::sync::Arc;

use anyhow::{Result, anyhow};
use async_trait::async_trait;

use crate::{
    dims::DimsTrait,
    metadata::{MetaData, MetaDataTrait},
    origin::OriginTrait,
};

#[derive(Default, Clone)]
pub enum VariableType {
    #[default]
    Default,
    Time,
}

pub trait NewVariable: Sized {
    fn new(origin: Arc<dyn OriginTrait>, path: String) -> Result<Self>;
}

#[async_trait]
pub trait VariableTrait {
    async fn get_or_init_metadata(&mut self) -> Result<MetaData>;
    async fn get_or_init_var(&mut self) -> Result<&Arc<dyn DimsTrait>>;
    async fn retrieve_tensor(&mut self) -> Result<burn::Tensor<1>>;
    async fn retrieve_dim_tensor(&mut self, name: &String) -> Result<burn::Tensor<1>>;
}

#[derive(Clone)]
pub struct Variable {
    pub(crate) origin: Arc<dyn OriginTrait>,
    pub(crate) var: Option<Arc<dyn DimsTrait>>,
    pub(crate) metadata: Option<MetaData>,
    pub(crate) path: String,
    pub(crate) ty: VariableType,
}

impl NewVariable for Variable {
    fn new(origin: Arc<dyn OriginTrait>, path: String) -> Result<Self> {
        Ok(Variable {
            origin,
            var: None,
            metadata: None,
            path,
            ty: VariableType::default(),
        })
    }
}

#[async_trait]
impl VariableTrait for Variable {
    async fn get_or_init_metadata(&mut self) -> Result<MetaData> {
        match self.metadata {
            Some(ref metadata) => Ok(metadata.clone()),
            None => match self.get_or_init_var().await {
                Err(err) => Err(anyhow!("Could not get metadata: {}", err)),
                Ok(var) => {
                    let dim_names = var.get_dim_names()?;

                    let metadata = self.origin.get_metadata(dim_names).await?;
                    self.metadata = Some(metadata);
                    Ok(self.metadata.as_ref().unwrap().clone())
                }
            },
        }
    }

    async fn get_or_init_var(&mut self) -> Result<&Arc<dyn DimsTrait>> {
        match self.var {
            Some(ref var) => Ok(var),
            None => {
                let variable = self.origin.async_open(&self.path).await?;
                self.var = Some(variable);
                Ok(self.var.as_ref().unwrap())
            }
        }
    }
    async fn retrieve_tensor(&mut self) -> Result<burn::Tensor<1>> {
        match self.get_or_init_var().await {
            Ok(var) => var.retrieve_tensor().await,
            Err(err) => Err(anyhow!("Could not retrieve tensor: {}", err)),
        }
    }
    async fn retrieve_dim_tensor(&mut self, path: &String) -> Result<burn::Tensor<1>> {
        match self.get_or_init_metadata().await {
            Ok(mut metadata) => metadata.retrieve_tensor(path).await,
            Err(err) => Err(anyhow!("Could not retrieve tensor: {}", err)),
        }
    }
}
