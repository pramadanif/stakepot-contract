//! StakePot - Main No-Loss Prize Pool Contract
//!
//! Core contract that manages:
//! - User deposits and withdrawals
//! - cPOT token minting/burning
//! - Staking delegation to validators
//! - Prize draws using VRF
//! - Squad management and bonuses

use odra::prelude::*;
use odra::casper_types::U256;
use odra_modules::access::Ownable;

use crate::errors::StakePotError;
use crate::types::*;
use crate::events::*;

/// One week in seconds (draw interval)
const DRAW_INTERVAL: u64 = 7 * 24 * 60 * 60;

/// Unbonding period (14 days for Casper)
const UNBONDING_PERIOD: u64 = 14 * 24 * 60 * 60;

/// Minimum deposit amount (10 CSPR)
const MIN_DEPOSIT: u64 = 10_000_000_000; // 10 CSPR in motes

/// Maximum squad size
const MAX_SQUAD_SIZE: u8 = 5;

/// Squad bonus percentage (5%)
const SQUAD_BONUS_PERCENT: u64 = 5;

/// StakePot Main Contract
#[odra::module]
pub struct StakePot {
    // ============ Access Control ============
    ownable: SubModule<Ownable>,
    
    // ============ Pool State ============
    /// Total deposited CSPR
    total_deposited: Var<U256>,
    /// Total cPOT tickets
    total_tickets: Var<U256>,
    /// Total participants count
    total_participants: Var<u64>,
    /// Accumulated yield for prize pool
    accumulated_yield: Var<U256>,
    /// Total prizes distributed
    total_prizes_distributed: Var<U256>,
    /// Contract paused state
    is_paused: Var<bool>,
    
    // ============ Validator ============
    /// Validator address for delegation
    validator: Var<Address>,
    /// Total delegated amount
    total_delegated: Var<U256>,
    
    // ============ Draw State ============
    /// Current round number
    current_round: Var<u64>,
    /// Next draw timestamp
    next_draw_time: Var<u64>,
    /// Draw rounds history
    draw_rounds: Mapping<u64, DrawRound>,
    
    // ============ Participants ============
    /// Participant data
    participants: Mapping<Address, Participant>,
    
    // ============ Squads ============
    /// Squad counter
    squad_counter: Var<u64>,
    /// Squad data
    squads: Mapping<u64, Squad>,
}

#[odra::module]
impl StakePot {
    // ============ INITIALIZATION ============
    
    /// Initialize the contract
    pub fn init(&mut self, validator: Address) {
        self.ownable.init();
        
        // Initialize state
        self.total_deposited.set(U256::zero());
        self.total_tickets.set(U256::zero());
        self.total_participants.set(0);
        self.accumulated_yield.set(U256::zero());
        self.total_prizes_distributed.set(U256::zero());
        self.is_paused.set(false);
        
        // Set validator
        self.validator.set(validator);
        self.total_delegated.set(U256::zero());
        
        // Initialize draw state
        self.current_round.set(1);
        let now = self.env().get_block_time();
        self.next_draw_time.set(now + DRAW_INTERVAL);
        
        // Initialize counters
        self.squad_counter.set(0);
        self.withdrawal_counter.set(0);
    }

    /// Set cPOT token contract address
    pub fn set_cpot_token(&mut self, token_address: Address) {
        self.ownable.assert_owner(&self.env().caller());
        self.cpot_token.set(token_address);
    }

    // ============ DEPOSIT & WITHDRAW ============
    
