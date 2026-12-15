//! CoinGecko token quotes for Cardinal's Solana Gacha dashboard.
use reqwest::header::HeaderValue;
use serde::{Deserialize, Serialize};
use serde_json::value::RawValue;
use std::{
    sync::Mutex,
    time::{Duration, Instant},
};

const HOUR: Duration = Duration::from_secs(3600);

#[derive(Debug, Serialize, Clone, Deserialize)]
pub struct GachaToken {
    pub id: String,
    pub symbol: String,
    pub price_usd: String,
    pub volume_24h_usd: Option<String>,
    pub market_cap_usd: Option<String>,
    pub change_24h_percent: Option<f64>,
    pub updated_at: String,
}

fn amount(value: Option<Box<RawValue>>) -> anyhow::Result<Option<String>> {
    value.as_deref().map(decimal).transpose()
}

fn decimal(value: &RawValue) -> anyhow::Result<String> {
    // Validate the number but retain the provider's exact decimal representation.
    let amount: f64 = serde_json::from_str(value.get())?;
    anyhow::ensure!(amount >= 0.0, "Negative market amount");
    Ok(value.get().to_owned())
}

#[derive(Deserialize)]
struct Market {
    id: String,
    current_price: Option<Box<RawValue>>,
    total_volume: Option<Box<RawValue>>,
    market_cap: Option<Box<RawValue>>,
    price_change_percentage_24h: Option<f64>,
    last_updated: chrono::DateTime<chrono::Utc>,
}

/// Decode a CoinGecko coins/markets response into Cardinal token rows.
pub fn markets(bytes: &[u8]) -> anyhow::Result<Vec<GachaToken>> {
    let mut tokens = Vec::new();
    for row in serde_json::from_slice::<Vec<Market>>(bytes)? {
        let symbol = match row.id.as_str() {
            "solana" => "SOL",
            "jupiter-exchange-solana" => "JUP",
            "collector-crypt" => "CARDS",
            _ => continue,
        };
        let Some(price) = amount(row.current_price)? else {
            continue;
        };
        if price.parse::<f64>()? == 0.0 {
            continue;
        }
        tokens.push(GachaToken {
            id: row.id,
            symbol: symbol.into(),
            price_usd: price,
            volume_24h_usd: amount(row.total_volume)?,
            market_cap_usd: amount(row.market_cap)?,
            change_24h_percent: row.price_change_percentage_24h,
            updated_at: row.last_updated.to_rfc3339(),
        });
    }
    anyhow::ensure!(!tokens.is_empty(), "Missing CoinGecko markets");
    Ok(tokens)
}

// Reserve before sending, including when a caller disconnects or all providers fail.
fn reserve_quote(last: &mut Option<Instant>, now: Instant) -> bool {
    if last.is_some_and(|start| now.duration_since(start) < HOUR) {
        return false;
    }
    *last = Some(now);
    true
}

async fn read(request: reqwest::RequestBuilder) -> anyhow::Result<Vec<u8>> {
    let mut response = request.send().await?.error_for_status()?;
    let mut bytes = Vec::new();
    while let Some(chunk) = response.chunk().await? {
        anyhow::ensure!(
            bytes.len() + chunk.len() <= 4 * 1024 * 1024,
            "Oversized overview"
        );
        bytes.extend_from_slice(&chunk);
    }
    Ok(bytes)
}

/// Share one instance across callers to enforce the hourly request budget.
pub struct CoinGecko {
    client: reqwest::Client,
    key: HeaderValue,
    last_gecko_request: Mutex<Option<Instant>>,
}

impl CoinGecko {
    pub fn new(key: &str) -> anyhow::Result<Self> {
        anyhow::ensure!(!key.trim().is_empty(), "CoinGecko key missing");
        let mut key = HeaderValue::from_str(key.trim())?;
        key.set_sensitive(true);
        let client = reqwest::Client::builder()
            .timeout(Duration::from_secs(10))
            .redirect(reqwest::redirect::Policy::none())
            .build()?;
        Ok(Self {
            client,
            key,
            last_gecko_request: Mutex::new(None),
        })
    }

    fn request(&self) -> anyhow::Result<reqwest::RequestBuilder> {
        anyhow::ensure!(
            reserve_quote(
                &mut self.last_gecko_request.lock().expect("quote lock"),
                Instant::now()
            ),
            "Hourly quote already requested"
        );
        let request = self
            .client
            .get("https://pro-api.coingecko.com/api/v3/coins/markets")
            .header("x-cg-pro-api-key", self.key.clone())
            .query(&[
                ("vs_currency", "usd"),
                ("ids", "solana,jupiter-exchange-solana,collector-crypt"),
            ]);

        Ok(request)
    }

    /// Fetch SOL, JUP and CARDS in one request. A failed attempt also consumes the slot.
    pub async fn fetch(&self) -> anyhow::Result<Vec<GachaToken>> {
        markets(&read(self.request()?).await?)
    }
}

#[cfg(test)]
mod tests;
