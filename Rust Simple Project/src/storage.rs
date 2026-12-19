use std::collections::BTreeMap;
use std::fmt;
use std::fs;
use std::io;
use std::path::Path;

use crate::bank::{Account, Bank, Transaction, TransactionKind};

/// Errors that can occur when loading or saving bank state.
#[derive(Debug)]
pub enum StorageError {
    Io(io::Error),
    CorruptData(String),
}

impl fmt::Display for StorageError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            StorageError::Io(err) => write!(f, "I/O error: {err}"),
            StorageError::CorruptData(msg) => write!(f, "Corrupt bank data: {msg}"),
        }
    }
}

impl std::error::Error for StorageError {}

impl From<io::Error> for StorageError {
    fn from(err: io::Error) -> Self {
        StorageError::Io(err)
    }
}

/// Loads a `Bank` from `path`, or returns a fresh `Bank` if the file does not exist yet.
pub fn load_bank_or_default(path: &Path) -> Result<Bank, StorageError> {
    match fs::read_to_string(path) {
        Ok(contents) => deserialize_bank(&contents),
        Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(Bank::new()),
        Err(err) => Err(StorageError::Io(err)),
    }
}

/// Saves `bank` atomically (via a temporary sibling file) to `path`.
pub fn save_bank(bank: &Bank, path: &Path) -> Result<(), StorageError> {
    let serialized = serialize_bank(bank);
    let tmp_path = path.with_extension("tmp");
    fs::write(&tmp_path, serialized)?;
    fs::rename(&tmp_path, path)?;
    Ok(())
}

fn serialize_bank(bank: &Bank) -> String {
    let mut out = String::new();
    out.push_str(&format!("NEXT_ACCOUNT|{}\n", bank.next_account_id));
    out.push_str(&format!("NEXT_TX|{}\n", bank.next_tx_seq));

    for account in bank.accounts.values() {
        out.push_str(&format!(
            "ACCOUNT|{}|{}|{}\n",
            account.id,
            account.balance_cents,
            escape_field(&account.owner)
        ));
        for tx in &account.transactions {
            let (kind_code, peer_id) = match tx.kind {
                TransactionKind::Deposit => ("D", 0),
                TransactionKind::Withdrawal => ("W", 0),
                TransactionKind::TransferIn { from_account } => ("TI", from_account),
                TransactionKind::TransferOut { to_account } => ("TO", to_account),
            };
            out.push_str(&format!(
                "TX|{}|{}|{}|{}|{}|{}|{}\n",
                account.id,
                tx.seq,
                tx.timestamp_secs,
                kind_code,
                peer_id,
                tx.amount_cents,
                tx.balance_after_cents
            ));
        }
    }

    out
}

