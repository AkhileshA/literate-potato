//! Module 06 — Azure Blob Storage (via Azurite emulator)
//!
//! DataFusion treats cloud object stores as first-class listing tables. We
//! register an `object_store::azure::MicrosoftAzure` store against the Azurite
//! emulator (running in Docker), then read/write Parquet through DataFusion.
//!
//! Concepts covered:
//!   * building an Azure `object_store` (well-known emulator account)
//!   * creating a container (Azurite requires it to exist before writing)
//!   * `ctx.register_object_store` + `register_listing_table` on `azure://...`
//!   * write a DataFrame to `azure://demodata/sales.parquet`, read it back
//!
//! Prerequisites: `docker compose up -d` (starts Azurite on :10000).

use datafusion::prelude::*;
use object_store::azure::MicrosoftAzureBuilder;
use object_store::path::Path;
use object_store::ObjectStore;
use std::path::PathBuf;
use std::sync::Arc;
use url::Url;

// Well-known Azurite credentials (public, emulator-only).
const ACCOUNT: &str = "devstoreaccount1";
const KEY: &str =
    "Eby8vdM02xNOcqFlqUwJPLlmEtlCDXJ1OUzFT50uSRZ6IFsuFq2UVErCz4I6tq/K1SZFPTOtr/KBHBeksoGMGw==";
const CONTAINER: &str = "demodata";

fn data_path(name: &str) -> String {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../data")
        .join(name)
        .to_string_lossy()
        .to_string()
}

/// Create the Azurite container with a SharedKey-signed PUT.
async fn create_container() -> Result<(), Box<dyn std::error::Error>> {
    use base64::Engine;
    use base64::engine::general_purpose::STANDARD as B64;
    use hmac::{Hmac, Mac};
    use sha2::Sha256;

    let url = format!("http://127.0.0.1:10000/{ACCOUNT}/{CONTAINER}?restype=container");
    let date = chrono::Utc::now().format("%a, %d %b %Y %H:%M:%S GMT").to_string();
    let version = "2020-10-02";

    // Canonicalized string for SharedKey (12 newline-separated header fields).
    let string_to_sign = format!(
        "PUT\n\n\n\n\n\n\n\n\n\n\n\n\nx-ms-date:{date}\nx-ms-version:{version}\n/{ACCOUNT}/{ACCOUNT}/{CONTAINER}\nrestype:container"
    );

    let key_bytes = B64.decode(KEY)?;
    let mut mac = Hmac::<Sha256>::new_from_slice(&key_bytes)?;
    mac.update(string_to_sign.as_bytes());
    let signature = B64.encode(mac.finalize().into_bytes());

    let resp = reqwest::Client::new()
        .put(&url)
        .header("x-ms-date", &date)
        .header("x-ms-version", version)
        .header("Authorization", format!("SharedKey {ACCOUNT}:{signature}"))
        .header("Content-Length", "0")
        .send()
        .await?;
    let status = resp.status();
    println!("create container '{CONTAINER}': HTTP {status}");
    if !status.is_success() {
        return Err(format!("container creation failed with HTTP {status}").into());
    }
    Ok(())
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 1. Build the Azure object store against the Azurite emulator.
    //    `with_use_emulator(true)` auto-fills the well-known account/key, sets
    //    the http://127.0.0.1:10000 endpoint and allows HTTP.
    let store = MicrosoftAzureBuilder::new()
        .with_use_emulator(true)
        .with_account(ACCOUNT)
        .with_access_key(KEY)
        .with_container_name(CONTAINER)
        .build()?;
    let store: Arc<dyn object_store::ObjectStore> = Arc::new(store);

    // 2. Azurite needs the container to exist before any blob writes.
    if let Err(e) = create_container().await {
        eprintln!(
            "WARNING: could not create container '{CONTAINER}' automatically: {e}\n\
             Create it manually and rerun, e.g.:\n\
               az storage container create --name {CONTAINER} --connection-string \
                 'DefaultEndpointsProtocol=http;AccountName={ACCOUNT};AccountKey=<azurite key>;\
                  BlobEndpoint=http://127.0.0.1:10000/{ACCOUNT};'"
        );
        return Ok(());
    }

    // 3. Register the store with the DataFusion session for the azure:// prefix.
    let ctx = SessionContext::new();
    let store_url = Url::parse(&format!("azure://{CONTAINER}/"))?;
    ctx.register_object_store(&store_url, store.clone());

    // 4. Write a local CSV -> Parquet -> Azure blob via DataFusion.
    let df = ctx.read_csv(data_path("sales.csv"), CsvReadOptions::new()).await?;
    let parquet_url = format!("azure://{CONTAINER}/sales.parquet");
    df.write_parquet(&parquet_url, datafusion::dataframe::DataFrameWriteOptions::new(), None)
        .await?;
    println!("wrote {parquet_url}");

    // Also demonstrate a raw object_store put (a small JSON blob).
    store
        .put_opts(
            &Path::from("hello.txt"),
            object_store::PutPayload::from("hello from object_store"),
            object_store::PutOptions::default(),
        )
        .await?;

    // 5. Read the Parquet back through a listing table.
    ctx.register_parquet("azure_sales", &parquet_url, ParquetReadOptions::default()).await?;

    println!("\n=== azure_sales ===");
    ctx.sql("SELECT product, SUM(quantity) AS units FROM azure_sales GROUP BY product")
        .await?
        .show()
        .await?;

    // 6. List the container to prove the blob round-trip.
    println!("\n=== listing azure://{CONTAINER}/ ===");
    let mut listing = store.list(Some(&Path::from("")));
    use futures::StreamExt;
    while let Some(obj) = listing.next().await {
        let obj = obj?;
        println!("  {} ({} bytes)", obj.location, obj.size);
    }

    Ok(())
}
