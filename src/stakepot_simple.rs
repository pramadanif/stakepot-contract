//! StakePot - Simplified No-Loss Prize Pool Contract
//!
//! A streamlined version for initial deployment

use odra::prelude::*;
use odra::casper_types::U512;
use odra_modules::access::Ownable;

use crate::errors::StakePotError;

/// One week in seconds (draw interval)
const DRAW_INTERVAL: u64 = 7 * 24 * 60 * 60;

/// Minimum deposit amount (10 CSPR in motes)
const MIN_DEPOSIT: u64 = 10_000_000_000;

/// Participant information
#[odra::odra_type]
#[derive(Default)]
pub struct Participant {
    pub deposited: U512,
    pub tickets: U512,
    pub joined_at: u64,
    pub squad_id: u64,
    pub total_winnings: U512,
}

/// StakePot Main Contract
#[odra::module]
pub struct StakePot {
    ownable: SubModule<Ownable>,
    total_deposited: Var<U512>,
    total_tickets: Var<U512>,
    total_participants: Var<u64>,
    accumulated_yield: Var<U512>,
    is_paused: Var<bool>,
    validator: Var<Address>,
    current_round: Var<u64>,
    next_draw_time: Var<u64>,
    participants: Mapping<Address, Participant>,
    participant_list: Mapping<u64, Address>,
}

#[odra::module]
impl StakePot {
    /// Initialize the contract
    pub fn init(&mut self) {
        let owner = self.env().caller();
        self.ownable.init(owner);
        self.total_deposited.set(U512::zero());
        self.total_tickets.set(U512::zero());
        self.total_participants.set(0);
        self.accumulated_yield.set(U512::zero());
        self.is_paused.set(false);
        self.validator.set(owner); // Set owner as initial validator
        self.current_round.set(1);
        let now = self.env().get_block_time();
        self.next_draw_time.set(now + DRAW_INTERVAL);
    }

    /// Set validator address (owner only)
    pub fn set_validator(&mut self, validator: Address) {
        self.ownable.assert_owner(&self.env().caller());
        self.validator.set(validator);
    }

    /// Deposit CSPR to the pool
    #[odra(payable)]
    pub fn deposit(&mut self) {
        self.assert_not_paused();
        
        let caller = self.env().caller();
        let amount = self.env().attached_value();
        
        if amount < U512::from(MIN_DEPOSIT) {
            self.env().revert(StakePotError::DepositBelowMinimum);
        }
        
        let mut participant = self.participants.get(&caller).unwrap_or_default();
        let is_new = participant.deposited == U512::zero();
        
        participant.deposited = participant.deposited
            .checked_add(amount)
            .unwrap_or_else(|| self.env().revert(StakePotError::Overflow));
        participant.tickets = participant.tickets
            .checked_add(amount)
            .unwrap_or_else(|| self.env().revert(StakePotError::Overflow));
        
        if is_new {
            participant.joined_at = self.env().get_block_time();
            let count = self.total_participants.get_or_default();
            self.participant_list.set(&count, caller);
            self.total_participants.set(count + 1);
        }
        
        self.participants.set(&caller, participant);
        
        let total = self.total_deposited.get_or_default();
        self.total_deposited.set(total.checked_add(amount)
            .unwrap_or_else(|| self.env().revert(StakePotError::Overflow)));
        
        let tickets = self.total_tickets.get_or_default();
        self.total_tickets.set(tickets.checked_add(amount)
            .unwrap_or_else(|| self.env().revert(StakePotError::Overflow)));
    }

    /// Request withdrawal from the pool
    pub fn request_withdrawal(&mut self, amount: U512) {
        self.assert_not_paused();
        
        if amount == U512::zero() {
            self.env().revert(StakePotError::ZeroAmount);
        }
        
        let caller = self.env().caller();
        let mut participant = self.participants.get(&caller)
            .unwrap_or_else(|| self.env().revert(StakePotError::NotAParticipant));
        
        if participant.tickets < amount {
            self.env().revert(StakePotError::WithdrawExceedsBalance);
        }
        
        participant.tickets = participant.tickets
            .checked_sub(amount)
            .unwrap_or_else(|| self.env().revert(StakePotError::Overflow));
        
        self.participants.set(&caller, participant);
        
        // Transfer tokens back to user
        self.env().transfer_tokens(&caller, &amount);
    }

