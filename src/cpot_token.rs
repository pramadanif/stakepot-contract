//! cPOT Token - Ticket Token for StakePot
//! 
//! cPOT represents participation tickets in the StakePot prize pool.
//! 1 CSPR deposited = 1 cPOT minted
//! cPOT is non-transferable to prevent ticket manipulation

use odra::prelude::*;
use odra::casper_types::U256;
use odra_modules::access::Ownable;

use crate::errors::StakePotError;

/// cPOT Token Events
#[odra::event]
pub struct Transfer {
    pub from: Option<Address>,
    pub to: Option<Address>,
    pub amount: U256,
}

#[odra::event]
pub struct Approval {
    pub owner: Address,
    pub spender: Address,
    pub amount: U256,
}

/// cPOT Token Contract
#[odra::module]
pub struct CpotToken {
    /// Token name
    name: Var<String>,
    /// Token symbol
    symbol: Var<String>,
    /// Token decimals
    decimals: Var<u8>,
    /// Total supply
    total_supply: Var<U256>,
    /// Balance mapping
    balances: Mapping<Address, U256>,
    /// Allowance mapping
    allowances: Mapping<(Address, Address), U256>,
    /// StakePot contract address (only minter)
    stakepot_contract: Var<Address>,
    /// Access control
    ownable: SubModule<Ownable>,
}

#[odra::module]
impl CpotToken {
    /// Initialize the token
    pub fn init(&mut self, stakepot_contract: Address) {
        self.name.set("StakePot Ticket".to_string());
        self.symbol.set("cPOT".to_string());
        self.decimals.set(9); // Same as CSPR
        self.total_supply.set(U256::zero());
        self.stakepot_contract.set(stakepot_contract);
        self.ownable.init();
    }

    /// Get token name
    pub fn name(&self) -> String {
        self.name.get_or_default()
    }

    /// Get token symbol
    pub fn symbol(&self) -> String {
        self.symbol.get_or_default()
    }

    /// Get token decimals
    pub fn decimals(&self) -> u8 {
        self.decimals.get_or_default()
    }

    /// Get total supply
    pub fn total_supply(&self) -> U256 {
        self.total_supply.get_or_default()
    }

    /// Get balance of an address
    pub fn balance_of(&self, owner: Address) -> U256 {
        self.balances.get(&owner).unwrap_or_default()
    }

    /// Get allowance
    pub fn allowance(&self, owner: Address, spender: Address) -> U256 {
        self.allowances.get(&(owner, spender)).unwrap_or_default()
    }

    /// Mint tokens (only StakePot contract can call)
    pub fn mint(&mut self, to: Address, amount: U256) {
        let caller = self.env().caller();
        let stakepot = self.stakepot_contract.get_or_revert();
        
        // Only StakePot contract can mint
        if caller != stakepot {
            self.env().revert(StakePotError::OnlyAdmin);
        }

        let current_balance = self.balances.get(&to).unwrap_or_default();
        let new_balance = current_balance
            .checked_add(amount)
            .unwrap_or_revert(&self.env());
        
        self.balances.set(&to, new_balance);
        
        let current_supply = self.total_supply.get_or_default();
        let new_supply = current_supply
            .checked_add(amount)
            .unwrap_or_revert(&self.env());
        self.total_supply.set(new_supply);

        self.env().emit_event(Transfer {
            from: None,
            to: Some(to),
            amount,
        });
    }

    /// Burn tokens (only StakePot contract can call)
    pub fn burn(&mut self, from: Address, amount: U256) {
        let caller = self.env().caller();
        let stakepot = self.stakepot_contract.get_or_revert();
        
        // Only StakePot contract can burn
        if caller != stakepot {
            self.env().revert(StakePotError::OnlyAdmin);
        }

        let current_balance = self.balances.get(&from).unwrap_or_default();
        if current_balance < amount {
            self.env().revert(StakePotError::InsufficientBalance);
        }
        
        let new_balance = current_balance
            .checked_sub(amount)
            .unwrap_or_revert(&self.env());
        self.balances.set(&from, new_balance);
        
        let current_supply = self.total_supply.get_or_default();
        let new_supply = current_supply
            .checked_sub(amount)
            .unwrap_or_revert(&self.env());
        self.total_supply.set(new_supply);

        self.env().emit_event(Transfer {
            from: Some(from),
            to: None,
            amount,
        });
    }

    /// Update StakePot contract address (only owner)
    pub fn set_stakepot_contract(&mut self, new_contract: Address) {
        self.ownable.assert_owner(&self.env().caller());
        self.stakepot_contract.set(new_contract);
    }

    /// Get StakePot contract address
    pub fn get_stakepot_contract(&self) -> Address {
        self.stakepot_contract.get_or_revert()
    }

    // Note: Transfer functions are intentionally restricted
    // cPOT tokens are non-transferable to prevent ticket manipulation
    
    /// Transfer is disabled for cPOT
    pub fn transfer(&mut self, _to: Address, _amount: U256) {
        // cPOT is non-transferable
        self.env().revert(StakePotError::OnlyAdmin);
    }

    /// TransferFrom is disabled for cPOT
    pub fn transfer_from(&mut self, _from: Address, _to: Address, _amount: U256) {
        // cPOT is non-transferable
        self.env().revert(StakePotError::OnlyAdmin);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use odra::host::Deployer;

    #[test]
    fn test_token_init() {
        let env = odra_test::env();
        let stakepot_addr = env.get_account(1);
        
        let mut token = CpotTokenHostRef::deploy(&env, stakepot_addr);
        
        assert_eq!(token.name(), "StakePot Ticket");
        assert_eq!(token.symbol(), "cPOT");
        assert_eq!(token.decimals(), 9);
        assert_eq!(token.total_supply(), U256::zero());
    }
}
