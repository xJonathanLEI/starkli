use anyhow::Result;
use clap::Parser;
use coins_ledger::transports::Ledger;
use starknet::signers::ledger::LedgerStarknetApp;

#[derive(Debug, Parser)]
pub struct AppVersion;

impl AppVersion {
    pub async fn run(self) -> Result<()> {
        let ledger = LedgerStarknetApp::<Ledger>::new().await?;

        let version = ledger.get_version().await?;
        println!("{version}");

        Ok(())
    }
}
