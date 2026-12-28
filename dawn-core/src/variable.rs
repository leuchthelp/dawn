use std::{cmp::min, sync::Arc};

use anyhow::{Result, anyhow};
use async_trait::async_trait;
use dyn_clone::{DynClone, clone_trait_object};

use crate::{
    dims::{DimsTrait, IntoBound},
    metadata::{MetaData, MetaDataTrait},
    origin::OriginTrait,
};

#[derive(Clone)]
pub enum VariableType {
    Default(Variable),
    Time(TimeVariable),
}

impl VariableType {
    pub async fn retrieve_tensor(
        &mut self,
        slice: &Vec<&dyn IntoBound<u64>>,
    ) -> Result<burn::tensor::TensorData> {
        match self {
            VariableType::Default(data) => data.retrieve_tensor(slice).await,
            VariableType::Time(data) => data.retrieve_tensor(slice).await,
        }
    }
}

pub trait NewVariable: Sized {
    fn new(origin: Arc<dyn OriginTrait>, path: String) -> Result<Self>;
}

#[async_trait]
pub trait VariableTrait: DynClone + Send + Sync {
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
    pub(self) path: String,
    pub(self) addon: Option<Arc<dyn AddonTrait>>,
}

impl NewVariable for Variable {
    fn new(origin: Arc<dyn OriginTrait>, path: String) -> Result<Self> {
        Ok(Self {
            origin,
            var: None,
            metadata: None,
            path,
            addon: None,
        })
    }
}

#[async_trait]
impl VariableTrait for Variable {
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

#[async_trait]
pub trait TimeVariableTrait: DynClone + VariableTrait {
    async fn present(
        &mut self,
        slice: &Vec<&dyn IntoBound<u64>>,
    ) -> Result<Vec<jiff::civil::DateTime>>;
}

clone_trait_object!(TimeVariableTrait);

#[derive(Clone)]
pub struct TimeVariable {
    pub(crate) var: Variable,
    pub(crate) start: jiff::civil::DateTime,
    pub(crate) stop: jiff::civil::DateTime,
}

#[async_trait]
impl TimeVariableTrait for TimeVariable {
    async fn present(
        &mut self,
        slice: &Vec<&dyn IntoBound<u64>>,
    ) -> Result<Vec<jiff::civil::DateTime>> {
        let data = self.var.retrieve_tensor(slice).await?;
        let tmp = data.iter().map(|entry: u64| {
            self.start + jiff::SignedDuration::from_hours(entry.try_into().unwrap())
        });
        Ok(tmp.collect())
    }
}

impl TimeVariable {
    pub async fn new(mut var: Variable) -> Result<Self> {
        let (start, stop) = var.origin.valid_from().await?;
        let inner = var.get_or_init_var().await?;
        let start = match inner.alt_start() {
            Ok(alt_start) => min(alt_start, start),
            Err(_) => start,
        };

        Ok(Self { var, start, stop })
    }
}

#[async_trait]
impl VariableTrait for TimeVariable {
    async fn get_or_init_metadata(&mut self) -> Result<&mut MetaData> {
        self.var.get_or_init_metadata().await
    }
    async fn get_or_init_var(&mut self) -> Result<&Arc<dyn DimsTrait>> {
        self.var.get_or_init_var().await
    }
    async fn retrieve_tensor(
        &mut self,
        slice: &Vec<&dyn IntoBound<u64>>,
    ) -> Result<burn::tensor::TensorData> {
        self.var.retrieve_tensor(slice).await
    }
    async fn retrieve_dim_tensor(&mut self, path: &String) -> Result<burn::tensor::TensorData> {
        self.var.retrieve_dim_tensor(path).await
    }
}

pub enum Presentable {
    Time(Vec<jiff::civil::DateTime>),
}

#[async_trait]
pub trait AddonTrait: Send + Sync {
    async fn present(
        &mut self,
        var: &mut Box<dyn VariableTrait>,
        slice: &Vec<&dyn IntoBound<u64>>,
    ) -> Result<Vec<jiff::civil::DateTime>>;
}

#[derive(Clone, Default)]
pub struct TimeAddon {
    pub(crate) start: jiff::civil::DateTime,
    pub(crate) stop: jiff::civil::DateTime,
}

#[async_trait]
impl AddonTrait for TimeAddon {
    async fn present(
        &mut self,
        var: &mut Box<dyn VariableTrait>,
        slice: &Vec<&dyn IntoBound<u64>>,
    ) -> Result<Vec<jiff::civil::DateTime>> {
        let data = var.retrieve_tensor(slice).await?;
        let tmp = data
            .iter()
            .map(|entry: i64| self.start + jiff::SignedDuration::from_hours(entry));
        Ok(tmp.collect())
    }
}
