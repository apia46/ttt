use serde::{Deserialize, Serialize};

use crate::Value;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Board {
    pub layers: usize,
    pub content: Layer,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Layer {
    pub value: Value,
    pub contents: Option<Box<[Board; 9]>>
}

