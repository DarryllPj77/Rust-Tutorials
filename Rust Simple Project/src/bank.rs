use std::collections::BTreeMap;
use std::fmt;
use std::time::{SystemTime, UNIX_EPOCH};

/// Errors that can occur during banking operations.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BankError {
    EmptyOwnerName,
    InvalidAmount,
    AccountNotFound(u64),
    InsufficientFunds {
        account_id: u64,
        available_cents: u64,
        requested_cents: u64,
    },
    SameAccountTransfer(u64),
    NonZeroBalanceOnClose {
        account_id: u64,
        balance_cents: u64,
    },
    BalanceOverflow,
}

impl fmt::Display for BankError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            BankError::EmptyOwnerName => write!(f, "Account owner name cannot be empty."),
            BankError::InvalidAmount => write!(f, "Amount must be greater than $0.00."),
            BankError::AccountNotFound(id) => write!(f, "Account #{id} was not found."),
            BankError::InsufficientFunds {
                account_id,
                available_cents,
                requested_cents,
            } => write!(
                f,
                "Insufficient funds in account #{account_id}: available {}, requested {}.",
                format_cents(*available_cents),
                format_cents(*requested_cents)
            ),
            BankError::SameAccountTransfer(id) => {
                write!(f, "Cannot transfer funds from account #{id} to itself.")
            }
            BankError::NonZeroBalanceOnClose {
                account_id,
                balance_cents,
            } => write!(
                f,
                "Cannot close account #{account_id} with remaining balance {}. Withdraw or transfer funds first.",
                format_cents(*balance_cents)
            ),
            BankError::BalanceOverflow => write!(f, "Operation would exceed maximum supported balance."),
        }
    }
}

impl std::error::Error for BankError {}

/// Errors produced when parsing user-entered currency amounts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParseAmountError {
    Empty,
    Negative,
    InvalidFormat,
    TooManyDecimals,
    Overflow,
}

impl fmt::Display for ParseAmountError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ParseAmountError::Empty => write!(f, "Amount cannot be empty."),
            ParseAmountError::Negative => write!(f, "Amount cannot be negative."),
            ParseAmountError::InvalidFormat => {
                write!(f, "Invalid amount format. Example: 25 or 25.50.")
            }
            ParseAmountError::TooManyDecimals => {
                write!(f, "Amount cannot have more than 2 decimal places.")
            }
            ParseAmountError::Overflow => write!(f, "Amount is too large."),
        }
    }
}

impl std::error::Error for ParseAmountError {}

/// Category of a recorded account transaction.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TransactionKind {
    Deposit,
    Withdrawal,
    TransferIn { from_account: u64 },
    TransferOut { to_account: u64 },
}

impl fmt::Display for TransactionKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TransactionKind::Deposit => write!(f, "Deposit"),
            TransactionKind::Withdrawal => write!(f, "Withdrawal"),
            TransactionKind::TransferIn { from_account } => {
                write!(f, "Transfer In (from #{from_account})")
            }
            TransactionKind::TransferOut { to_account } => {
                write!(f, "Transfer Out (to #{to_account})")
            }
        }
    }
}

/// Immutable ledger entry for an account activity.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Transaction {
    pub seq: u64,
    pub kind: TransactionKind,
    pub amount_cents: u64,
    pub balance_after_cents: u64,
    pub timestamp_secs: u64,
}

/// A customer bank account storing balance in integer cents to prevent floating-point drift.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Account {
    pub id: u64,
    pub owner: String,
    pub balance_cents: u64,
    pub transactions: Vec<Transaction>,
}

/// Core banking state managing accounts and ledger entries.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Bank {
    pub(crate) next_account_id: u64,
    pub(crate) next_tx_seq: u64,
    pub(crate) accounts: BTreeMap<u64, Account>,
}

impl Default for Bank {
    fn default() -> Self {
        Self::new()
    }
}

impl Bank {
    /// Creates an empty bank starting account numbers at 1001.
    pub fn new() -> Self {
        Self {
            next_account_id: 1001,
            next_tx_seq: 1,
            accounts: BTreeMap::new(),
        }
    }

