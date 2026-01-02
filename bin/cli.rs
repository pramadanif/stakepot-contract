//! CLI for interacting with StakePot contract on livenet.
use stakepot_contract::StakePot;
use odra::host::{HostEnv, NoArgs};
use odra_cli::{
    deploy::DeployScript,
    DeployedContractsContainer, DeployerExt,
    OdraCli, 
};

/// Deploys the StakePot contract
pub struct StakePotDeployScript;

impl DeployScript for StakePotDeployScript {
    fn deploy(
        &self,
        env: &HostEnv,
        container: &mut DeployedContractsContainer
    ) -> Result<(), odra_cli::deploy::Error> {
        let _stakepot = StakePot::load_or_deploy(
            &env,
            NoArgs,
            container,
            500_000_000_000 // 500 CSPR gas limit
        )?;
        Ok(())
    }
}

/// Main function to run the CLI tool.
pub fn main() {
    OdraCli::new()
        .about("CLI tool for StakePot smart contract")
        .deploy(StakePotDeployScript)
        .contract::<StakePot>()
        .build()
        .run();
}