    /// Execute weekly prize draw
    pub fn execute_draw(&mut self) {
        self.ownable.assert_owner(&self.env().caller());
        
        let now = self.env().get_block_time();
        let next_draw = self.next_draw_time.get_or_default();
        
        if now < next_draw {
            self.env().revert(StakePotError::DrawNotReady);
        }
        
        let prize = self.accumulated_yield.get_or_default();
        if prize == U512::zero() {
            self.env().revert(StakePotError::NoYieldAvailable);
        }
        
        let participants_count = self.total_participants.get_or_default();
        if participants_count == 0 {
            self.env().revert(StakePotError::NotAParticipant);
        }
        
        // Simple random winner selection using block time
        let random_seed = now;
        let winner_index = random_seed % participants_count;
        
        let winner = self.participant_list.get(&winner_index)
            .unwrap_or_else(|| self.env().revert(StakePotError::NotAParticipant));
        
        // Transfer prize to winner
        self.env().transfer_tokens(&winner, &prize);
        
        // Reset accumulated yield
        self.accumulated_yield.set(U512::zero());
        
        // Update draw state
        let round = self.current_round.get_or_default();
        self.current_round.set(round + 1);
        self.next_draw_time.set(now + DRAW_INTERVAL);
    }

    /// Add yield to prize pool (called by owner)
    pub fn add_yield(&mut self, amount: U512) {
        self.ownable.assert_owner(&self.env().caller());
        
        let current = self.accumulated_yield.get_or_default();
        self.accumulated_yield.set(current.checked_add(amount)
            .unwrap_or_else(|| self.env().revert(StakePotError::Overflow)));
    }

    /// Pause the contract
    pub fn pause(&mut self) {
        self.ownable.assert_owner(&self.env().caller());
        self.is_paused.set(true);
    }

    /// Unpause the contract
    pub fn unpause(&mut self) {
        self.ownable.assert_owner(&self.env().caller());
        self.is_paused.set(false);
    }

    // ============ VIEW FUNCTIONS ============

    /// Get total deposited amount
    pub fn get_total_deposited(&self) -> U512 {
        self.total_deposited.get_or_default()
    }

    /// Get total participants
    pub fn get_total_participants(&self) -> u64 {
        self.total_participants.get_or_default()
    }

    /// Get accumulated yield
    pub fn get_accumulated_yield(&self) -> U512 {
        self.accumulated_yield.get_or_default()
    }

    /// Get next draw time
    pub fn get_next_draw_time(&self) -> u64 {
        self.next_draw_time.get_or_default()
    }

    /// Get current round
    pub fn get_current_round(&self) -> u64 {
        self.current_round.get_or_default()
    }

    /// Get participant info
    pub fn get_participant(&self, address: Address) -> Participant {
        self.participants.get(&address).unwrap_or_default()
    }

    /// Check if contract is paused
    pub fn is_paused(&self) -> bool {
        self.is_paused.get_or_default()
    }

    // ============ INTERNAL FUNCTIONS ============

    fn assert_not_paused(&self) {
        if self.is_paused.get_or_default() {
            self.env().revert(StakePotError::ContractPaused);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use odra::host::Deployer;

    #[test]
    fn test_init() {
        let env = odra_test::env();
        let validator = env.get_account(1);
        
        let contract = StakePotHostRef::deploy(&env, validator);
        
        assert_eq!(contract.get_total_deposited(), U512::zero());
        assert_eq!(contract.get_total_participants(), 0);
        assert_eq!(contract.get_current_round(), 1);
    }
}
