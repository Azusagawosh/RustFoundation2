fn main() {
    let mut kaspi = Account::new(String::from("kaspi"), 0);
    kaspi.deposit(80000);
    match kaspi.withdraw(50000) {
        Ok(left) => println!("снято, осталось: {}", left),
        Err(e) => println!("Ошибка: {}", e),
    }
    println!("Hello, World!");
}

struct Account {
    name: String,
    balance: i64,
}

impl Account {
    fn new(name: String, balance: i64) -> Self {
        Self { name, balance }
    }

    fn deposit(&mut self, amount: i64) {
        self.balance += amount;
    }

    fn withdraw(&mut self, amount: i64) -> Result<i64, String> {
        if self.balance < amount {
            Err(String::from("Не достаточно средств для списания"))
        } else {
            self.balance -= amount;
            Ok(self.balance)
        }
    }
}
