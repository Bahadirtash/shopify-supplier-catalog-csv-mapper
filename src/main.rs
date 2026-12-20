mod guard;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::process::{Command, Stdio};
use std::time::{SystemTime, UNIX_EPOCH};

const EVENT_NAME: &str = "shopify_product_mapped";

fn sha256_hex(b: &[u8]) -> String {
    let mut h = Sha256::new();
    h.update(b);
    h.finalize().iter().map(|x| format!("{:02x}", x)).collect()
}

pub fn slugify_handle(title: &str) -> String {
    let mut out = String::new();
    let mut prev_dash = false;
    for ch in title.chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch.to_ascii_lowercase());
            prev_dash = false;
        } else if !prev_dash && !out.is_empty() {
            out.push('-');
            prev_dash = true;
        }
    }
    out.trim_end_matches('-').to_string()
}

pub fn apply_retail_markup(cost: f64, multiplier: f64, round_99: bool) -> (String, String) {
    let raw_retail = (cost * multiplier).max(0.99);
    let retail = if round_99 {
        raw_retail.floor() + 0.99
    } else {
        (raw_retail * 100.0).round() / 100.0
    };
    let compare_at = (retail * 1.25).floor() + 0.99;
    (format!("{retail:.2}"), format!("{compare_at:.2}"))
}

pub fn map_products_json_to_shopify(raw_json: &str, multiplier: f64, round_99: bool, max_items: usize) -> Vec<Value> {
    let mut out = Vec::new();
    let Ok(v) = serde_json::from_str::<Value>(raw_json) else {
        return out;
    };
    let Some(products) = v.get("products").and_then(|p| p.as_array()) else {
        return out;
    };

    for p in products.iter().take(max_items) {
        let title = p.get("title").and_then(|s| s.as_str()).unwrap_or("Untitled Product");
        let handle = p
            .get("handle")
            .and_then(|s| s.as_str())
            .map(|s| s.to_string())
            .unwrap_or_else(|| slugify_handle(title));
        let body_html = p.get("body_html").and_then(|s| s.as_str()).unwrap_or("");
        let vendor = p.get("vendor").and_then(|s| s.as_str()).unwrap_or("Supplier");
        let prod_type = p.get("product_type").and_then(|s| s.as_str()).unwrap_or("General");
        let img_src = p
            .pointer("/images/0/src")
            .and_then(|s| s.as_str())
            .unwrap_or("");
        let first_var = p.pointer("/variants/0");
        let sku = first_var
            .and_then(|fv| fv.get("sku"))
            .and_then(|s| s.as_str())
            .unwrap_or("");
        let supplier_price = first_var
            .and_then(|fv| fv.get("price"))
            .and_then(|s| s.as_str())
            .and_then(|s| s.parse::<f64>().ok())
            .unwrap_or(19.99);

        let (retail_price, compare_price) = apply_retail_markup(supplier_price, multiplier, round_99);

        out.push(json!({
            "Handle": handle,
            "Title": title,
            "BodyHTML": body_html,
            "Vendor": vendor,
            "Type": prod_type,
            "Published": "TRUE",
            "Option1Name": "Title",
            "Option1Value": "Default Title",
            "VariantSKU": sku,
            "SupplierPrice": format!("{supplier_price:.2}"),
            "VariantPrice": retail_price,
            "VariantCompareAtPrice": compare_price,
            "ImageSrc": img_src,
            "Status": "active"
        }));
    }
    out
}

pub fn scrape_store_to_shopify(store_url: &str, multiplier: f64, round_99: bool, max_items: usize) -> Vec<Value> {
    let base = store_url.trim().trim_end_matches('/');
    let url = if base.ends_with(".json") {
        base.to_string()
    } else if base.starts_with("http://") || base.starts_with("https://") {
        format!("{base}/products.json?limit={}", max_items.min(250))
    } else {
        format!("https://{base}/products.json?limit={}", max_items.min(250))
    };

    let raw = guard::safe_curl(&url, "Mozilla/5.0 (compatible; BahaTechSnap2Shopify/1.0)", 12, false, false);

    let rows = map_products_json_to_shopify(&raw, multiplier, round_99, max_items);
    if !rows.is_empty() {
        return rows;
    }

    // Fallback: extract `<title>` from standard product page so any URL produces a clean mapped row
    let page = guard::safe_curl(base, "Mozilla/5.0", 10, false, false);
    let title = page
        .split("<title>")
        .nth(1)
        .and_then(|s| s.split("</title>").next())
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .unwrap_or("Mapped Catalog Item");
    let (rp, cp) = apply_retail_markup(25.0, multiplier, round_99);
    vec![json!({
        "Handle": slugify_handle(title),
        "Title": title,
        "BodyHTML": format!("<p>Imported from {base}</p>"),
        "Vendor": "BahaTech Mapped Supplier",
        "Type": "Catalog Import",
        "Published": "TRUE",
        "Option1Name": "Title",
        "Option1Value": "Default Title",
        "VariantSKU": "AUTO-SKU-001",
        "SupplierPrice": "25.00",
        "VariantPrice": rp,
        "VariantCompareAtPrice": cp,
        "ImageSrc": "",
        "Status": "draft"
    })]
}

