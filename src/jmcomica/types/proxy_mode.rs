use serde::{Deserialize, Serialize};

#[derive(Default, Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum ProxyMode {
    #[default]
    System,
    NoProxy,
    Custom,
}
