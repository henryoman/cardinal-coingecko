# Cardinal · CoinGecko on Solana

[Open Cardinal Gacha](https://www.cardinal.onelab.im/gacha) · [Rust client](src/lib.rs) · [Long Tail Hackathon](https://superteam.fun/earn/hackathon/long-tail)

How much SOL does a card pack cost, and how much volume is moving through the platforms that sell it? Cardinal lets collectors compare pack prices and platform activity in USD or SOL, then check the markets for SOL, JUP and CARDS on the same page.

## What we built for Long Tail

Cardinal is an existing trading-card terminal. On December 14, 2026, we added the **Gacha · Solana** dashboard, including its token comparison table and USD/SOL switch. This repository contains the CoinGecko part of the Rust backend, with a small command-line runner so you can try it independently. The full dashboard runs at the link above.

## How CoinGecko API is used

Open **Tokens** to compare price, 24-hour trading volume, market cap and 24-hour price change. One [CoinGecko Pro markets request](https://docs.coingecko.com/reference/coins-markets) fetches all three assets in USD using the IDs `solana`, `jupiter-exchange-solana` and `collector-crypt`.

![Cardinal's Tokens tab showing SOL, JUP and CARDS markets](screenshots/tokens.png)

The [parser](src/lib.rs) retains the original decimal text for prices, volume and market cap. It preserves each quote's update time and leaves absent metrics null. Unknown assets and missing or zero prices are skipped. If SOL is unavailable, the dashboard keeps prices in USD.

## How Solana is used

Select **Blockchain**, then switch from **USD** to **SOL**. Cardinal combines Solana pack activity from DefiLlama with CoinGecko's SOL/USD quote. The **Machines** view applies the same rate to pack prices and insured values from Collector Crypt.

![Solana pack volumes by platform in SOL, with the exchange rate and timestamp below the table](screenshots/blockchain.png)

The dashboard divides each USD amount by the displayed SOL price. A seven-day volume in SOL is an estimate at that snapshot's rate. It does not measure how much SOL changed hands over the week. The integration is read-only and needs no wallet.

[Data by CoinGecko API](https://www.coingecko.com/en/api) · [DefiLlama](https://defillama.com/) · [Collector Crypt](https://collectorcrypt.com/)

## Run locally

Install [stable Rust](https://rustup.rs/), then run the following commands. The default run processes [synthetic sample data](sample.json) and prints the same token fields the dashboard consumes. The tests and sample need no API key.

```sh
git clone https://github.com/henryoman/cardinal-coingecko.git
cd cardinal-coingecko
cargo run --locked
cargo test --locked
```

For live quotes, set the environment variable shown in [`.env.example`](.env.example). This Bash example prompts for a Pro key without echoing it or saving it in shell history.

```bash
read -rsp 'CoinGecko Pro key: ' COINGECKO_PRO_API_KEY
echo
COINGECKO_PRO_API_KEY="$COINGECKO_PRO_API_KEY" cargo run --locked -- --live
unset COINGECKO_PRO_API_KEY
```

Each live command starts a new client and uses the API key's request budget. In a server, share one `CoinGecko` instance across callers. It reserves one request per hour before sending, even if the request fails or the caller disconnects. Cardinal separately caches the full dashboard for an hour. That shared dashboard cache is outside this repository.

## License

The code in this repository is available under the [MIT License](LICENSE). Third-party data and marks remain with their respective owners.