    /// Deposit CSPR to the pool
    #[odra(payable)]
    pub fn deposit(&mut self) {
        self.assert_not_paused();
        
        let caller = self.env().caller();
        let amount = self.env().attached_value();
        
        // Check minimum deposit
        if amount < U256::from(MIN_DEPOSIT) {
            self.env().revert(StakePotError::DepositBelowMinimum);
        }
        
        let mut participant = self.participants.get(&caller).unwrap_or_default();
        let is_new = participant.deposited == U256::zero();
        
        // Update participant
        participant.deposited = participant.deposited
            .checked_add(amount)
            .unwrap_or_revert(&self.env());
        participant.tickets = participant.tickets
            .checked_add(amount)
            .unwrap_or_revert(&self.env());
        
        if is_new {
            participant.joined_at = self.env().get_block_time();
            
            // Add to participant list
            let count = self.total_participants.get_or_default();
            self.participant_list.set(&count, caller);
            self.participant_index.set(&caller, count);
            self.total_participants.set(count + 1);
        }
        
        self.participants.set(&caller, participant.clone());
        
        // Update totals
        let total = self.total_deposited.get_or_default();
        self.total_deposited.set(total.checked_add(amount).unwrap_or_revert(&self.env()));
        
        let tickets = self.total_tickets.get_or_default();
        self.total_tickets.set(tickets.checked_add(amount).unwrap_or_revert(&self.env()));
        
        // Mint cPOT tokens
        // In production, call the cPOT token contract
        // self.mint_cpot(caller, amount);
        
        // Emit event
        self.env().emit_event(Deposited {
            user: caller,
            amount,
            total_tickets: participant.tickets,
            timestamp: self.env().get_block_time(),
        });
        
        // Auto-delegate to validator (simplified)
        // In production, this would call Casper's auction contract
        // self.delegate_to_validator(amount);
    }

    /// Request withdrawal from the pool
    pub fn request_withdrawal(&mut self, amount: U256) {
        self.assert_not_paused();
        
        if amount == U256::zero() {
            self.env().revert(StakePotError::ZeroAmount);
        }
        
        let caller = self.env().caller();
        let mut participant = self.participants.get(&caller)
            .unwrap_or_revert_with(&self.env(), StakePotError::NotAParticipant);
        
        if participant.tickets < amount {
            self.env().revert(StakePotError::WithdrawExceedsBalance);
        }
        
        let now = self.env().get_block_time();
        let available_at = now + UNBONDING_PERIOD;
        
        // Update participant
        participant.tickets = participant.tickets
            .checked_sub(amount)
            .unwrap_or_revert(&self.env());
        participant.pending_withdrawal = participant.pending_withdrawal
            .checked_add(amount)
            .unwrap_or_revert(&self.env());
        participant.withdrawal_available_at = available_at;
        
        self.participants.set(&caller, participant);
        
        // Create withdrawal request
        let counter = self.withdrawal_counter.get_or_default();
        let request = WithdrawalRequest {
            user: caller,
            amount,
            requested_at: now,
            available_at,
            claimed: false,
        };
        self.withdrawals.set(&counter, request);
        self.withdrawal_counter.set(counter + 1);
        
        // Update totals
        let tickets = self.total_tickets.get_or_default();
        self.total_tickets.set(tickets.checked_sub(amount).unwrap_or_revert(&self.env()));
        
        // Burn cPOT tokens
        // self.burn_cpot(caller, amount);
        
        // Emit event
        self.env().emit_event(WithdrawalRequested {
            user: caller,
            amount,
            available_at,
            timestamp: now,
        });
        
        // Request undelegation from validator
        // self.undelegate_from_validator(amount);
    }

    /// Claim completed withdrawal
    pub fn claim_withdrawal(&mut self, withdrawal_id: u64) {
        let mut request = self.withdrawals.get(&withdrawal_id)
            .unwrap_or_revert_with(&self.env(), StakePotError::NotAParticipant);
        
        let caller = self.env().caller();
        if request.user != caller {
            self.env().revert(StakePotError::NotAParticipant);
        }
        
        if request.claimed {
            self.env().revert(StakePotError::WithdrawExceedsBalance);
        }
        
        let now = self.env().get_block_time();
        if now < request.available_at {
            self.env().revert(StakePotError::UnbondingNotComplete);
        }
        
        // Mark as claimed
        request.claimed = true;
        self.withdrawals.set(&withdrawal_id, request.clone());
        
        // Update participant
        let mut participant = self.participants.get(&caller).unwrap_or_default();
        participant.pending_withdrawal = participant.pending_withdrawal
            .checked_sub(request.amount)
            .unwrap_or_revert(&self.env());
        participant.deposited = participant.deposited
            .checked_sub(request.amount)
            .unwrap_or_revert(&self.env());
        self.participants.set(&caller, participant);
        
        // Update totals
        let total = self.total_deposited.get_or_default();
        self.total_deposited.set(total.checked_sub(request.amount).unwrap_or_revert(&self.env()));
        
        // Transfer CSPR to user
        self.env().transfer_tokens(&caller, &request.amount);
        
        // Emit event
        self.env().emit_event(WithdrawalClaimed {
            user: caller,
            amount: request.amount,
            timestamp: now,
        });
    }

