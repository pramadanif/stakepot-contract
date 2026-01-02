//! StakePot - No-Loss Prize Pool Contract
//! 
//! This contract implements a no-loss lottery system where:
//! - Users deposit CSPR and receive cPOT tokens (tickets)
//! - Deposited CSPR is delegated to validators for staking rewards
//! - Weekly draws distribute accumulated staking rewards to one lucky winner
//! - Users can withdraw their principal at any time (after unbonding period)

#![cfg_attr(not(test), no_std)]
#![cfg_attr(not(test), no_main)]
extern crate alloc;

pub mod stakepot_simple;
pub mod errors;

pub use stakepot_simple::StakePot;
