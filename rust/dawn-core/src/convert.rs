use anyhow::Result;

pub trait IntoBurnTensor {
    fn try_into_burn_tensor_data(self) -> Result<burn::tensor::TensorData>;
}