    /// Creates a new account with an optional initial deposit (0 cents allowed).
    pub fn create_account(
        &mut self,
        owner: &str,
        initial_deposit_cents: u64,
    ) -> Result<&Account, BankError> {
        let trimmed = owner.trim();
        if trimmed.is_empty() {
            return Err(BankError::EmptyOwnerName);
        }

        let id = self.next_account_id;
        self.next_account_id = self
            .next_account_id
            .checked_add(1)
            .ok_or(BankError::BalanceOverflow)?;

        let mut transactions = Vec::new();
        if initial_deposit_cents > 0 {
            let seq = self.allocate_tx_seq()?;
            transactions.push(Transaction {
                seq,
                kind: TransactionKind::Deposit,
                amount_cents: initial_deposit_cents,
                balance_after_cents: initial_deposit_cents,
                timestamp_secs: current_unix_secs(),
            });
        }

        let account = Account {
            id,
            owner: trimmed.to_string(),
            balance_cents: initial_deposit_cents,
            transactions,
        };
        self.accounts.insert(id, account);
        Ok(&self.accounts[&id])
    }

    /// Deposits a positive amount into the given account and returns the updated balance.
    pub fn deposit(&mut self, account_id: u64, amount_cents: u64) -> Result<u64, BankError> {
        if amount_cents == 0 {
            return Err(BankError::InvalidAmount);
        }

        let new_balance = self
            .accounts
            .get(&account_id)
            .ok_or(BankError::AccountNotFound(account_id))?
            .balance_cents
            .checked_add(amount_cents)
            .ok_or(BankError::BalanceOverflow)?;

        let seq = self.allocate_tx_seq()?;
        let account = self
            .accounts
            .get_mut(&account_id)
            .ok_or(BankError::AccountNotFound(account_id))?;
        account.balance_cents = new_balance;
        account.transactions.push(Transaction {
            seq,
            kind: TransactionKind::Deposit,
            amount_cents,
            balance_after_cents: new_balance,
            timestamp_secs: current_unix_secs(),
        });

        Ok(new_balance)
    }

    /// Withdraws a positive amount from the given account and returns the updated balance.
    pub fn withdraw(&mut self, account_id: u64, amount_cents: u64) -> Result<u64, BankError> {
        if amount_cents == 0 {
            return Err(BankError::InvalidAmount);
        }

        let available = self
            .accounts
            .get(&account_id)
            .ok_or(BankError::AccountNotFound(account_id))?
            .balance_cents;

        if available < amount_cents {
            return Err(BankError::InsufficientFunds {
                account_id,
                available_cents: available,
                requested_cents: amount_cents,
            });
        }

        let new_balance = available - amount_cents;
        let seq = self.allocate_tx_seq()?;
        let account = self
            .accounts
            .get_mut(&account_id)
            .ok_or(BankError::AccountNotFound(account_id))?;
        account.balance_cents = new_balance;
        account.transactions.push(Transaction {
            seq,
            kind: TransactionKind::Withdrawal,
            amount_cents,
            balance_after_cents: new_balance,
            timestamp_secs: current_unix_secs(),
        });

        Ok(new_balance)
    }

    /// Transfers funds atomically between two distinct accounts.
    pub fn transfer(
        &mut self,
        from_id: u64,
        to_id: u64,
        amount_cents: u64,
    ) -> Result<(u64, u64), BankError> {
        if amount_cents == 0 {
            return Err(BankError::InvalidAmount);
        }
        if from_id == to_id {
            return Err(BankError::SameAccountTransfer(from_id));
        }

        let from_balance = self
            .accounts
            .get(&from_id)
            .ok_or(BankError::AccountNotFound(from_id))?
            .balance_cents;
        let to_balance = self
            .accounts
            .get(&to_id)
            .ok_or(BankError::AccountNotFound(to_id))?
            .balance_cents;

        if from_balance < amount_cents {
            return Err(BankError::InsufficientFunds {
                account_id: from_id,
                available_cents: from_balance,
                requested_cents: amount_cents,
            });
        }

        let new_from_balance = from_balance - amount_cents;
        let new_to_balance = to_balance
            .checked_add(amount_cents)
            .ok_or(BankError::BalanceOverflow)?;

        let out_seq = self.allocate_tx_seq()?;
        let in_seq = self.allocate_tx_seq()?;
        let now = current_unix_secs();

        if let Some(from_acc) = self.accounts.get_mut(&from_id) {
            from_acc.balance_cents = new_from_balance;
            from_acc.transactions.push(Transaction {
                seq: out_seq,
                kind: TransactionKind::TransferOut { to_account: to_id },
                amount_cents,
                balance_after_cents: new_from_balance,
                timestamp_secs: now,
            });
        }

        if let Some(to_acc) = self.accounts.get_mut(&to_id) {
            to_acc.balance_cents = new_to_balance;
            to_acc.transactions.push(Transaction {
                seq: in_seq,
                kind: TransactionKind::TransferIn {
                    from_account: from_id,
                },
                amount_cents,
                balance_after_cents: new_to_balance,
                timestamp_secs: now,
            });
        }

        Ok((new_from_balance, new_to_balance))
    }

