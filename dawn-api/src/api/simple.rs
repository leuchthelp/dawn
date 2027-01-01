use anyhow::Result;
use burn::Tensor;
use colorgrad::Gradient;
use dawn_core::{
    origin::Origin,
    variable::{Providers, TryIntoVariable, VariableTrait},
};
use image::{DynamicImage, EncodableLayout};

use crate::api::storage_api::StorageRegistryAPI;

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

pub async fn gen_texture() -> Result<Vec<u8>> {
    let bucket = Providers::Bucket {
        bucket: "gcp-public-data-arco-era5".to_string(),
        root: "/ar/full_37-1h-0p25deg-chunk-1.zarr-v3".to_string(),
    };

    let api = StorageRegistryAPI::new();

    let possible = api.get_storages();

    let tmp = possible.get(0).unwrap();
    let storage = api.select_storage(tmp)?;

    let inner = storage.get_nested();
    let tmp: Origin = storage.select_nested(inner.iter().next().unwrap(), bucket)?;

    let mut var = tmp.try_into_variable("temperature".to_string())?;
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
    use dawn_core::variable::Providers;

    use crate::api::simple::{StorageRegistryAPI, gen_texture};

    #[tokio::test]
    async fn create_metadata() -> Result<()> {
        let _well = gen_texture().await?;

        Ok(())
    }

    #[test]
    fn storages() -> Result<()> {
        let api = StorageRegistryAPI::new();

        let possible = api.get_storages();

        let tmp = possible.get(0).unwrap();
        let storage = api.select_storage(tmp)?;

        println!("{:#?}", storage);

        let inner = storage.get_nested();
        println!("{:#?}", inner);

        let bucket = Providers::Bucket {
            bucket: "gcp-public-data-arco-era5".to_string(),
            root: "/ar/full_37-1h-0p25deg-chunk-1.zarr-v3".to_string(),
        };

        let _inner_backed = storage.select_nested(inner.iter().next().unwrap(), bucket)?;
        Ok(())
    }
}
