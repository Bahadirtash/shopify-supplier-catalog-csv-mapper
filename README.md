# 🦀 Shopify & Supplier Storefront to Import-Ready CSV/JSON Margin Mapper (`100% Rust`)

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
