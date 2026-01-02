//! Error definitions for StakePot contract

use odra::prelude::*;

/// StakePot specific errors
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
#[repr(u16)]
pub enum StakePotError {
    /// Insufficient balance for operation
    InsufficientBalance = 1,
    /// Deposit amount is below minimum
    DepositBelowMinimum = 2,
    /// Withdraw amount exceeds balance
    WithdrawExceedsBalance = 3,
    /// User is not a participant
    NotAParticipant = 4,
    /// Draw is not ready yet
    DrawNotReady = 5,
    /// No yield available for prize
    NoYieldAvailable = 6,
    /// Squad already exists
    SquadAlreadyExists = 7,
    /// Squad not found
    SquadNotFound = 8,
    /// Squad is full (max 5 members)
    SquadFull = 9,
    /// User already in a squad
    UserAlreadyInSquad = 10,
    /// User not in squad
    UserNotInSquad = 11,
    /// Only admin can perform this action
    OnlyAdmin = 12,
    /// Only squad admin can perform this action
    OnlySquadAdmin = 13,
    /// Cannot leave squad during active round
    CannotLeaveDuringRound = 14,
    /// Invalid validator address
    InvalidValidator = 15,
    /// Unbonding period not complete
    UnbondingNotComplete = 16,
    /// Zero amount not allowed
    ZeroAmount = 17,
    /// Overflow error
    Overflow = 18,
    /// Contract paused
    ContractPaused = 19,
    /// Invalid round
    InvalidRound = 20,
}

impl From<StakePotError> for OdraError {
    fn from(error: StakePotError) -> Self {
        #[cfg(target_arch = "wasm32")]
        return OdraError::user(error as u16);
        
        #[cfg(not(target_arch = "wasm32"))]
        return OdraError::user(error as u16, "StakePotError");
    }
}