    /// Returns a reference to an account by ID.
    pub fn get_account(&self, account_id: u64) -> Result<&Account, BankError> {
        self.accounts
            .get(&account_id)
            .ok_or(BankError::AccountNotFound(account_id))
    }

    /// Lists all accounts ordered by account ID.
    pub fn list_accounts(&self) -> Vec<&Account> {
        self.accounts.values().collect()
    }

    /// Closes an account if its balance is zero.
    pub fn close_account(&mut self, account_id: u64) -> Result<Account, BankError> {
        let balance_cents = self
            .accounts
            .get(&account_id)
            .ok_or(BankError::AccountNotFound(account_id))?
            .balance_cents;

        if balance_cents > 0 {
            return Err(BankError::NonZeroBalanceOnClose {
                account_id,
                balance_cents,
            });
        }

        Ok(self
            .accounts
            .remove(&account_id)
            .expect("account verified present"))
    }

    fn allocate_tx_seq(&mut self) -> Result<u64, BankError> {
        let seq = self.next_tx_seq;
        self.next_tx_seq = self
            .next_tx_seq
            .checked_add(1)
            .ok_or(BankError::BalanceOverflow)?;
        Ok(seq)
    }
}

/// Formats integer cents as a dollar string (e.g., `1234` -> `"$12.34"`).
pub fn format_cents(cents: u64) -> String {
    let dollars = cents / 100;
    let rem = cents % 100;
    format!("${dollars}.{rem:02}")
}

/// Parses a user-entered currency string (e.g., `"10"`, `"10.5"`, `"$10.50"`) into integer cents.
pub fn parse_cents(input: &str) -> Result<u64, ParseAmountError> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Err(ParseAmountError::Empty);
    }

    let without_currency = trimmed.strip_prefix('$').unwrap_or(trimmed).trim();
    if without_currency.is_empty() {
        return Err(ParseAmountError::InvalidFormat);
    }
    if without_currency.starts_with('-') {
        return Err(ParseAmountError::Negative);
    }

    let cleaned = without_currency.strip_prefix('+').unwrap_or(without_currency);
    let mut parts = cleaned.split('.');
    let whole_str = parts.next().ok_or(ParseAmountError::InvalidFormat)?;
    let frac_str = parts.next();
    if parts.next().is_some() {
        return Err(ParseAmountError::InvalidFormat);
    }

    if whole_str.is_empty() && frac_str.is_none() {
        return Err(ParseAmountError::InvalidFormat);
    }

    let whole: u64 = if whole_str.is_empty() {
        0
    } else {
        if !whole_str.chars().all(|c| c.is_ascii_digit()) {
            return Err(ParseAmountError::InvalidFormat);
        }
        whole_str
            .parse::<u64>()
            .map_err(|_| ParseAmountError::Overflow)?
    };

    let cents_part: u64 = match frac_str {
        None => 0,
        Some(f) => {
            if f.is_empty() || !f.chars().all(|c| c.is_ascii_digit()) {
                return Err(ParseAmountError::InvalidFormat);
            }
            if f.len() > 2 {
                return Err(ParseAmountError::TooManyDecimals);
            }
            let parsed = f.parse::<u64>().map_err(|_| ParseAmountError::Overflow)?;
            if f.len() == 1 {
                parsed * 10
            } else {
                parsed
            }
        }
    };

    whole
        .checked_mul(100)
        .and_then(|d| d.checked_add(cents_part))
        .ok_or(ParseAmountError::Overflow)
}

