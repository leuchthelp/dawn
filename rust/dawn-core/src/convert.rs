use anyhow::Result;

use crate::dims::Tensor;

pub trait IntoBurnTensor {
    fn try_into_burn_tensor(self) -> Result<Tensor>;
}
