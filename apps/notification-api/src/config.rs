use std::{
    env::{self, VarError},
    net::SocketAddr,
};

use thiserror::Error;

const DEFAULT_LISTEN_ADDRESS: &str = "127.0.0.1:3000";

#[derive(Debug, Error)]
pub enum ApiConfigError {
    #[error("API_LISTEN_ADDR is not valid Unicode")]
    InvalidListenAddressEncoding,
    #[error("API_LISTEN_ADDR must be a valid socket address")]
    InvalidListenAddress,
}

pub struct ApiConfig {
    listen_address: SocketAddr,
}

impl ApiConfig {
    pub fn from_env() -> Result<Self, ApiConfigError> {
        let address = match env::var("API_LISTEN_ADDR") {
            Ok(address) => address,
            Err(VarError::NotPresent) => DEFAULT_LISTEN_ADDRESS.to_owned(),
            Err(VarError::NotUnicode(_)) => {
                return Err(ApiConfigError::InvalidListenAddressEncoding);
            }
        };

        let listen_address = address
            .parse()
            .map_err(|_| ApiConfigError::InvalidListenAddress)?;

        Ok(Self { listen_address })
    }

    pub fn listen_address(&self) -> SocketAddr {
        self.listen_address
    }
}
