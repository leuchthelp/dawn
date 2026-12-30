use std::cmp::min;

use anyhow::{Result, anyhow};
use async_trait::async_trait;
use dyn_clone::{DynClone, clone_trait_object};

use crate::{
    dims::IntoBound,
    variable::{Variable, VariableTrait},
};

#[non_exhaustive]
pub enum Presentable {
    Time(Vec<jiff::civil::DateTime>),
}

#[non_exhaustive]
#[derive(Clone)]
pub enum Addons {
    Time(TimeAddon),
}

impl TryInto<Addons> for Variable {
    type Error = anyhow::Error;

    fn try_into(self) -> std::prelude::v1::Result<Addons, Self::Error> {
        match self.path.as_str() {
            "time" => Ok(Addons::Time(TimeAddon {
                var: self,
                start: None,
                stop: None,
            })),
            _ => Err(anyhow!("No compatible addon found")),
        }
    }
}

impl Into<Variable> for Addons {
    fn into(self) -> Variable {
        match self {
            Addons::Time(addon) => addon.var,
        }
    }
}

#[async_trait]
pub trait AddonTrait: DynClone + Send + Sync {
    async fn present(&mut self, slice: &Vec<&dyn IntoBound<u64>>) -> Result<Presentable>;
}

clone_trait_object!(AddonTrait);

#[derive(Clone)]
pub struct TimeAddon {
    pub(self) var: Variable,
    pub(self) start: Option<jiff::civil::DateTime>,
    pub(self) stop: Option<jiff::civil::DateTime>,
}

#[async_trait]
impl AddonTrait for TimeAddon {
    async fn present(&mut self, slice: &Vec<&dyn IntoBound<u64>>) -> Result<Presentable> {
        let (start, _) = self.valid_from().await?;

        let data = self.var.retrieve_tensor(slice).await?;
        let tmp = data
            .iter()
            .map(|entry: i64| start + jiff::SignedDuration::from_hours(entry));
        Ok(Presentable::Time(tmp.collect()))
    }
}

impl TimeAddon {
    async fn init(&mut self) -> Result<()> {
        let (start, stop) = self.var.get_origin().valid_from().await?;

        let inner = self.var.get_or_init_var().await?;
        let start = match inner.alt_start() {
            Ok(alt_start) => min(alt_start, start),
            Err(_) => start,
        };

        self.start = Some(start);
        self.stop = Some(stop);

        Ok(())
    }
    pub async fn valid_from(&mut self) -> Result<(jiff::civil::DateTime, jiff::civil::DateTime)> {
        match (self.start, self.stop) {
            (Some(start), Some(stop)) => Ok((start, stop)),
            (None, None) => {
                self.init().await?;
                Ok((self.start.unwrap(), self.stop.unwrap()))
            }
            _ => Err(anyhow!(
                "Some only one value was initialize. This means there is an implementation error."
            )),
        }
    }
}
