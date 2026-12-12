use std::collections::HashMap;

pub trait DimsTrait {}

pub struct Dims(HashMap<String, Box<dyn DimsTrait>>);

impl Dims {
    pub fn new() -> Dims {
        Dims(HashMap::default())
    }
}
