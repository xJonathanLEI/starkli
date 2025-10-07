use anyhow::Result;
use clap::Parser;
use starknet::{core::types::ConfirmedBlockId, providers::Provider};

use crate::{
    block_id::BlockIdParser, utils::print_colored_json, verbosity::VerbosityArgs, ProviderArgs,
};

#[derive(Debug, Parser)]
pub struct BlockTraces {
    #[clap(flatten)]
    provider: ProviderArgs,
    #[clap(
        value_parser = BlockIdParser,
        default_value = "latest",
        help = "Block number, hash, or tag (latest/preconfirmed)"
    )]
    block_id: ConfirmedBlockId,
    #[clap(flatten)]
    verbosity: VerbosityArgs,
}

impl BlockTraces {
    pub async fn run(self) -> Result<()> {
        self.verbosity.setup_logging();

        let provider = self.provider.into_provider()?;

        print_colored_json(&provider.trace_block_transactions(self.block_id).await?)?;

        Ok(())
    }
}