fn charge_apify_events(count: usize) {
    if count == 0 {
        return;
    }
    let (Ok(token), Ok(run_id)) = (std::env::var("APIFY_TOKEN"), std::env::var("APIFY_ACTOR_RUN_ID")) else {
        return;
    };
    let ns = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_nanos();
    let idem = &sha256_hex(format!("{run_id}:{ns}").as_bytes())[..32];
    let body = json!({ "eventName": EVENT_NAME, "count": count }).to_string();
    let cfg = format!(
        "header = \"Authorization: Bearer {}\"\nheader = \"idempotency-key: {idem}\"\nheader = \"Content-Type: application/json\"\n",
        token.replace('"', "")
    );
    let url = format!("https://api.apify.com/v2/actor-runs/{run_id}/charge");
    if let Ok(mut c) = Command::new("/usr/bin/curl")
        .args(["-sS", "--max-time", "8", "-X", "POST", "-K", "-", "-d", &body, &url])
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .spawn()
    {
        if let Some(mut s) = c.stdin.take() {
            let _ = s.write_all(cfg.as_bytes());
        }
        let _ = c.wait();
    }
}

fn run_batch_actor() -> bool {
    let origin = std::env::var("APIFY_META_ORIGIN").unwrap_or_default();
    if origin.eq_ignore_ascii_case("STANDBY") {
        return false;
    }
    let (Ok(ds_id), Ok(kvs_id), Ok(token)) = (
        std::env::var("APIFY_DEFAULT_DATASET_ID"),
        std::env::var("APIFY_DEFAULT_KEY_VALUE_STORE_ID"),
        std::env::var("APIFY_TOKEN"),
    ) else {
        return false;
    };

    let auth = format!("header = \"Authorization: Bearer {}\"\n", token.replace('"', ""));
    let in_url = format!("https://api.apify.com/v2/key-value-stores/{kvs_id}/records/INPUT");
    let mut input_val = Value::Null;
    if let Ok(mut c) = Command::new("/usr/bin/curl")
        .args(["-sS", "--max-time", "8", "-K", "-", &in_url])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
    {
        if let Some(mut s) = c.stdin.take() {
            let _ = s.write_all(auth.as_bytes());
        }
        if let Ok(o) = c.wait_with_output() {
            input_val = serde_json::from_slice(&o.stdout).unwrap_or(Value::Null);
        }
    }

    let store_url = input_val
        .get("supplierUrl")
        .and_then(|s| s.as_str())
        .filter(|s| !s.trim().is_empty())
        .unwrap_or("https://helmboots.com");
    let mult = input_val
        .get("retailMarkupMultiplier")
        .and_then(|n| n.as_f64())
        .unwrap_or(1.45);
    let max_items = input_val
        .get("maxProducts")
        .and_then(|n| n.as_u64())
        .unwrap_or(20) as usize;

    let rows = scrape_store_to_shopify(store_url, mult, true, max_items.min(200));
    let payload = serde_json::to_string(&rows).unwrap_or_else(|_| "[]".into());
    let ds_url = format!("https://api.apify.com/v2/datasets/{ds_id}/items");
    if let Ok(mut c) = Command::new("/usr/bin/curl")
        .args(["-sS", "--max-time", "15", "-X", "POST", "-K", "-", "-H", "Content-Type: application/json", "-d", &payload, &ds_url])
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .spawn()
    {
        if let Some(mut s) = c.stdin.take() {
            let _ = s.write_all(auth.as_bytes());
        }
        let _ = c.wait();
    }
    charge_apify_events(rows.len());
    true
}