fn current_unix_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn create_account_and_initial_deposit() {
        let mut bank = Bank::new();
        let acc = bank.create_account("  Alice Smith  ", 15_000).unwrap();
        assert_eq!(acc.id, 1001);
        assert_eq!(acc.owner, "Alice Smith");
        assert_eq!(acc.balance_cents, 15_000);
        assert_eq!(acc.transactions.len(), 1);
        assert_eq!(acc.transactions[0].kind, TransactionKind::Deposit);
    }

    #[test]
    fn reject_empty_owner_name() {
        let mut bank = Bank::new();
        assert_eq!(bank.create_account("   ", 0), Err(BankError::EmptyOwnerName));
    }

    #[test]
    fn deposit_and_withdraw_update_balance_and_history() {
        let mut bank = Bank::new();
        let id = bank.create_account("Bob", 0).unwrap().id;
        assert_eq!(bank.deposit(id, 5_000), Ok(5_000));
        assert_eq!(bank.withdraw(id, 1_750), Ok(3_250));

        let acc = bank.get_account(id).unwrap();
        assert_eq!(acc.balance_cents, 3_250);
        assert_eq!(acc.transactions.len(), 2);
        assert_eq!(acc.transactions[0].kind, TransactionKind::Deposit);
        assert_eq!(acc.transactions[1].kind, TransactionKind::Withdrawal);
        assert_eq!(acc.transactions[1].balance_after_cents, 3_250);
    }

    #[test]
    fn withdraw_rejects_insufficient_funds() {
        let mut bank = Bank::new();
        let id = bank.create_account("Cara", 1_000).unwrap().id;
        let err = bank.withdraw(id, 1_500).unwrap_err();
        assert_eq!(
            err,
            BankError::InsufficientFunds {
                account_id: id,
                available_cents: 1_000,
                requested_cents: 1_500,
            }
        );
        assert_eq!(bank.get_account(id).unwrap().balance_cents, 1_000);
    }

    #[test]
    fn transfer_moves_funds_atomically() {
        let mut bank = Bank::new();
        let alice = bank.create_account("Alice", 10_000).unwrap().id;
        let bob = bank.create_account("Bob", 2_500).unwrap().id;

        let balances = bank.transfer(alice, bob, 4_000).unwrap();
        assert_eq!(balances, (6_000, 6_500));

        let alice_acc = bank.get_account(alice).unwrap();
        let bob_acc = bank.get_account(bob).unwrap();
        assert_eq!(
            alice_acc.transactions.last().unwrap().kind,
            TransactionKind::TransferOut { to_account: bob }
        );
        assert_eq!(
            bob_acc.transactions.last().unwrap().kind,
            TransactionKind::TransferIn {
                from_account: alice
            }
        );
    }

    #[test]
    fn transfer_validation_guards() {
        let mut bank = Bank::new();
        let alice = bank.create_account("Alice", 1_000).unwrap().id;
        assert_eq!(
            bank.transfer(alice, alice, 500),
            Err(BankError::SameAccountTransfer(alice))
        );
        assert_eq!(
            bank.transfer(alice, 9999, 500),
            Err(BankError::AccountNotFound(9999))
        );
        assert_eq!(bank.transfer(alice, 9999, 0), Err(BankError::InvalidAmount));
        assert_eq!(bank.get_account(alice).unwrap().balance_cents, 1_000);
    }

    #[test]
    fn close_account_requires_zero_balance() {
        let mut bank = Bank::new();
        let id = bank.create_account("Dan", 500).unwrap().id;
        assert_eq!(
            bank.close_account(id),
            Err(BankError::NonZeroBalanceOnClose {
                account_id: id,
                balance_cents: 500,
            })
        );
        bank.withdraw(id, 500).unwrap();
        let closed = bank.close_account(id).unwrap();
        assert_eq!(closed.id, id);
        assert!(bank.get_account(id).is_err());
    }

    #[test]
    fn parse_and_format_currency() {
        assert_eq!(parse_cents("0"), Ok(0));
        assert_eq!(parse_cents("42"), Ok(4_200));
        assert_eq!(parse_cents("42.5"), Ok(4_250));
        assert_eq!(parse_cents("$12.09"), Ok(1_209));
        assert_eq!(parse_cents(".75"), Ok(75));
        assert_eq!(parse_cents("-5"), Err(ParseAmountError::Negative));
        assert_eq!(parse_cents("1.234"), Err(ParseAmountError::TooManyDecimals));
        assert_eq!(parse_cents("abc"), Err(ParseAmountError::InvalidFormat));
        assert_eq!(format_cents(1_209), "$12.09");
        assert_eq!(format_cents(5), "$0.05");
    }
}

