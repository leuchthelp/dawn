use anyhow::Result;

pub trait IntoBurnTensor {
    fn try_into_burn_tensor<const D: usize>(self) -> Result<burn::Tensor<D>>;
}