    // ============ PRIZE DRAW ============
    
    /// Execute the weekly prize draw
    pub fn execute_draw(&mut self) {
        self.assert_not_paused();
        
        let now = self.env().get_block_time();
        let next_draw = self.next_draw_time.get_or_default();
        
        if now < next_draw {
            self.env().revert(StakePotError::DrawNotReady);
        }
        
        let yield_amount = self.accumulated_yield.get_or_default();
        if yield_amount == U256::zero() {
            self.env().revert(StakePotError::NoYieldAvailable);
        }
        
        let participant_count = self.total_participants.get_or_default();
        if participant_count == 0 {
            self.env().revert(StakePotError::NoYieldAvailable);
        }
        
        // Generate random winner using VRF-like mechanism
        // In production, use proper VRF or commit-reveal scheme
        let random_seed = self.generate_random_seed();
        let winner_index = (random_seed.low_u64() % participant_count) as u64;
        let winner = self.participant_list.get(&winner_index)
            .unwrap_or_revert(&self.env());
        
        let mut winner_participant = self.participants.get(&winner).unwrap_or_default();
        let winner_squad_id = winner_participant.squad_id;
        
        // Calculate squad bonus if winner is in a squad
        let mut squad_bonus = U256::zero();
        if winner_squad_id > 0 {
            squad_bonus = yield_amount
                .checked_mul(U256::from(SQUAD_BONUS_PERCENT))
                .unwrap_or_revert(&self.env())
                .checked_div(U256::from(100))
                .unwrap_or_revert(&self.env());
            
            // Distribute bonus to squad members
            self.distribute_squad_bonus(winner_squad_id, winner, squad_bonus);
        }
        
        // Prize for winner (yield minus squad bonus)
        let winner_prize = yield_amount.checked_sub(squad_bonus).unwrap_or_revert(&self.env());
        
        // Update winner
        winner_participant.total_winnings = winner_participant.total_winnings
            .checked_add(winner_prize)
            .unwrap_or_revert(&self.env());
        self.participants.set(&winner, winner_participant);
        
        // Transfer prize to winner
        self.env().transfer_tokens(&winner, &winner_prize);
        
        // Record draw
        let round = self.current_round.get_or_default();
        let draw_round = DrawRound {
            round,
            total_pool: self.total_deposited.get_or_default(),
            prize_amount: yield_amount,
            winner: Some(winner),
            winner_squad_id,
            squad_bonus,
            drawn_at: now,
            random_seed,
            participant_count,
        };
        self.draw_rounds.set(&round, draw_round);
        
        // Update state
        self.current_round.set(round + 1);
        self.next_draw_time.set(now + DRAW_INTERVAL);
        self.accumulated_yield.set(U256::zero());
        
        let total_prizes = self.total_prizes_distributed.get_or_default();
        self.total_prizes_distributed.set(total_prizes.checked_add(yield_amount).unwrap_or_revert(&self.env()));
        
        // Emit event
        self.env().emit_event(DrawExecuted {
            round,
            winner,
            prize_amount: yield_amount,
            squad_id: winner_squad_id,
            squad_bonus,
            timestamp: now,
        });
    }

    /// Generate random seed (simplified - use VRF in production)
    fn generate_random_seed(&self) -> U256 {
        let block_time = self.env().get_block_time();
        let total_tickets = self.total_tickets.get_or_default();
        let participants = self.total_participants.get_or_default();
        
        // Combine multiple entropy sources
        // In production, use Casper's proper randomness or external VRF
        let seed = U256::from(block_time)
            .checked_add(total_tickets)
            .unwrap_or_default()
            .checked_add(U256::from(participants))
            .unwrap_or_default();
        
        seed
    }

