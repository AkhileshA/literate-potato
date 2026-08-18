# Module 06 — Azure Blob Storage (Azurite emulator)

## Run it

```bash
docker compose up -d                       # start Azurite on :10000
cargo run -p module-06-azure-blob
```

Azurite needs the `demodata` container to exist before any blob writes. If the
module can't create it automatically (SharedKey signing varies by emulator
version), create it once with the Azure CLI:

```bash
az storage container create --name demodata --connection-string \
  'DefaultEndpointsProtocol=http;AccountName=devstoreaccount1;AccountKey=Eby8vdM02xNOcqFlqUwJPLlmEtlCDXJ1OUzFT50uSRZ6IFsuFq2UVErCz4I6tq/K1SZFPTOtr/KBHBeksoGMGw==;BlobEndpoint=http://127.0.0.1:10000/devstoreaccount1;'
```

## What you learn

DataFusion treats object stores (Azure Blob, S3, GCS) as **listing tables**
through the `object_store` crate. The setup is identical for real Azure —
only the endpoint/credentials change.

### The three steps

1. **Build the store** — `MicrosoftAzureBuilder` with the well-known emulator
   account/key (`with_use_emulator(true)` auto-fills them and allows HTTP):
   ```rust
   let store = MicrosoftAzureBuilder::new()
       .with_use_emulator(true)
       .with_container_name("demodata")
       .build()?;
   ```
2. **Register it with the session** for a URL prefix:
   ```rust
   ctx.register_object_store(&Url::parse("azure://demodata/")?, Arc::new(store));
   ```
3. **Read/write through DataFusion** — `write_parquet("azure://demodata/x.parquet")`
   and `register_parquet(...)` now resolve through the object store, and listing
   tables over `azure://` work exactly like local files.

### Going to real Azure

Replace the builder with `with_account(...)` / `with_access_key(...)` (or
`with_bearer_token_authorization` / client-secret OAuth) and drop
`with_use_emulator`. Nothing else changes — the same code reads from real blob
storage. Store credentials in env vars (`AZURE_STORAGE_ACCOUNT_NAME`,
`AZURE_STORAGE_ACCOUNT_KEY`) or use `MicrosoftAzureBuilder::from_env()`.

## Exercises

1. Set `AZURE_STORAGE_ACCOUNT_NAME`/`AZURE_STORAGE_ACCOUNT_KEY` env vars and use
   `MicrosoftAzureBuilder::from_env()`.
2. Query a folder of Parquet files: `register_listing_table` over
   `azure://demodata/` with a glob.
3. Switch the `hello.txt` write to `put_opts` with `IfNotExists` mode.

## Next

Module 07 consumes Kafka with a custom streaming TableProvider.
