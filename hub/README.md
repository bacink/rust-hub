# BKPSDM HUB

Implementasi **BKPSDM HUB v2** — central integration platform BKPSDM Kabupaten Karawang.

| | |
|---|---|
| Spesifikasi | [`../docs/04-spesifikasi-teknis-hub.md`](../docs/04-spesifikasi-teknis-hub.md) |
| PRD | [`../docs/02-prd-bkpsdm-hub.md`](../docs/02-prd-bkpsdm-hub.md) |
| Stack | Rust 1.99 · `laravel-rust` 0.3.0 · PostgreSQL 18 · Inertia + Svelte 5 |
| Status | T13 — adapter sim_asn, fixture nyata, mapping & upsert |

## Menjalankan

```bash
cp .env.example .env                 # isi APP_KEY dan DATABASE_URL
cargo run -- migrate:fresh --seed    # bangun ulang skema bersih + seed adapters
cargo run -- migrate --seed          # jalankan migrasi & seeder adapters
cargo run -- migrate:status
cargo run -- credentials:reencrypt --dry-run
cargo run                            # http://127.0.0.1:8000
curl http://127.0.0.1:8000/api/v1/health
curl http://127.0.0.1:8000/up
```

`cargo test` menjalankan uji integrasi health dan migrasi PostgreSQL (`refresh_database`).

## Batas yang tidak boleh dilanggar

1. Tidak ada endpoint/kredensial integrasi di source atau `.env`; hanya bootstrap infra.
2. Kredensial integrasi hanya di database, terenkripsi `crypt::Encrypter` (ADR-010).
3. Isolasi `application_id` ditegakkan di query; pelanggaran → 404 (ADR-004).
4. Storage/CloudBox bukan bagian HUB v2 (ADR-011).
5. Portal admin login lewat SSO SIM-ASN, bukan password lokal (ADR-012).
6. `per_page` SIM-ASN maksimum 100; `politisi` tidak dikonsumsi (O-03/O-08).
7. Coding agent tidak boleh mengisi O-05 (retensi) dengan asumsi — pakai `TODO(O-05)`.

## Struktur

```
src/
├── lib.rs            # Application::configure, routing
├── main.rs
├── routes/           # web (portal), api (/api/v1), console
├── http/             # middleware, handlers/api, problem details
├── actions/          # use case lintas modul
├── models/           # satu file per tabel
├── integrations/     # adapter SPI + generic_rest + custom
├── crypto/           # CredentialBox, key ring
├── security/         # SSRF guard, redaksi
├── seeders/          # seeder idempoten (adapters)
├── sync/             # mesin sinkronisasi
└── jobs/             # job antrean
database/migrations/  # migrasi Rust forward-only (T02)
```

Modul kosong adalah placeholder yang batasnya sudah ditetapkan dokumen; jangan menambah
akses tabel langsung antar modul.
