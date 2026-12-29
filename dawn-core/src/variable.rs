use std::{cmp::min, sync::Arc};

use anyhow::{Result, anyhow};
use async_trait::async_trait;
use dyn_clone::{DynClone, clone_trait_object};

use crate::{
    dims::{DimsTrait, IntoBound},
    metadata::{MetaData, MetaDataTrait},
    origin::OriginTrait,
};

pub trait NewVariable: Sized {
    fn new<O: OriginTrait + 'static>(
        origin: O,
        path: String,
        addon: Option<Addons>,
    ) -> Result<Self>;
}

#[async_trait]
pub trait VariableTrait: DynClone + Send + Sync {
    fn get_origin(&self) -> Arc<dyn OriginTrait>;
    fn get_addon(&mut self) -> Result<&mut Addons>;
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
    pub(self) addon: Option<Addons>,
}

impl NewVariable for Variable {
    fn new<O: OriginTrait + 'static>(
        origin: O,
        path: String,
        addon: Option<Addons>,
    ) -> Result<Self> {
        Ok(Self {
            origin: Arc::new(origin),
            var: None,
            metadata: None,
            path,
            addon,
        })
    }
}

#[async_trait]
impl VariableTrait for Variable {
    fn get_origin(&self) -> Arc<dyn OriginTrait> {
        self.origin.clone()
    }
    fn get_addon(&mut self) -> Result<&mut Addons> {
        match &mut self.addon {
            Some(addon) => Ok(addon),
            None => Err(anyhow!("No addon figure for this variable.")),
        }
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

pub enum Presentable {
    Time(Vec<jiff::civil::DateTime>),
}

#[async_trait]
pub trait AddonTrait: DynClone + Send + Sync {
    async fn init(&mut self, var: &mut Box<dyn VariableTrait>) -> Result<()>;
    async fn present(
        &mut self,
        var: &mut Box<dyn VariableTrait>,
        slice: &Vec<&dyn IntoBound<u64>>,
    ) -> Result<Presentable>;
}

clone_trait_object!(AddonTrait);

#[derive(Clone)]
pub enum Addons {
    TimeAddon(TimeAddon),
}

#[derive(Clone, Default)]
pub struct TimeAddon {
    pub(crate) start: Option<jiff::civil::DateTime>,
    pub(crate) stop: Option<jiff::civil::DateTime>,
}

#[async_trait]
impl AddonTrait for TimeAddon {
    async fn init(&mut self, var: &mut Box<dyn VariableTrait>) -> Result<()> {
        let (start, stop) = var.get_origin().valid_from().await?;

        let inner = var.get_or_init_var().await?;
        let start = match inner.alt_start() {
            Ok(alt_start) => min(alt_start, start),
            Err(_) => start,
        };

        self.start = Some(start);
        self.stop = Some(stop);

        Ok(())
    }
    async fn present(
        &mut self,
        var: &mut Box<dyn VariableTrait>,
        slice: &Vec<&dyn IntoBound<u64>>,
    ) -> Result<Presentable> {
        let start = match self.valid_from(var).await {
            Ok((start, _)) => start,
            Err(err) => return Err(anyhow!("Could not get valid start time.").context(err)),
        };

        let data = var.retrieve_tensor(slice).await?;
        let tmp = data
            .iter()
            .map(|entry: i64| start + jiff::SignedDuration::from_hours(entry));
        Ok(Presentable::Time(tmp.collect()))
    }
}

impl TimeAddon {
    async fn valid_from(
        &mut self,
        var: &mut Box<dyn VariableTrait>,
    ) -> Result<(jiff::civil::DateTime, jiff::civil::DateTime)> {
        match (self.start, self.stop) {
            (Some(start), Some(stop)) => Ok((start, stop)),
            (None, None) => {
                self.init(var).await?;
                Ok((self.start.unwrap(), self.stop.unwrap()))
            }
            _ => Err(anyhow!(
                "Some only one value was initialize. This means there is an implementation error."
            )),
        }
    }
}