    /// Distribute squad bonus to non-winning members
    fn distribute_squad_bonus(&mut self, squad_id: u64, winner: Address, total_bonus: U256) {
        let squad = self.squads.get(&squad_id).unwrap_or_default();
        if squad.member_count <= 1 {
            return;
        }
        
        // Bonus per non-winning member
        let non_winning_count = squad.member_count - 1;
        let per_member = total_bonus
            .checked_div(U256::from(non_winning_count))
            .unwrap_or_default();
        
        // Distribute to each member except winner
        for i in 0..squad.member_count {
            let member = self.squad_members.get(&(squad_id, i)).unwrap_or_default();
            if member.address != winner {
                // Transfer bonus
                self.env().transfer_tokens(&member.address, &per_member);
            }
        }
        
        // Update squad stats
        let mut squad = squad;
        squad.total_wins += 1;
        squad.total_won = squad.total_won.checked_add(total_bonus).unwrap_or_default();
        self.squads.set(&squad_id, squad);
        
        // Emit event
        self.env().emit_event(SquadBonusDistributed {
            squad_id,
            winner,
            total_bonus,
            per_member_bonus: per_member,
            timestamp: self.env().get_block_time(),
        });
    }

    // ============ SQUAD MANAGEMENT ============
    
    /// Create a new squad
    pub fn create_squad(&mut self, name: String) {
        self.assert_not_paused();
        
        let caller = self.env().caller();
        
        // Check user has deposits
        let participant = self.participants.get(&caller)
            .unwrap_or_revert_with(&self.env(), StakePotError::NotAParticipant);
        
        // Check user not already in a squad
        if participant.squad_id > 0 {
            self.env().revert(StakePotError::UserAlreadyInSquad);
        }
        
        // Check squad name not taken
        if self.squad_names.get(&name).is_some() {
            self.env().revert(StakePotError::SquadAlreadyExists);
        }
        
        // Generate unique invite code
        let counter = self.squad_counter.get_or_default() + 1;
        let invite_code = self.generate_invite_code(counter);
        
        // Create squad
        let now = self.env().get_block_time();
        let squad = Squad {
            id: counter,
            name: name.clone(),
            admin: caller,
            member_count: 1,
            total_wins: 0,
            total_won: U256::zero(),
            created_at: now,
            invite_code: invite_code.clone(),
            is_active: true,
        };
        
        // Store squad
        self.squads.set(&counter, squad);
        self.squad_names.set(&name, counter);
        self.invite_codes.set(&invite_code, counter);
        self.squad_counter.set(counter);
        
        // Add creator as first member (admin)
        let member = SquadMember {
            address: caller,
            role: 1, // Admin
            joined_at: now,
            tickets_at_join: participant.tickets,
        };
        self.squad_members.set(&(counter, 0), member);
        
        // Update participant
        let mut participant = participant;
        participant.squad_id = counter;
        self.participants.set(&caller, participant);
        
        // Emit event
        self.env().emit_event(SquadCreated {
            squad_id: counter,
            name,
            admin: caller,
            invite_code,
            timestamp: now,
        });
    }

