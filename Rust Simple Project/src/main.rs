mod bank;
mod storage;

use std::env;
use std::io::{self, BufRead, Write};
use std::path::{Path, PathBuf};

use bank::{format_cents, parse_cents, Bank};
use storage::{load_bank_or_default, save_bank};

const DEFAULT_DATA_FILE: &str = "bank_data.txt";

fn main() {
    let data_path = env::args()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(DEFAULT_DATA_FILE));

    let mut bank = match load_bank_or_default(&data_path) {
        Ok(bank) => bank,
        Err(err) => {
            eprintln!("Warning: could not load '{}': {err}", data_path.display());
            eprintln!("Starting with an empty bank state (existing file will not be overwritten until you make a change).");
            Bank::new()
        }
    };

    println!("==========================================");
    println!("         Rust Terminal Banking System     ");
    println!("==========================================");
    println!("Data file: {}", data_path.display());

    let stdin = io::stdin();
    let mut reader = stdin.lock();

    loop {
        print_menu();
        let choice = match prompt_line(&mut reader, "Select an option (1-9): ") {
            Some(line) => line,
            None => {
                println!("\nInput closed. Goodbye!");
                break;
            }
        };

        match choice.as_str() {
            "1" => handle_create_account(&mut reader, &mut bank, &data_path),
            "2" => handle_deposit(&mut reader, &mut bank, &data_path),
            "3" => handle_withdraw(&mut reader, &mut bank, &data_path),
            "4" => handle_transfer(&mut reader, &mut bank, &data_path),
            "5" => handle_account_details(&mut reader, &bank),
            "6" => handle_transaction_history(&mut reader, &bank),
            "7" => handle_list_accounts(&bank),
            "8" => handle_close_account(&mut reader, &mut bank, &data_path),
            "9" | "exit" | "quit" | "q" => {
                println!("Goodbye!");
                break;
            }
            _ => println!("Invalid selection. Please enter a number from 1 to 9."),
        }
    }
}

fn print_menu() {
    println!();
    println!("--- Main Menu ---");
    println!("1. Create Account");
    println!("2. Deposit");
    println!("3. Withdraw");
    println!("4. Transfer");
    println!("5. Check Balance / Account Details");
    println!("6. View Transaction History");
    println!("7. List All Accounts");
    println!("8. Close Account");
    println!("9. Exit");
}

fn handle_create_account<R: BufRead>(reader: &mut R, bank: &mut Bank, data_path: &Path) {
    let Some(owner) = prompt_line(reader, "Owner name: ") else {
        return;
    };
    let Some(deposit_cents) = prompt_optional_amount(reader, "Initial deposit (blank for $0.00): ")
    else {
        return;
    };

    match bank.create_account(&owner, deposit_cents) {
        Ok(acc) => {
            println!(
                "Created account #{} for '{}' with balance {}.",
                acc.id,
                acc.owner,
                format_cents(acc.balance_cents)
            );
            persist_or_warn(bank, data_path);
        }
        Err(err) => println!("Error: {err}"),
    }
}

fn handle_deposit<R: BufRead>(reader: &mut R, bank: &mut Bank, data_path: &Path) {
    let Some(id) = prompt_account_id(reader, "Account ID: ") else {
        return;
    };
    let Some(amount) = prompt_amount(reader, "Deposit amount: ") else {
        return;
    };

    match bank.deposit(id, amount) {
        Ok(new_balance) => {
            println!(
                "Deposited {} into account #{id}. New balance: {}.",
                format_cents(amount),
                format_cents(new_balance)
            );
            persist_or_warn(bank, data_path);
        }
        Err(err) => println!("Error: {err}"),
    }
}

fn handle_withdraw<R: BufRead>(reader: &mut R, bank: &mut Bank, data_path: &Path) {
    let Some(id) = prompt_account_id(reader, "Account ID: ") else {
        return;
    };
    let Some(amount) = prompt_amount(reader, "Withdrawal amount: ") else {
        return;
    };

    match bank.withdraw(id, amount) {
        Ok(new_balance) => {
            println!(
                "Withdrew {} from account #{id}. New balance: {}.",
                format_cents(amount),
                format_cents(new_balance)
            );
            persist_or_warn(bank, data_path);
        }
        Err(err) => println!("Error: {err}"),
    }
}

