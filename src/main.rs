use cardinal_coingecko::{CoinGecko, markets};

#[tokio::main(flavor = "current_thread")]
async fn main() -> anyhow::Result<()> {
    let tokens = match std::env::args().skip(1).collect::<Vec<_>>().as_slice() {
        [] => {
            eprintln!("Synthetic sample data. Use --live for CoinGecko quotes.");
            markets(include_bytes!("../sample.json"))?
        }
        [flag] if flag == "--live" => {
            let key = std::env::var("COINGECKO_PRO_API_KEY")
                .map_err(|_| anyhow::anyhow!("Set COINGECKO_PRO_API_KEY to fetch live quotes"))?;
            let tokens = CoinGecko::new(&key)?.fetch().await?;
            eprintln!("Data by CoinGecko API  https://www.coingecko.com/en/api");
            tokens
        }
        _ => anyhow::bail!("Usage: cardinal-coingecko [--live]"),
    };
    println!("{}", serde_json::to_string_pretty(&tokens)?);
    Ok(())
}
