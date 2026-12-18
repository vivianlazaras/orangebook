use tokio_postgres::{NoTls, Client};
use uuid::Uuid;
use parser::pubchem::Compound;
use std::error::Error;


#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    // Connect to PostgreSQL database
    /*let (client, connection) = tokio_postgres::connect("host=localhost user=cardinal dbname=orangebook password='password'", NoTls).await?;
    tokio::spawn(async move {
        if let Err(e) = connection.await {
            eprintln!("Connection error: {}", e);
        }
    });

    parser::load_orangebook("./products.txt", client).await.unwrap();
    */
    println!("{:?}", Compound::fetch_compound_data("D-Glucose").await.unwrap());
    Ok(())
}