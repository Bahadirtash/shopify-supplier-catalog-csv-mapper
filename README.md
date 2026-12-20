# 🦀 Shopify & Supplier Storefront to Import-Ready CSV/JSON Margin Mapper (`100% Rust`)

<!-- BAHATECH-MULTI-CHANNEL-START -->
## Enterprise Offline License, Cloud API & AI Agent Endpoint

- **Full Offline Lifetime License (`$0/mo`, zero cloud upload):** [Snap2Shopify — Universal Supplier Catalog to Shopify CSV Mapper — $129](https://omni.bahatechsoftware.com/supplier-to-shopify-mapper.html)  
  *Need all 14 compliance & cybersecurity suites + Chrome MV3 Extensions?* [Omni All-14 Master Pass — $499](https://omni.bahatechsoftware.com/#bundle)
- **Hosted Cloud API (Pay-Per-Event, zero setup):** [Apify Store — `bahatech/shopify-supplier-catalog-csv-mapper`](https://apify.com/bahatech/shopify-supplier-catalog-csv-mapper)
- **AI Agent Pay-Per-Call (`x402` v2 Base Mainnet USDC, PayAI Bazaar indexed):** [`https://bahatech-revenue-engine-5imrbgsjoq-ew.a.run.app`](https://bahatech-revenue-engine-5imrbgsjoq-ew.a.run.app)

### Run as a CI/CD GitHub Action (`$0`)
```yaml
name: Compliance Check
on: [push, pull_request]
jobs:
  audit:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: Bahadirtash/shopify-supplier-catalog-csv-mapper@v1
        with:
          supplier_url: "https://allbirds.com"
          retail_markup_multiplier: "1.35"
```

<!-- BAHATECH-MULTI-CHANNEL-END -->

[![Bahadirtash/shopify-supplier-catalog-csv-mapper MCP server](https://glama.ai/mcp/servers/Bahadirtash/shopify-supplier-catalog-csv-mapper/badges/score.svg)](https://glama.ai/mcp/servers/Bahadirtash/shopify-supplier-catalog-csv-mapper)

Zero-overhead **100% Pure Rust** e-commerce catalog normalizer and **Standby MCP Server (`/mcp`)** for dropshippers, wholesale B2B distributors, and Shopify migration agencies.

## Key Capabilities
- **Universal Storefront Extraction:** Pulls public `/products.json` catalogs or Schema.org `ld+json` Product markup from supplier storefronts in milliseconds.
- **Automated Retail Markup & `.99` Psychological Rounding:** Apply any multiplier (e.g., `marginMultiplier: 1.35` for +35% gross markup) and automatically round retail prices to `.99` (`roundTo99: true`).
- **Import-Ready Shopify CSV Row Per Variant:** Emits both structured JSON fields (`handle`, `title`, `vendor`, `sku`, `supplierPrice`, `retailPrice`, `inStock`, `imageUrl`) and a ready-to-append **`shopifyCsvRow`** matching Shopify's official Product CSV import columns.
- **Standby MCP Tool (`map_shopify_catalog`):** Let AI merchandising agents fetch, price, and format supplier catalogs on demand via `POST /mcp`.

## Example Input JSON
```json
{
  "storeUrls": [
    "https://helmboots.com"
  ],
  "marginMultiplier": 1.35,
  "roundTo99": true,
  "maxProductsPerStore": 25
}
```

## Enterprise GS1 GTIN-14 & ERP Catalog Suite
For offline ERP barcode/GTIN-14 check-digit validation and bulk catalog tools, visit **[BahaTech OmniServices](https://omni.bahatechsoftware.com/)**.

---

## Inspect & Test Online (Glama MCP Directory)

Inspect exported MCP tool schemas on [Glama MCP Servers](https://glama.ai/mcp/servers/Bahadirtash/shopify-supplier-catalog-csv-mapper) or test JSON-RPC calls with [MCP Inspector](https://glama.ai/mcp/inspector).

<!-- BAHATECH-ECOSYSTEM-START -->

## Official Packages, Extensions & Pro License

- **crates.io (100% Pure Rust CLI):** `cargo install shopify-supplier-catalog-csv-mapper` — [https://crates.io/crates/shopify-supplier-catalog-csv-mapper](https://crates.io/crates/shopify-supplier-catalog-csv-mapper)
- **Glama.ai MCP Directory:** [https://glama.ai/mcp/servers/@Bahadirtash/shopify-supplier-catalog-csv-mapper](https://glama.ai/mcp/servers/@Bahadirtash/shopify-supplier-catalog-csv-mapper)
- **Mozilla Firefox Add-on:** [https://addons.mozilla.org/en-US/firefox/addon/snap2shopify/](https://addons.mozilla.org/en-US/firefox/addon/snap2shopify/)
- **Open VSX (Cursor / Windsurf / VSCodium, Verified):** [https://open-vsx.org/namespace/bahatech](https://open-vsx.org/namespace/bahatech)
- **24/7 x402 v2 / MonetizedMCP Endpoint (Base USDC):** `https://bahatech-revenue-engine-5imrbgsjoq-ew.a.run.app/mcp`
- **Interactive Compliance Guide:** [https://omni.bahatechsoftware.com/guides/shopify-supplier-csv-catalog-mapping-guide.html](https://omni.bahatechsoftware.com/guides/shopify-supplier-csv-catalog-mapping-guide.html)
- **Instant Pro / Master Pass License (Polar.sh — Card / Apple Pay / Google Pay):** [Buy via Polar.sh](https://buy.polar.sh/polar_cl_c31oqV7mkGvLVGdrNDGdKRzjI3rPf2FE3MHw14KlAVG) • [All 15 Suites Storefront](https://omni.bahatechsoftware.com)

<!-- BAHATECH-ECOSYSTEM-END -->
