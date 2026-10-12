use diesel::{Connection, SqliteConnection};
use dotenvy::dotenv;
use std::{env, process::exit};

fn main() {
    let _result = match dotenv() {
        Ok(_) => println!("Success loading env"),
        Err(_) => {
            eprintln!("env is not found");
            exit(1);
        }
    };

    let database_url = env::var("DATABASE_URL").expect("DATABASE_URL must be set");
    let _conn = SqliteConnection::establish(&database_url);
}
