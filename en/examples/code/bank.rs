#[derive(Debug, PartialEq)]
enum TxError {
    Insufficient { need: u64, have: u64 },
    Overflow,
}

struct Account {
    balance: u64,
}

impl Account {
    fn deposit(&mut self, amount: u64) -> Result<(), TxError> {
        self.balance = self.balance.checked_add(amount).ok_or(TxError::Overflow)?;
        Ok(())
    }

    fn withdraw(&mut self, amount: u64) -> Result<(), TxError> {
        if amount > self.balance {
            return Err(TxError::Insufficient { need: amount, have: self.balance });
        }
        self.balance -= amount;
        Ok(())
    }
}

fn main() {
    let mut acc = Account { balance: 100 };
    println!("{:?}", acc.deposit(50));
    println!("{:?}", acc.withdraw(500));
    println!("{:?}", acc.withdraw(120));
    println!("{:?}", acc.deposit(u64::MAX));
    println!("balance: {}", acc.balance);
}
