//! Type definitions for StakePot contract

use odra::prelude::*;
use odra::casper_types::U256;

/// Participant information
#[odra::odra_type]
#[derive(Default)]
pub struct Participant {
    /// Total deposited amount (principal)
    pub deposited: U256,
    /// cPOT token balance (tickets)
    pub tickets: U256,
    /// Timestamp of first deposit
    pub joined_at: u64,
    /// Squad ID (0 = no squad)
    pub squad_id: u64,
    /// Total winnings accumulated
    pub total_winnings: U256,
    /// Pending withdrawal amount (in unbonding)
    pub pending_withdrawal: U256,
    /// Timestamp when withdrawal will be available
    pub withdrawal_available_at: u64,
}

/// Squad information
#[odra::odra_type]
pub struct Squad {
    /// Unique squad ID
    pub id: u64,
    /// Squad name
    pub name: String,
    /// Squad admin (creator)
    pub admin: Address,
    /// Number of members (max 5)
    pub member_count: u8,
    /// Total wins by squad members
    pub total_wins: u64,
    /// Total prize amount won
    pub total_won: U256,
    /// Timestamp when squad was created
    pub created_at: u64,
    /// Invite code for joining
    pub invite_code: String,
    /// Whether squad is active
    pub is_active: bool,
}

/// Draw round information
#[odra::odra_type]
#[derive(Default)]
pub struct DrawRound {
    /// Round number
    pub round: u64,
    /// Total pool size at draw time
    pub total_pool: U256,
    /// Prize amount (accumulated yield)
    pub prize_amount: U256,
    /// Winner address (zero if not drawn yet)
    pub winner: Option<Address>,
    /// Winner's squad ID (0 if no squad)
    pub winner_squad_id: u64,
    /// Squad bonus amount (5% of prize)
    pub squad_bonus: U256,
    /// Timestamp when draw was executed
    pub drawn_at: u64,
    /// Random seed used for selection
    pub random_seed: U256,
    /// Total participants at draw time
    pub participant_count: u64,
}

/// Pool statistics
#[odra::odra_type]
pub struct PoolStats {
    /// Total value locked
    pub total_deposited: U256,
    /// Total cPOT tokens minted
    pub total_tickets: U256,
    /// Total participants
    pub total_participants: u64,
    /// Total squads
    pub total_squads: u64,
    /// Current round number
    pub current_round: u64,
    /// Total prizes distributed
    pub total_prizes_distributed: U256,
    /// Accumulated yield (current prize pool)
    pub accumulated_yield: U256,
    /// Next draw timestamp
    pub next_draw_time: u64,
    /// Validator address for delegation
    pub validator: Address,
}

/// Withdrawal request
#[odra::odra_type]
pub struct WithdrawalRequest {
    /// User address
    pub user: Address,
    /// Amount to withdraw
    pub amount: U256,
    /// Request timestamp
    pub requested_at: u64,
    /// Available timestamp (after unbonding)
    pub available_at: u64,
    /// Whether claimed
    pub claimed: bool,
}

/// Squad member information
#[odra::odra_type]
pub struct SquadMember {
    /// Member address
    pub address: Address,
    /// Role (0 = member, 1 = admin)
    pub role: u8,
    /// Joined timestamp
    pub joined_at: u64,
    /// Ticket count when joined
    pub tickets_at_join: U256,
}
