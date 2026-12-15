# Cardinal Gacha

[Open the dashboard](https://www.cardinal.onelab.im/gacha) · [Watch the 40-second demo on X](https://x.com/cardinalonelab/status/2132985974607278262) · [Rust client](src/lib.rs) · [MIT license](LICENSE)

Cardinal Gacha helps collectors check pack odds, compare prices in USD or SOL, and see which Solana platforms are gaining volume.

We added Gacha to Cardinal on December 14, 2026 for [Long Tail · Analytics, Data & Media](https://superteam.fun/earn/listing/long-tail-analytics-data-and-media-with-coingecko-data/). This repo contains the CoinGecko client and a standalone Rust demo.

## How CoinGecko API is used

In **Machines**, open a pack to see stock and odds by tier from [Collector Crypt](https://collectorcrypt.com/). Switch from USD to SOL to price it using the latest SOL/USD quote. In the video, the $25 pack cost **0.4492 SOL** at $55.66 per SOL.

[Data by CoinGecko API](https://www.coingecko.com/en/api)

![The Omni pack in SOL with odds and stock by tier](screenshots/machines.png)

The same [markets request](https://docs.coingecko.com/reference/coins-markets) powers **Tokens**, where collectors can compare SOL, JUP and CARDS.

![SOL, JUP and CARDS prices, trading volume, market cap and daily change](screenshots/tokens.png)

## How Solana is used

Cardinal tracks onchain pack volume on Solana using [DefiLlama](https://defillama.com/) data. The dashboard recorded **$113M** in Solana pack volume out of **$127M** across all tracked chains from November 15 through December 14, 2026.

Open **Blockchain** to compare platforms. In the same snapshot, Collector Crypt led in weekly volume while Beezie grew 41.64% week over week.

![Solana pack volume by platform and weekly change](screenshots/blockchain.png)

## Run the Rust client

Install [stable Rust](https://rustup.rs/). The default run uses [synthetic sample data](sample.json) and needs no API key.

```sh
git clone https://github.com/henryoman/cardinal-coingecko.git
cd cardinal-coingecko
cargo run --locked
cargo test --locked
```

For live quotes, set `COINGECKO_PRO_API_KEY` in your shell and run `cargo run --locked -- --live`. Keep the key out of Git and leave the value in [`.env.example`](.env.example) empty.