fn deserialize_bank(contents: &str) -> Result<Bank, StorageError> {
    let mut next_account_id: Option<u64> = None;
    let mut next_tx_seq: Option<u64> = None;
    let mut accounts: BTreeMap<u64, Account> = BTreeMap::new();

    for (line_idx, raw_line) in contents.lines().enumerate() {
        let line_num = line_idx + 1;
        let line = raw_line.trim_end_matches('\r');
        if line.is_empty() {
            continue;
        }

        let fields = split_escaped_fields(line)
            .map_err(|msg| StorageError::CorruptData(format!("line {line_num}: {msg}")))?;

        match fields.first().map(String::as_str) {
            Some("NEXT_ACCOUNT") if fields.len() == 2 => {
                next_account_id = Some(parse_u64(&fields[1], line_num, "next_account_id")?);
            }
            Some("NEXT_TX") if fields.len() == 2 => {
                next_tx_seq = Some(parse_u64(&fields[1], line_num, "next_tx_seq")?);
            }
            Some("ACCOUNT") if fields.len() == 4 => {
                let id = parse_u64(&fields[1], line_num, "account id")?;
                let balance_cents = parse_u64(&fields[2], line_num, "balance")?;
                let owner = fields[3].clone();
                accounts.insert(
                    id,
                    Account {
                        id,
                        owner,
                        balance_cents,
                        transactions: Vec::new(),
                    },
                );
            }
            Some("TX") if fields.len() == 8 => {
                let account_id = parse_u64(&fields[1], line_num, "tx account_id")?;
                let seq = parse_u64(&fields[2], line_num, "tx seq")?;
                let timestamp_secs = parse_u64(&fields[3], line_num, "tx timestamp")?;
                let peer_id = parse_u64(&fields[5], line_num, "tx peer_id")?;
                let amount_cents = parse_u64(&fields[6], line_num, "tx amount")?;
                let balance_after_cents = parse_u64(&fields[7], line_num, "tx balance_after")?;
                let kind = match fields[4].as_str() {
                    "D" => TransactionKind::Deposit,
                    "W" => TransactionKind::Withdrawal,
                    "TI" => TransactionKind::TransferIn {
                        from_account: peer_id,
                    },
                    "TO" => TransactionKind::TransferOut {
                        to_account: peer_id,
                    },
                    other => {
                        return Err(StorageError::CorruptData(format!(
                            "line {line_num}: unknown transaction kind '{other}'"
                        )));
                    }
                };
                let account = accounts.get_mut(&account_id).ok_or_else(|| {
                    StorageError::CorruptData(format!(
                        "line {line_num}: transaction references missing account #{account_id}"
                    ))
                })?;
                account.transactions.push(Transaction {
                    seq,
                    kind,
                    amount_cents,
                    balance_after_cents,
                    timestamp_secs,
                });
            }
            _ => {
                return Err(StorageError::CorruptData(format!(
                    "line {line_num}: unrecognized or malformed record"
                )));
            }
        }
    }

    Ok(Bank {
        next_account_id: next_account_id.unwrap_or(1001),
        next_tx_seq: next_tx_seq.unwrap_or(1),
        accounts,
    })
}

fn parse_u64(raw: &str, line_num: usize, label: &str) -> Result<u64, StorageError> {
    raw.parse::<u64>()
        .map_err(|_| StorageError::CorruptData(format!("line {line_num}: invalid {label} '{raw}'")))
}

fn escape_field(value: &str) -> String {
    let mut escaped = String::with_capacity(value.len());
    for ch in value.chars() {
        match ch {
            '\\' => escaped.push_str("\\\\"),
            '|' => escaped.push_str("\\|"),
            '\n' => escaped.push_str("\\n"),
            '\r' => escaped.push_str("\\r"),
            other => escaped.push(other),
        }
    }
    escaped
}

fn split_escaped_fields(line: &str) -> Result<Vec<String>, String> {
    let mut fields = Vec::new();
    let mut current = String::new();
    let mut chars = line.chars();

    while let Some(ch) = chars.next() {
        match ch {
            '|' => {
                fields.push(current);
                current = String::new();
            }
            '\\' => match chars.next() {
                Some('\\') => current.push('\\'),
                Some('|') => current.push('|'),
                Some('n') => current.push('\n'),
                Some('r') => current.push('\r'),
                Some(other) => return Err(format!("invalid escape '\\{other}'")),
                None => return Err("dangling escape at end of line".to_string()),
            },
            other => current.push(other),
        }
    }
    fields.push(current);
    Ok(fields)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn round_trip_bank_with_special_owner_name() {
        let mut bank = Bank::new();
        let a1 = bank.create_account("Alice | O\\Brien", 12_345).unwrap().id;
        let a2 = bank.create_account("Bob", 0).unwrap().id;
        bank.transfer(a1, a2, 2_345).unwrap();
        bank.withdraw(a2, 345).unwrap();

        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = std::env::temp_dir().join(format!("rust_bank_test_{unique}.txt"));

        save_bank(&bank, &path).unwrap();
        let loaded = load_bank_or_default(&path).unwrap();
        let _ = fs::remove_file(&path);

        assert_eq!(loaded, bank);
    }

    #[test]
    fn missing_file_returns_empty_bank() {
        let path = std::env::temp_dir().join("nonexistent_rust_bank_file_987654321.txt");
        let bank = load_bank_or_default(&path).unwrap();
        assert_eq!(bank, Bank::new());
    }
}