    /// Join a squad using invite code
    pub fn join_squad(&mut self, invite_code: String) {
        self.assert_not_paused();
        
        let caller = self.env().caller();
        
        // Get squad ID from invite code
        let squad_id = self.invite_codes.get(&invite_code)
            .unwrap_or_revert_with(&self.env(), StakePotError::SquadNotFound);
        
        let mut squad = self.squads.get(&squad_id)
            .unwrap_or_revert_with(&self.env(), StakePotError::SquadNotFound);
        
        // Check squad not full
        if squad.member_count >= MAX_SQUAD_SIZE {
            self.env().revert(StakePotError::SquadFull);
        }
        
        // Check user has deposits and not in another squad
        let mut participant = self.participants.get(&caller)
            .unwrap_or_revert_with(&self.env(), StakePotError::NotAParticipant);
        
        if participant.squad_id > 0 {
            self.env().revert(StakePotError::UserAlreadyInSquad);
        }
        
        let now = self.env().get_block_time();
        
        // Add member
        let member = SquadMember {
            address: caller,
            role: 0, // Member
            joined_at: now,
            tickets_at_join: participant.tickets,
        };
        self.squad_members.set(&(squad_id, squad.member_count), member);
        
        // Update squad
        squad.member_count += 1;
        self.squads.set(&squad_id, squad.clone());
        
        // Update participant
        participant.squad_id = squad_id;
        self.participants.set(&caller, participant);
        
        // Emit event
        self.env().emit_event(SquadJoined {
            squad_id,
            member: caller,
            member_count: squad.member_count,
            timestamp: now,
        });
    }

    /// Leave current squad
    pub fn leave_squad(&mut self) {
        let caller = self.env().caller();
        
        let mut participant = self.participants.get(&caller)
            .unwrap_or_revert_with(&self.env(), StakePotError::NotAParticipant);
        
        let squad_id = participant.squad_id;
        if squad_id == 0 {
            self.env().revert(StakePotError::UserNotInSquad);
        }
        
        let mut squad = self.squads.get(&squad_id)
            .unwrap_or_revert_with(&self.env(), StakePotError::SquadNotFound);
        
        // Admin cannot leave (must transfer or disband)
        if squad.admin == caller && squad.member_count > 1 {
            self.env().revert(StakePotError::OnlySquadAdmin);
        }
        
        // Remove from squad
        // In production, implement proper member removal with array compaction
        squad.member_count -= 1;
        
        if squad.member_count == 0 {
            squad.is_active = false;
        }
        
        self.squads.set(&squad_id, squad);
        
        // Update participant
        participant.squad_id = 0;
        self.participants.set(&caller, participant);
        
        // Emit event
        self.env().emit_event(SquadLeft {
            squad_id,
            member: caller,
            timestamp: self.env().get_block_time(),
        });
    }

    /// Generate invite code from counter
    fn generate_invite_code(&self, counter: u64) -> String {
        // Simple alphanumeric code generation
        // In production, use more secure method
        let time = self.env().get_block_time();
        format!("SP{:04X}{:04X}", counter, (time % 65536))
    }

    // ============ YIELD MANAGEMENT ============
    
    /// Add yield to the prize pool (called by admin/automation)
    pub fn add_yield(&mut self, amount: U256) {
        self.ownable.assert_owner(&self.env().caller());
        
        if amount == U256::zero() {
            self.env().revert(StakePotError::ZeroAmount);
        }
        
        let current = self.accumulated_yield.get_or_default();
        let new_total = current.checked_add(amount).unwrap_or_revert(&self.env());
        self.accumulated_yield.set(new_total);
        
        // Emit event
        self.env().emit_event(YieldHarvested {
            amount,
            total_accumulated: new_total,
            timestamp: self.env().get_block_time(),
        });
    }

    // ============ VIEW FUNCTIONS ============
    
    /// Get pool statistics
    pub fn get_pool_stats(&self) -> PoolStats {
        PoolStats {
            total_deposited: self.total_deposited.get_or_default(),
            total_tickets: self.total_tickets.get_or_default(),
            total_participants: self.total_participants.get_or_default(),
            total_squads: self.squad_counter.get_or_default(),
            current_round: self.current_round.get_or_default(),
            total_prizes_distributed: self.total_prizes_distributed.get_or_default(),
            accumulated_yield: self.accumulated_yield.get_or_default(),
            next_draw_time: self.next_draw_time.get_or_default(),
            validator: self.validator.get_or_revert(),
        }
    }

    /// Get participant info
    pub fn get_participant(&self, address: Address) -> Participant {
        self.participants.get(&address).unwrap_or_default()
    }

    /// Get squad info
    pub fn get_squad(&self, squad_id: u64) -> Squad {
        self.squads.get(&squad_id).unwrap_or_default()
    }