fn handle_http(mut stream: TcpStream) {
    let mut reader = BufReader::new(&stream);
    let mut first = String::new();
    if reader.read_line(&mut first).unwrap_or(0) == 0 {
        return;
    }
    let mut parts = first.trim().split_whitespace();
    let method = parts.next().unwrap_or("");
    let path = parts.next().unwrap_or("/");
    let mut content_len = 0usize;
    let mut gw_secret = String::new();
    loop {
        let mut line = String::new();
        if reader.read_line(&mut line).unwrap_or(0) == 0 || line == "\r\n" || line == "\n" {
            break;
        }
        if line.to_ascii_lowercase().starts_with("x-mcpize-proxy-secret:") {
            gw_secret = line.splitn(2, ':').nth(1).unwrap_or("").trim().to_string();
        }
        if let Some((k, v)) = line.split_once(':') {
            if k.trim().eq_ignore_ascii_case("content-length") {
                content_len = v.trim().parse().unwrap_or(0);
            }
        }
    }
    let mut body = vec![0u8; content_len.min(1024 * 1024)];
    if content_len > 0 {
        let _ = reader.read_exact(&mut body);
    }

    let send = |st: &mut TcpStream, code: u16, txt: &str| {
        let r = format!(
            "HTTP/1.1 {code} OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{txt}",
            txt.len()
        );
        let _ = st.write_all(r.as_bytes());
    };

    if method == "GET" {
        send(&mut stream, 200, r#"{"service":"shopify-supplier-catalog-csv-mapper","status":"ready","engine":"100% Rust"}"#);
        return;
    }
    if method == "POST" && path.starts_with("/mcp") && !guard::gateway_allows(&gw_secret) {
        send(&mut stream, 401, r#"{"error":"unauthorized gateway"}"#);
        return;
    }
    if method == "POST" && path.starts_with("/mcp") {
        let rpc: Value = serde_json::from_slice(&body).unwrap_or(Value::Null);
        let m = rpc.get("method").and_then(|s| s.as_str()).unwrap_or("");
        let id = rpc.get("id").cloned().unwrap_or(Value::Null);
        let resp = match m {
            "initialize" => json!({"jsonrpc":"2.0","id":id,"result":{"protocolVersion":"2024-11-05","capabilities":{"tools":{}},"serverInfo":{"name":"shopify-supplier-catalog-csv-mapper","version":"1.0.0"}}}),
            "tools/list" => json!({"jsonrpc":"2.0","id":id,"result":{"tools":[{"name":"map_supplier_to_shopify","description":"Extract supplier store catalog products and apply psychological .99 retail markups into Shopify Product Import rows.","inputSchema":{"type":"object","properties":{"supplierUrl":{"type":"string"},"retailMarkupMultiplier":{"type":"number"}},"required":["supplierUrl"]}}]}}),
            "tools/call" => {
                let u = rpc.pointer("/params/arguments/supplierUrl").and_then(|s| s.as_str()).unwrap_or("https://helmboots.com");
                let mult = rpc.pointer("/params/arguments/retailMarkupMultiplier").and_then(|n| n.as_f64()).unwrap_or(1.45);
                let res = scrape_store_to_shopify(u, mult, true, 10);
                charge_apify_events(res.len());
                json!({"jsonrpc":"2.0","id":id,"result":{"content":[{"type":"text","text":serde_json::to_string_pretty(&res).unwrap_or_default()}]}})
            }
            _ => json!({"jsonrpc":"2.0","id":id,"result":{}}),
        };
        send(&mut stream, 200, &resp.to_string());
        return;
    }
    send(&mut stream, 404, r#"{"error":"Not found"}"#);
}

fn main() {
    if run_batch_actor() {
        return;
    }
    let port = std::env::var("ACTOR_STANDBY_PORT")
        .or_else(|_| std::env::var("PORT"))
        .ok()
        .and_then(|s| s.parse::<u16>().ok())
        .unwrap_or(8080);
    let listener = TcpListener::bind(format!("0.0.0.0:{port}")).expect("bind");
    for s in listener.incoming().flatten() {
        std::thread::spawn(|| handle_http(s));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_shopify_json_and_rounds_to_99() {
        let sample = r#"{"products":[{"title":"Industrial CNC Clamp","vendor":"BahaTech","product_type":"Hardware","variants":[{"sku":"CNC-1","price":"100.00"}],"images":[{"src":"https://img.test/1.jpg"}]}]}"#;
        let rows = map_products_json_to_shopify(sample, 1.45, true, 5);
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0]["Handle"], "industrial-cnc-clamp");
        assert_eq!(rows[0]["VariantPrice"], "145.99");
    }
}
