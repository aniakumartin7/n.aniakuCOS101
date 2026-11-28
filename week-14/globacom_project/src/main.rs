use postgres::{Client, NoTls};
use std::io;

struct Customer {
    id: i32,
    name: String,
    phone: String,
}

fn administrator(db: &mut Client) {
    println!("1. View Customers");
    println!("2. Add Customer");

    let mut choice = String::new();
    io::stdin().read_line(&mut choice).unwrap();

    match choice.trim() {
        "1" => {
            let rows = db.query("SELECT id, name, phone FROM customers", &[]).unwrap();

            for row in rows {
                let id: i32 = row.get(0);
                let name: String = row.get(1);
                let phone: String = row.get(2);
                println!("{} {} {}", id, name, phone);
            }
        }
        "2" => {
            let mut name = String::new();
            let mut phone = String::new();

            println!("Enter customer name:");
            io::stdin().read_line(&mut name).unwrap();

            println!("Enter phone number:");
            io::stdin().read_line(&mut phone).unwrap();

            db.execute(
                "INSERT INTO customers (name, phone) VALUES ($1, $2)",
                &[&name.trim(), &phone.trim()],
            ).unwrap();

            println!("Customer added successfully!");
        }
        _ => println!("Invalid choice"),
    }
}

fn main() {
    let mut db = Client::connect(
        "host=localhost user=postgres password=cos101 dbname=globacom_dbase",
        NoTls,
    ).expect("Database connection failed");

    db.batch_execute(
        "CREATE TABLE IF NOT EXISTS customers (
            id SERIAL PRIMARY KEY,
            name VARCHAR(100),
            phone VARCHAR(20)
        )"
    ).unwrap();

    loop {
        println!("\nGLOBACOM DATABASE SYSTEM");
        println!("1. Administrator");
        println!("2. Exit");

        let mut choice = String::new();
        io::stdin().read_line(&mut choice).unwrap();

        match choice.trim() {
            "1" => administrator(&mut db),
            "2" => break,
            _ => println!("Invalid choice"),
        }
    }
}