    /// Get squad by invite code
    pub fn get_squad_by_invite(&self, invite_code: String) -> Squad {
        let squad_id = self.invite_codes.get(&invite_code).unwrap_or_default();
        self.squads.get(&squad_id).unwrap_or_default()
    }

    /// Get draw round info
    pub fn get_draw_round(&self, round: u64) -> DrawRound {
        self.draw_rounds.get(&round).unwrap_or_default()
    }

    /// Get current round
    pub fn get_current_round(&self) -> u64 {
        self.current_round.get_or_default()
    }

    /// Get next draw time
    pub fn get_next_draw_time(&self) -> u64 {
        self.next_draw_time.get_or_default()
    }

    /// Get accumulated yield
    pub fn get_accumulated_yield(&self) -> U256 {
        self.accumulated_yield.get_or_default()
    }

    /// Calculate win chance for a participant
    pub fn get_win_chance(&self, address: Address) -> (U256, U256) {
        let participant = self.participants.get(&address).unwrap_or_default();
        let total = self.total_tickets.get_or_default();
        
        if total == U256::zero() {
            return (U256::zero(), U256::one());
        }
        
        // Return as fraction (tickets, total)
        (participant.tickets, total)
    }

    // ============ ADMIN FUNCTIONS ============
    
    /// Update validator address
    pub fn set_validator(&mut self, new_validator: Address) {
        self.ownable.assert_owner(&self.env().caller());
        self.validator.set(new_validator);
    }

    /// Pause/unpause contract
    pub fn set_paused(&mut self, paused: bool) {
        self.ownable.assert_owner(&self.env().caller());
        self.is_paused.set(paused);
    }

    /// Check if paused
    pub fn is_paused(&self) -> bool {
        self.is_paused.get_or_default()
    }

    /// Assert contract is not paused
    fn assert_not_paused(&self) {
        if self.is_paused.get_or_default() {
            self.env().revert(StakePotError::ContractPaused);
        }
    }

    /// Emergency withdraw (admin only)
    pub fn emergency_withdraw(&mut self, to: Address, amount: U256) {
        self.ownable.assert_owner(&self.env().caller());
        self.env().transfer_tokens(&to, &amount);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use odra::host::{Deployer, HostEnv};

    fn setup() -> (HostEnv, StakePotHostRef) {
        let env = odra_test::env();
        let validator = env.get_account(0);
        let contract = StakePotHostRef::deploy(&env, validator);
        (env, contract)
    }

    #[test]
    fn test_deposit() {
        let (env, mut contract) = setup();
        let user = env.get_account(1);
        
        env.set_caller(user);
        contract.with_tokens(U256::from(100_000_000_000u64)).deposit(); // 100 CSPR
        
        let participant = contract.get_participant(user);
        assert_eq!(participant.deposited, U256::from(100_000_000_000u64));
        assert_eq!(participant.tickets, U256::from(100_000_000_000u64));
    }

    #[test]
    fn test_create_squad() {
        let (env, mut contract) = setup();
        let user = env.get_account(1);
        
        // First deposit
        env.set_caller(user);
        contract.with_tokens(U256::from(100_000_000_000u64)).deposit();
        
        // Create squad
        contract.create_squad("TestSquad".to_string());
        
        let participant = contract.get_participant(user);
        assert!(participant.squad_id > 0);
        
        let squad = contract.get_squad(participant.squad_id);
        assert_eq!(squad.name, "TestSquad");
        assert_eq!(squad.member_count, 1);
    }

    #[test]
    fn test_pool_stats() {
        let (env, mut contract) = setup();
        let user1 = env.get_account(1);
        let user2 = env.get_account(2);
        
        env.set_caller(user1);
        contract.with_tokens(U256::from(100_000_000_000u64)).deposit();
        
        env.set_caller(user2);
        contract.with_tokens(U256::from(50_000_000_000u64)).deposit();
        
        let stats = contract.get_pool_stats();
        assert_eq!(stats.total_deposited, U256::from(150_000_000_000u64));
        assert_eq!(stats.total_participants, 2);
    }
}
