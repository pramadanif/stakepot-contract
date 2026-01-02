//! Event definitions for StakePot contract

use odra::prelude::*;
use odra::casper_types::U256;

/// Emitted when a user deposits CSPR
#[odra::event]
pub struct Deposited {
    /// User who deposited
    pub user: Address,
    /// Amount deposited
    pub amount: U256,
    /// Total tickets after deposit
    pub total_tickets: U256,
    /// Timestamp
    pub timestamp: u64,
}

/// Emitted when a user requests withdrawal
#[odra::event]
pub struct WithdrawalRequested {
    /// User who requested
    pub user: Address,
    /// Amount to withdraw
    pub amount: U256,
    /// When withdrawal will be available
    pub available_at: u64,
    /// Timestamp
    pub timestamp: u64,
}

/// Emitted when a withdrawal is claimed
#[odra::event]
pub struct WithdrawalClaimed {
    /// User who claimed
    pub user: Address,
    /// Amount claimed
    pub amount: U256,
    /// Timestamp
    pub timestamp: u64,
}

/// Emitted when a draw is executed
#[odra::event]
pub struct DrawExecuted {
    /// Round number
    pub round: u64,
    /// Winner address
    pub winner: Address,
    /// Prize amount
    pub prize_amount: U256,
    /// Winner's squad ID
    pub squad_id: u64,
    /// Squad bonus amount
    pub squad_bonus: U256,
    /// Timestamp
    pub timestamp: u64,
}

/// Emitted when a squad is created
#[odra::event]
pub struct SquadCreated {
    /// Squad ID
    pub squad_id: u64,
    /// Squad name
    pub name: String,
    /// Admin address
    pub admin: Address,
    /// Invite code
    pub invite_code: String,
    /// Timestamp
    pub timestamp: u64,
}

/// Emitted when user joins a squad
#[odra::event]
pub struct SquadJoined {
    /// Squad ID
    pub squad_id: u64,
    /// Member address
    pub member: Address,
    /// Current member count
    pub member_count: u8,
    /// Timestamp
    pub timestamp: u64,
}

/// Emitted when user leaves a squad
#[odra::event]
pub struct SquadLeft {
    /// Squad ID
    pub squad_id: u64,
    /// Member address
    pub member: Address,
    /// Timestamp
    pub timestamp: u64,
}

/// Emitted when squad bonus is distributed
#[odra::event]
pub struct SquadBonusDistributed {
    /// Squad ID
    pub squad_id: u64,
    /// Winner address
    pub winner: Address,
    /// Total bonus amount
    pub total_bonus: U256,
    /// Per member bonus
    pub per_member_bonus: U256,
    /// Timestamp
    pub timestamp: u64,
}

/// Emitted when yield is harvested from staking
#[odra::event]
pub struct YieldHarvested {
    /// Amount harvested
    pub amount: U256,
    /// Total accumulated yield
    pub total_accumulated: U256,
    /// Timestamp
    pub timestamp: u64,
}

/// Emitted when funds are delegated to validator
#[odra::event]
pub struct Delegated {
    /// Validator address
    pub validator: Address,
    /// Amount delegated
    pub amount: U256,
    /// Timestamp
    pub timestamp: u64,
}

/// Emitted when funds are undelegated from validator
#[odra::event]
pub struct Undelegated {
    /// Validator address
    pub validator: Address,
    /// Amount undelegated
    pub amount: U256,
    /// Timestamp
    pub timestamp: u64,
}
