# gpadaka.com

Situs pribadi Gusti Padaka. Dibangun dengan [Laravel for Rust](https://laravel.com/rust/docs) 0.3 dan Inertia v3 (React, TypeScript, Tailwind v4), dengan server-side rendering supaya halaman lengkap sejak HTML pertama.

Desain: putih dan `#111`, satu aksen kobalt `#1a4be0`, sudut tajam, font Onest dan JetBrains Mono. Tokennya ada di `resources/css/app.css`.

## Menjalankan di laptop

Butuh Rust 1.99+, Node 24, pnpm 12, dan PostgreSQL (di laptop ini: Postgres 17 dari EnvKit, user `postgres`).

```bash
cp .env.example .env
laravel key:generate             # isi APP_KEY
pnpm install
laravel migrate                  # buat tabel di database `gpadaka`
pnpm dev                         # server Rust, queue worker, dan Vite sekaligus
```

Buka http://127.0.0.1:8000. Perubahan di `src/` membuat server di-build ulang dan dijalankan lagi; perubahan di `resources/js/` langsung tampil lewat hot reload.

| Perintah | Untuk |
|---|---|
| `pnpm dev` | Server development |
| `pnpm build:ssr` lalu `pnpm ssr` | Build aset dan bundle SSR, lalu jalankan server SSR |
| `pnpm types:check` | TypeScript |
| `pnpm check` / `pnpm check:fix` | Lint dan format frontend |
| `cargo test` | Test Rust |
| `cargo clippy --all-targets` / `cargo fmt` | Lint dan format Rust |
| `laravel route:list` | Daftar route |

## Struktur

| Bagian | Di mana |
|---|---|
| Route | `src/routes/web.rs` |
| Halaman beranda (handler, meta SEO, JSON-LD `Person`) | `src/http/handlers/home.rs` |
| Isi portofolio, sementara sebelum ada admin | `src/content.rs` |
| Default `<head>` (deskripsi, canonical, Open Graph) | `src/app.rs`, `with_head` |
| Halaman React | `resources/js/pages/` |
| Komponen dan tipe props | `resources/js/components/`, `resources/js/types/` |
| Screenshot proyek | `public/images/projects/` |

## Docker

Satu image berisi binary Rust (HTTP di port 8000) dan Node untuk server SSR. Saat container mulai, `docker/entrypoint.sh` menjalankan migrasi, menyalakan server SSR, lalu aplikasinya. Health check: `/up`.

Coba image produksi di laptop, dengan PostgreSQL-nya sendiri:

```bash
APP_KEY=$(./target/debug/gpadaka key:generate --show) docker compose up --build
```

Lalu buka http://localhost:8080.

### Coolify

Deploy dengan build pack **Dockerfile**, port **8000**, health check path `/up`. Database: resource PostgreSQL Coolify (backup-nya bisa ke R2 seperti Shift Master). Environment yang wajib:

```ini
APP_KEY=base64:...               # buat sekali: ./gpadaka key:generate --show, jangan pakai kunci laptop
APP_URL=https://gpadaka.com
APP_NAME="Gusti Padaka"
DATABASE_URL=postgres://user:password@host:5432/gpadaka
```

`APP_ENV=production`, `APP_DEBUG=false`, `INERTIA_SSR=true`, dan `SERVER_HOST=0.0.0.0` sudah diatur di image.
