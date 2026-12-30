use std::sync::Arc;

use anyhow::{Result, anyhow};
use async_trait::async_trait;
use dyn_clone::{DynClone, clone_trait_object};

use crate::{
    dims::{DimsTrait, IntoBound},
    metadata::{MetaData, MetaDataTrait},
    origin::OriginTrait,
};

pub trait NewVariable: Sized {
    fn new<O: OriginTrait + 'static>(origin: O, path: String) -> Result<Self>;
}

#[async_trait]
pub trait VariableTrait: DynClone + Send + Sync {
    fn get_origin(&self) -> Arc<dyn OriginTrait>;
    async fn get_or_init_metadata(&mut self) -> Result<&mut MetaData>;
    async fn get_or_init_var(&mut self) -> Result<&Arc<dyn DimsTrait>>;
    async fn retrieve_tensor(
        &mut self,
        slice: &Vec<&dyn IntoBound<u64>>,
    ) -> Result<burn::tensor::TensorData>;
    async fn retrieve_dim_tensor(&mut self, name: &String) -> Result<burn::tensor::TensorData>;
}

clone_trait_object!(VariableTrait);

#[derive(Clone)]
pub struct Variable {
    pub(self) origin: Arc<dyn OriginTrait>,
    pub(self) var: Option<Arc<dyn DimsTrait>>,
    pub(self) metadata: Option<MetaData>,
    pub(crate) path: String,
}

impl NewVariable for Variable {
    fn new<O: OriginTrait + 'static>(origin: O, path: String) -> Result<Self> {
        Ok(Self {
            origin: Arc::new(origin),
            var: None,
            metadata: None,
            path,
        })
    }
}

#[async_trait]
impl VariableTrait for Variable {
    fn get_origin(&self) -> Arc<dyn OriginTrait> {
        self.origin.clone()
    }
    async fn get_or_init_metadata(&mut self) -> Result<&mut MetaData> {
        match self.metadata {
            Some(ref mut metadata) => Ok(metadata),
            None => match self.get_or_init_var().await {
                Err(err) => Err(anyhow!("Could not get metadata: {}", err)),
                Ok(var) => {
                    let dim_names = var.get_dim_names()?;

                    let metadata = self.origin.get_metadata(dim_names).await?;
                    self.metadata = Some(metadata);
                    Ok(self.metadata.as_mut().unwrap())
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
    async fn retrieve_tensor(
        &mut self,
        slice: &Vec<&dyn IntoBound<u64>>,
    ) -> Result<burn::tensor::TensorData> {
        match self.get_or_init_var().await {
            Ok(var) => var.retrieve_tensor(slice).await,
            Err(err) => Err(anyhow!("Could not retrieve tensor: {}", err)),
        }
    }
    async fn retrieve_dim_tensor(&mut self, path: &String) -> Result<burn::tensor::TensorData> {
        match self.get_or_init_metadata().await {
            Ok(metadata) => metadata.retrieve_tensor(path).await,
            Err(err) => Err(anyhow!("Could not retrieve tensor: {}", err)),
        }
    }
}

pub trait TryIntoVariable {
    fn try_into_variable(self, path: String) -> Result<Variable>;
}

impl<O> TryIntoVariable for O
where
    O: OriginTrait + 'static,
{
    fn try_into_variable(self, path: String) -> Result<Variable> {
        Variable::new(self, path)
    }
}
