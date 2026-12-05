fn main() {
    println!("Hello, world!");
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

    fn withdraw(&mut self, amount: i64) {
        if self.balance < amount {
            println!("не достаточно средств на счету");
        } else {
            self.balance -= amount;
        }
    }
}
