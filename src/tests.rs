#[test]
fn coingecko_quotes_preserve_precision_and_exclude_unusable_rates() {
    let rows = super::markets(br#"[
      {"id":"collector-crypt","current_price":0.137662,"total_volume":2917993,"price_change_percentage_24h":-0.89824,"last_updated":"2026-12-14T23:16:44.000Z"},
      {"id":"solana","current_price":0,"last_updated":"2026-12-14T23:16:44Z"}
    ]"#).unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].symbol, "CARDS");
    assert_eq!(rows[0].price_usd, "0.137662");
    assert_eq!(rows[0].volume_24h_usd.as_deref(), Some("2917993"));
    assert!(rows[0].market_cap_usd.is_none());
}

#[test]
fn failed_or_cancelled_quotes_cannot_spend_another_credit_within_an_hour() {
    let mut last = None;
    let now = std::time::Instant::now();
    assert!(super::reserve_quote(&mut last, now));
    assert!(!super::reserve_quote(
        &mut last,
        now + std::time::Duration::from_secs(3599)
    ));
    assert!(super::reserve_quote(
        &mut last,
        now + std::time::Duration::from_secs(3600)
    ));
}

#[test]
fn sample_preserves_decimal_text_and_provider_times() {
    let tokens = super::markets(include_bytes!("../sample.json")).unwrap();
    assert_eq!(
        tokens.iter().map(|t| t.symbol.as_str()).collect::<Vec<_>>(),
        ["SOL", "JUP", "CARDS"]
    );
    assert_eq!(tokens[0].price_usd, "125.00");
    assert_eq!(tokens[1].change_24h_percent, Some(-2.5));
    assert_eq!(tokens[2].price_usd, "0.123456789012345678");
    assert_eq!(tokens[2].updated_at, "2026-12-14T11:59:59+00:00");
}

#[test]
fn unknown_ids_and_null_prices_cannot_supply_a_quote() {
    let data = br#"[
        {"id":"other","current_price":5,"last_updated":"2026-12-14T12:00:00Z"},
        {"id":"solana","current_price":null,"last_updated":"2026-12-14T12:00:00Z"}
    ]"#;
    assert!(super::markets(data).is_err());
}

#[test]
fn request_batches_ids_and_reserves_before_sending() {
    assert!(super::CoinGecko::new(" ").is_err());
    let client = super::CoinGecko::new("fixture").unwrap();
    let request = client.request().unwrap().build().unwrap();
    assert_eq!(
        request.url().as_str(),
        "https://pro-api.coingecko.com/api/v3/coins/markets?vs_currency=usd&ids=solana%2Cjupiter-exchange-solana%2Ccollector-crypt"
    );
    assert!(request.headers()["x-cg-pro-api-key"].is_sensitive());
    assert!(client.request().is_err());
}