fn handle_transfer<R: BufRead>(reader: &mut R, bank: &mut Bank, data_path: &Path) {
    let Some(from_id) = prompt_account_id(reader, "Source account ID: ") else {
        return;
    };
    let Some(to_id) = prompt_account_id(reader, "Destination account ID: ") else {
        return;
    };
    let Some(amount) = prompt_amount(reader, "Transfer amount: ") else {
        return;
    };

    match bank.transfer(from_id, to_id, amount) {
        Ok((from_bal, to_bal)) => {
            println!(
                "Transferred {} from #{from_id} to #{to_id}.",
                format_cents(amount)
            );
            println!("  #{from_id} balance: {}", format_cents(from_bal));
            println!("  #{to_id} balance: {}", format_cents(to_bal));
            persist_or_warn(bank, data_path);
        }
        Err(err) => println!("Error: {err}"),
    }
}

fn handle_account_details<R: BufRead>(reader: &mut R, bank: &Bank) {
    let Some(id) = prompt_account_id(reader, "Account ID: ") else {
        return;
    };
    match bank.get_account(id) {
        Ok(acc) => {
            println!("Account #{}", acc.id);
            println!("  Owner:        {}", acc.owner);
            println!("  Balance:      {}", format_cents(acc.balance_cents));
            println!("  Transactions: {}", acc.transactions.len());
        }
        Err(err) => println!("Error: {err}"),
    }
}

fn handle_transaction_history<R: BufRead>(reader: &mut R, bank: &Bank) {
    let Some(id) = prompt_account_id(reader, "Account ID: ") else {
        return;
    };
    match bank.get_account(id) {
        Ok(acc) => {
            println!(
                "Transaction history for #{} ({}) — Current balance: {}",
                acc.id,
                acc.owner,
                format_cents(acc.balance_cents)
            );
            if acc.transactions.is_empty() {
                println!("  No transactions recorded.");
                return;
            }
            println!(
                "  {:<6} {:<26} {:>12} {:>14} {:>12}",
                "Seq", "Type", "Amount", "Balance After", "Unix Time"
            );
            for tx in &acc.transactions {
                println!(
                    "  {:<6} {:<26} {:>12} {:>14} {:>12}",
                    tx.seq,
                    tx.kind.to_string(),
                    format_cents(tx.amount_cents),
                    format_cents(tx.balance_after_cents),
                    tx.timestamp_secs
                );
            }
        }
        Err(err) => println!("Error: {err}"),
    }
}

fn handle_list_accounts(bank: &Bank) {
    let accounts = bank.list_accounts();
    if accounts.is_empty() {
        println!("No accounts exist yet.");
        return;
    }

    println!("  {:<8} {:<24} {:>14} {:>6}", "ID", "Owner", "Balance", "Tx");
    for acc in accounts {
        println!(
            "  {:<8} {:<24} {:>14} {:>6}",
            acc.id,
            acc.owner,
            format_cents(acc.balance_cents),
            acc.transactions.len()
        );
    }
}

fn handle_close_account<R: BufRead>(reader: &mut R, bank: &mut Bank, data_path: &Path) {
    let Some(id) = prompt_account_id(reader, "Account ID to close: ") else {
        return;
    };
    match bank.close_account(id) {
        Ok(closed) => {
            println!("Closed account #{} ('{}').", closed.id, closed.owner);
            persist_or_warn(bank, data_path);
        }
        Err(err) => println!("Error: {err}"),
    }
}

fn persist_or_warn(bank: &Bank, data_path: &Path) {
    if let Err(err) = save_bank(bank, data_path) {
        eprintln!("Warning: failed to save to '{}': {err}", data_path.display());
    }
}

fn prompt_line<R: BufRead>(reader: &mut R, prompt: &str) -> Option<String> {
    print!("{prompt}");
    let _ = io::stdout().flush();
    let mut line = String::new();
    match reader.read_line(&mut line) {
        Ok(0) | Err(_) => None,
        Ok(_) => Some(line.trim().to_string()),
    }
}

fn prompt_account_id<R: BufRead>(reader: &mut R, prompt: &str) -> Option<u64> {
    let raw = prompt_line(reader, prompt)?;
    match raw.parse::<u64>() {
        Ok(id) => Some(id),
        Err(_) => {
            println!("Invalid account ID '{raw}'. Please enter a positive whole number.");
            None
        }
    }
}

fn prompt_amount<R: BufRead>(reader: &mut R, prompt: &str) -> Option<u64> {
    let raw = prompt_line(reader, prompt)?;
    match parse_cents(&raw) {
        Ok(cents) => Some(cents),
        Err(err) => {
            println!("Invalid amount: {err}");
            None
        }
    }
}

fn prompt_optional_amount<R: BufRead>(reader: &mut R, prompt: &str) -> Option<u64> {
    let raw = prompt_line(reader, prompt)?;
    if raw.is_empty() {
        return Some(0);
    }
    match parse_cents(&raw) {
        Ok(cents) => Some(cents),
        Err(err) => {
            println!("Invalid amount: {err}");
            None
        }
    }
}

