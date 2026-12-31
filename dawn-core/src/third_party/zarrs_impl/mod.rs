use zarrs::storage::AsyncReadableListableStorage;

pub mod convert_traits;
pub mod dims_traits;
pub mod metadata_traits;
pub mod origin_traits;

pub enum ZarrBackends {
    AsyncReadableListableStorage(AsyncReadableListableStorage),
}
