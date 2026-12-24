use std::{env, env::VarError, error::Error};

use tracing_subscriber::EnvFilter;

pub fn init_tracing() -> Result<(), Box<dyn Error + Send + Sync>> {
    let filter = match env::var("RUST_LOG") {
        Ok(directives) => EnvFilter::try_new(directives)?,
        Err(VarError::NotPresent) => EnvFilter::new("info"),
        Err(error) => return Err(Box::new(error)),
    };

    tracing_subscriber::fmt()
        .json()
        .with_env_filter(filter)
        .with_target(true)
        .with_current_span(true)
        .try_init()?;

    Ok(())
}
