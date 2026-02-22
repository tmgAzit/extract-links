use select::document::Document;
use select::predicate::Name;
use std::error::Error;

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let client = reqwest::Client::new();
    let response = client
        .get("https://www.rust-lang.org/en-US/")
        .send()
        .await?;
    println!("Response: {response:#?}");

    let body = response.text().await?;

    println!("\nAll the links that are extracted:");
    Document::from_read(body.as_bytes())?
        .find(Name("a"))
        .filter_map(|node| node.attr("href"))
        .for_each(|link| println!("{link}"));

    Ok(())
}
