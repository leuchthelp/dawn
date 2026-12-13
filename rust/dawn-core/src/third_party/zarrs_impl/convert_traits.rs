use anyhow::{Result, anyhow};

use crate::convert::IntoBurnTensor;

impl IntoBurnTensor for zarrs::array::Tensor {
    fn try_into_burn_tensor<const DIM: usize>(self) -> Result<burn::Tensor<DIM>> {
        let (zarr_bytes, zarr_dtype, zarr_shape) = self.into_parts();

        let burn_dtype: burn::tensor::DType =
            match zarr_dtype.is::<zarrs::array::data_type::Float32DataType>() {
                true => Ok(burn::tensor::DType::F32),
                false => Ok(burn::tensor::DType::I64),
                _ => Err(anyhow!("Non matching type found")),
            }?;

        let burn_bytes = burn::tensor::Bytes::from_bytes_vec(zarr_bytes.to_vec());
        let tensor_data =
            burn::tensor::TensorData::try_from_bytes(burn_bytes, zarr_shape, burn_dtype)?;
        Ok(tensor_data.try_into()?)
    }
}
