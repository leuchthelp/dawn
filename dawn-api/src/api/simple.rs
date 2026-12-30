use std::sync::Arc;

use anyhow::{Result, anyhow};
use burn::Tensor;
use colorgrad::Gradient;
use dawn_core::{
    origin::{OriginTrait, TryIntoOrigin},
    variable::{NewVariable, TryIntoVariable, Variable, VariableTrait},
};
use image::{DynamicImage, EncodableLayout};
use opendal::{Operator, services::Gcs};
use zarrs::storage::{AsyncReadableListableStorage, AsyncReadableStorage};
use zarrs_opendal::AsyncOpendalStore;

#[flutter_rust_bridge::frb(init)]
pub fn init_app() {
    // Default utilities - feel free to customize
    flutter_rust_bridge::setup_default_user_utils();
}

fn norm<const D: usize>(t: Tensor<D>) -> Tensor<D> {
    let min: f32 = 210.0;
    let max: f32 = 310.0;

    t.sub_scalar(min).div_scalar(max - min)
}

#[non_exhaustive]
pub enum Providers {
    Bucket { bucket: String, root: String },
}

impl TryIntoOrigin for Providers {
    type Ty = AsyncReadableListableStorage;

    fn try_into_origin(self) -> Result<Self::Ty> {
        match self {
            Providers::Bucket { bucket, root } => {
                let builder = Gcs::default().bucket(&bucket).root(&root).skip_signature();

                let operator = Operator::new(builder)?;
                Ok(Arc::new(AsyncOpendalStore::new(operator)))
            }
        }
    }
}

impl TryIntoVariable for Providers {
    fn try_into_variable(self, path: String) -> Result<Variable> {
        self.try_into_origin()?.try_into_variable(path)
    }
}

pub async fn gen_texture() -> Result<Vec<u8>> {
    let bucket = Providers::Bucket {
        bucket: "gcp-public-data-arco-era5".to_string(),
        root: "/ar/full_37-1h-0p25deg-chunk-1.zarr-v3".to_string(),
    };

    let mut var = bucket.try_into_variable("temperature".to_string())?;
    let tensor_data = var
        .retrieve_tensor(&vec![&(1_000_004..1_000_005), &(36..37), &(..), &(..)])
        .await?;

    let tensor: Tensor<4> = tensor_data.try_into()?;
    let mut tensor = tensor.reshape([721, 1440]);

    tensor.inplace(norm);
    let grad = colorgrad::preset::viridis();

    let chunks: Vec<f32> = tensor.t().clone().try_into_data()?.try_into_vec()?;

    let mut imgbuf = DynamicImage::new_rgba8(1440, 721).into_rgba8();

    for (x, chunk) in chunks.chunks(721).enumerate() {
        for (y, val) in chunk.iter().enumerate() {
            imgbuf.put_pixel(x as u32, y as u32, image::Rgba(grad.at(*val).to_rgba8()));
        }
    }

    Ok(imgbuf.as_bytes().into())
}

#[cfg(test)]
mod metadata_async_readable_storage {

    use anyhow::Result;

    use crate::api::simple::gen_texture;

    #[tokio::test]
    async fn create_metadata() -> Result<()> {
        let _well = gen_texture().await?;

        Ok(())
    }
}
