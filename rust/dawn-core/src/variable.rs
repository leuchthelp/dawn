use std::{collections::HashMap, sync::Arc};

use async_trait::async_trait;
use zarrs::{array::Array, storage::AsyncReadableStorageTraits};

pub enum Dims {
    D1(burn::Tensor<1>),
    D2(burn::Tensor<2>),
    D3(burn::Tensor<3>),
}

pub trait NewVariable {
    async fn new(path: &str, store: Arc< impl AsyncReadableStorageTraits>) -> Box<Self>;
}

#[async_trait]
pub trait VariableTrait {
    async fn get_dims<const D: usize>() -> HashMap<String, Dims>;
}

pub struct Variable<const D: usize> {
    data: burn::Tensor<D>,
    dims: HashMap<String, Dims>,
    path: str,
}

impl<const D: usize> NewVariable for Variable<D> {
    async fn new(path: &str, store: Arc< impl AsyncReadableStorageTraits>) -> Box<Self> {
        let array = Array::async_open(store, path).await?.to_v3()?;
        
        Variable {

        }
    }
}
