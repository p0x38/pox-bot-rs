use anyhow::{bail, Result};

use crate::config::Config;

pub(crate) async fn run(config: Config) -> Result<()> {
    let _token = config.discord_token;

    bail!(
        "Discord Gateway integration is not implemented yet.          CLI and configuration are ready; the Discord client will be added next."
    )
}
