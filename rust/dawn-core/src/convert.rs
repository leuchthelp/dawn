use anyhow::Result;

pub trait IntoBurnTensor {
    fn try_into_burn_tensor<const DIM: usize>(self) -> Result<burn::Tensor<DIM>>;
}
