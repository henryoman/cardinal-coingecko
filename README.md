# Cardinal · CoinGecko on Solana

[Live dashboard](https://www.cardinal.onelab.im/gacha) · [Rust client](src/lib.rs) · [MIT license](LICENSE)

Cardinal helps collectors compare card pack prices and platform volume in USD or SOL.

For [Long Tail](https://superteam.fun/earn/hackathon/long-tail), we added the **Gacha · Solana** dashboard to Cardinal on December 14, 2026. On December 15, we published its CoinGecko client here with a standalone demo.

## Run the demo

Install [stable Rust](https://rustup.rs/). The demo uses [sample data](sample.json) and needs no API key.

```sh
git clone https://github.com/henryoman/cardinal-coingecko.git
cd cardinal-coingecko
cargo run --locked
cargo test --locked
```

For live quotes, set `COINGECKO_PRO_API_KEY` in your shell and run `cargo run --locked -- --live`. Keep the key out of Git and leave [`.env.example`](.env.example) blank.

## How CoinGecko API is used

One [markets request](https://docs.coingecko.com/reference/coins-markets) fetches SOL, JUP and CARDS. Open **Tokens** to compare prices, trading volume, market caps and 24-hour changes.

![SOL, JUP and CARDS in the Tokens view](screenshots/tokens.png)

## How Solana is used

Open **Blockchain** and switch from **USD** to **SOL** to compare pack volume across Solana platforms. The amounts are estimates using the displayed SOL/USD rate. **Machines** uses the same rate for pack prices.

![Solana platform volumes with the SOL exchange rate and quote time](screenshots/blockchain.png)

[Data by CoinGecko API](https://www.coingecko.com/en/api) · [DefiLlama](https://defillama.com/) · [Collector Crypt](https://collectorcrypt.com/)
