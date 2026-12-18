pub mod pubchem;
use std::fs::File;
use std::io::{self, BufRead};
use std::path::Path;
use uuid::Uuid;

#[derive(Debug)]
struct OrangeBookEntry {
    ingredients: String,
    route: String,
    trade_name: String,
    applicant: String,
    strength: String,
    application_type: String,
    application_number: i32,
    approval_date: String,
    product_number: i32,
    applicant_full_name: String,
}

// The output is wrapped in a Result to allow matching on errors.
// Returns an Iterator to the Reader of the lines of the file.
fn read_lines<P>(filename: P) -> io::Result<io::Lines<io::BufReader<File>>>
where P: AsRef<Path>, {
    let file = File::open(filename)?;
    Ok(io::BufReader::new(file).lines())
}


pub async fn load_orangebook<P: AsRef<Path>>(path: P, client: tokio_postgres::Client) -> Result<(), Box<dyn std::error::Error>> {
    
    if let Ok(lines) = read_lines(path) {
        // Consumes the iterator, returns an (Optional) String
        
        for entry in lines {
            let entry = entry.unwrap();
            let fields: Vec<&str> = entry.split('~').collect();
            if fields.len() < 13 {
                continue; // Skip malformed entries
            }
    
            // Create an OrangeBookEntry from the fields
            let orange_book_entry = OrangeBookEntry {
                ingredients: fields[0].to_string(),
                route: fields[1].to_string(),
                trade_name: fields[2].to_string(),
                applicant: fields[3].to_string(),
                strength: fields[4].to_string(),
                application_type: fields[5].to_string(),
                application_number: fields[6].parse().unwrap_or(0),
                approval_date: fields[8].to_string(),
                product_number: fields[7].parse().unwrap_or(0),
                applicant_full_name: fields[12].to_string(),
            };
    
            // Insert into applicants table
            let applicant_id = Uuid::new_v4();
            client.execute(
                "INSERT INTO public.applicants (id, name, full_name) VALUES ($1, $2, $3)",
                &[&applicant_id, &orange_book_entry.applicant, &orange_book_entry.applicant_full_name],
            ).await?;
    
            // Insert into orangebook table
            let orange_book_id = Uuid::new_v4();
            client.execute(
                "INSERT INTO public.orangebook (id, ingredients, route, trade_name, applicant, strength, product_number) VALUES ($1, $2, $3, $4, $5, $6, $7)",
                &[&orange_book_id, &orange_book_entry.ingredients, &orange_book_entry.route, &orange_book_entry.trade_name, &orange_book_entry.applicant, &orange_book_entry.strength, &orange_book_entry.product_number],
            ).await?;
    
            // Insert into applications table (assume product ID is also known or generated)
            let application_id = Uuid::new_v4(); // Assuming we generate a new UUID for the application
            client.execute(
                "INSERT INTO public.applications (id, product, applicant, application_type, application_number, approval_date) VALUES ($1, $2, $3, $4, $5, $6)",
                &[&application_id, &orange_book_id, &applicant_id, &orange_book_entry.application_type, &orange_book_entry.application_number, &orange_book_entry.approval_date],
            ).await?;
        }
    }
    Ok(())
}