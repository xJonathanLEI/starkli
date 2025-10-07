use anyhow::Result;
use clap::Parser;
use starknet::{contract::UdcSelector, core::types::Felt};
use thiserror::Error;

/// Universal Deployer Contract (UDC) selection arguments.
///
/// The Universal Deployer Contract is a standardized contract that allows deploying
/// any contract class to a deterministic address based on the class hash and salt.
#[derive(Debug, Clone, Parser)]
pub struct UdcArgs {
    /// Universal Deployer Contract to use for deployment.
    ///
    /// Options:
    /// - `legacy`: The original UDC at 0x041a78e741e5af2fec34b695679bc6891742439f7afb8484ecd7766661ad02bf (deprecated)
    /// - `new`: The latest UDC at 0x02ceed65a4bd731034c01113685c831b01c15d7d432f71afb1cf1634b53a2125 (recommended)
    /// - `<address>`: Use a custom UDC contract address (must start with 0x)
    ///
    /// Examples:
    /// - `--udc new` (recommended)
    /// - `--udc legacy` (for compatibility)
    /// - `--udc 0x1234...` (for custom deployments)
    #[clap(
        long,
        default_value = "new",
        help = "Universal Deployer Contract to use for deployment. Options: 'legacy', 'new', or a hex address starting with `0x`."
    )]
    pub udc: String,
}

#[derive(Error, Debug)]
pub enum UdcError {
    #[error(
        "Invalid UDC option '{0}'. Must be 'legacy', 'new', or a hex address starting with 0x"
    )]
    InvalidUdc(String),
}

/// Attempts to convert the UDC arguments to a starknet-rs [`UdcSelector`].
impl TryFrom<UdcArgs> for UdcSelector {
    type Error = UdcError;

    fn try_from(value: UdcArgs) -> Result<Self, Self::Error> {
        if value.udc == "legacy" {
            Ok(UdcSelector::Legacy)
        } else if value.udc == "new" {
            Ok(UdcSelector::New)
        } else if value.udc.starts_with("0x") {
            let address =
                Felt::from_hex(&value.udc).map_err(|_| UdcError::InvalidUdc(value.udc))?;
            Ok(UdcSelector::Custom(address))
        } else {
            Err(UdcError::InvalidUdc(value.udc))
        }
    }
}
