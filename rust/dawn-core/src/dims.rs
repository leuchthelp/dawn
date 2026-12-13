use std::collections::HashMap;

use anyhow::{Result, anyhow};
use async_trait::async_trait;

use crate::variable::Variable;

pub type Dims<O, D> = HashMap<String, Variable<O, D>>;

pub enum Tensor {
    R1(burn::Tensor<1>),
    R2(burn::Tensor<2>),
    R3(burn::Tensor<3>),
    R4(burn::Tensor<4>),
    R5(burn::Tensor<5>),
    R6(burn::Tensor<6>),
}

impl TryFrom<burn::tensor::TensorData> for Tensor {
    type Error = anyhow::Error;

    fn try_from(value: burn::tensor::TensorData) -> Result<Self, Self::Error> {
        match value.shape().len() {
            val if val == 1 => Ok(Tensor::R1(value.into())),
            val if val == 2 => Ok(Tensor::R2(value.into())),
            val if val == 3 => Ok(Tensor::R3(value.into())),
            val if val == 4 => Ok(Tensor::R4(value.into())),
            val if val == 5 => Ok(Tensor::R5(value.into())),
            val if val == 6 => Ok(Tensor::R6(value.into())),
            _ => Err(anyhow!(
                "Rank: {} not supported yet. Wait for burn issue https://github.com/Tracel-AI/burn/issues/3624 to be merged.",
                value.shape().len()
            )),
        }
    }
}

#[async_trait]
pub trait DimsTrait: Send {
    async fn retrieve_tensor(&self) -> Result<Tensor>;
    fn get_dim_names(&self) -> Result<Vec<String>>;
}
