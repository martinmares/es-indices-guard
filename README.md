# es-indices-guard

Small CLI tool for checking Elasticsearch index settings. It reads a TOML
config, connects to an ES endpoint, and verifies selected settings per index
(for example `number_of_replicas` or `number_of_shards`). For settings that ES
allows to change dynamically, it can optionally repair them (`repair = true`).

## What it does

- Connects to an ES endpoint (optional basic auth).
- Loads server info and prints it to the log.
- For each configured index, loads `/_settings` and compares values.
- When `repair` is enabled for `number_of_replicas`, updates the index settings.
- For `number_of_shards` mismatches it only warns (requires reindex to change).

## Usage

```bash
cargo run -- -c ./config.toml
```

## Example config (TOML)

```toml
[endpoint]
name = "primary_es"
url = "${ES_ENDPOINT}"
root_certificates = "./certs"

[endpoint.basic_auth]
username = "${ES_USER}"
password = "${ES_PASSWD}"

[[indices]]
name = "app-refticket"

[[indices.checks]]
number_of_shards = 1

[[indices.checks]]
number_of_replicas = 0
repair = true

[[indices]]
name = "app-log-2024.04.29.21"

[[indices.checks]]
number_of_shards = 10
repair = true

[[indices.checks]]
number_of_replicas = 1
repair = true

[[indices]]
name = "app-log-2024.04.29.20"

[[indices.checks]]
number_of_shards = 1
repair = true

[[indices.checks]]
number_of_replicas = 0
repair = true
```
