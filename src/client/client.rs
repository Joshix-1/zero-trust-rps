use super::ClientOptions;

pub async fn main(options: &ClientOptions) -> Result<(), Box<dyn std::error::Error>> {
    eprintln!("Connecting to {}", options.address);
    todo!()
}
