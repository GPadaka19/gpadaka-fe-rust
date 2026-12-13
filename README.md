# gpadaka.com

Situs pribadi Gusti Padaka. Dibangun dengan [Laravel for Rust](https://laravel.com/rust/docs) 0.3 dan Inertia v3 (React, TypeScript, Tailwind v4), dengan server-side rendering supaya halaman lengkap sejak HTML pertama.

Desain: putih dan `#111`, satu aksen kobalt `#1a4be0`, sudut tajam, font Onest dan JetBrains Mono. Tokennya ada di `resources/css/app.css`.

## Menjalankan di laptop

Butuh Rust 1.99+, Node 24, pnpm 12, dan PostgreSQL (di laptop ini: Postgres 17 dari EnvKit, user `postgres`).

```bash
cp .env.example .env
laravel key:generate             # isi APP_KEY
pnpm install
laravel migrate                  # buat tabel di database `gpadaka`, sekaligus isi awal portofolio
laravel admin:user               # buat akun admin (email dan password ditanyakan)
pnpm dev                         # server Rust, queue worker, dan Vite sekaligus
```

Buka http://127.0.0.1:8000, dan halaman admin di http://127.0.0.1:8000/admin. Perubahan di `src/` membuat server di-build ulang dan dijalankan lagi; perubahan di `resources/js/` langsung tampil lewat hot reload.

| Perintah | Untuk |
|---|---|
| `pnpm dev` | Server development |
| `pnpm build:ssr` lalu `pnpm ssr` | Build aset dan bundle SSR, lalu jalankan server SSR |
| `pnpm types:check` | TypeScript |
| `pnpm check` / `pnpm check:fix` | Lint dan format frontend |
| `cargo test` | Test Rust |
| `cargo clippy --all-targets` / `cargo fmt` | Lint dan format Rust |
| `laravel route:list` | Daftar route |
| `laravel admin:user` | Buat akun admin, atau ganti password-nya kalau email sudah ada |

## Struktur

| Bagian | Di mana |
|---|---|
| Route | `src/routes/web.rs` |
| Halaman beranda (handler, meta SEO, JSON-LD `Person`) | `src/http/handlers/home.rs` |
| Halaman proyek `/projects/{slug}` (meta SEO, gambar OG, JSON-LD `CreativeWork` dan breadcrumb) | `src/http/handlers/project.rs`, `resources/js/pages/Project.tsx` |
| Tulisan proyek, Markdown yang diubah ke HTML di server | `Project::description_html` di `src/models/project.rs` |
| `/sitemap.xml` dan `/robots.txt` | `src/http/handlers/seo.rs` |
| Download CV lewat form `/cv` (Turnstile, link bertanda tangan 15 menit) | `src/http/handlers/cv.rs`, `resources/js/pages/Cv.tsx` |
| Cek Turnstile dan notifikasi Telegram | `src/integrations/` |
| Upload CV dan daftar peminta di admin | `src/http/handlers/admin/cv.rs`, `resources/js/pages/admin/Cv.tsx` |
| Isi portofolio (profil, pengalaman, proyek, prestasi, bidang fokus) | tabel database, model di `src/models/` |
| Isi awal saat database masih kosong | `database/migrations/2026_12_13_100100_insert_initial_portfolio.rs` |
| Halaman admin: login dan CRUD | `src/http/handlers/admin/`, `resources/js/pages/admin/` |
| Perintah `admin:user` | `src/console/admin.rs` |
| Default `<head>` (deskripsi, canonical, Open Graph) | `src/app.rs`, `with_head` |
| Halaman React | `resources/js/pages/` |
| Komponen dan tipe props | `resources/js/components/`, `resources/js/types/` |
| Screenshot proyek bawaan | `public/images/projects/` |
| Screenshot yang di-upload dari admin | `storage/app/public/projects/`, tampil di `/storage/projects/...` |
| CV yang di-upload dari admin (privat, hanya lewat form) | `storage/app/private/cv/` |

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
DATABASE_URL=postgres://user:password@host:5432/gpadaka
```

`APP_ENV=production`, `APP_DEBUG=false`, `INERTIA_SSR=true`, dan `SERVER_HOST=0.0.0.0` sudah diatur di image. `APP_NAME` tidak wajib: tanpa variabel itu, nama situs di judul halaman tetap "Gusti Padaka" (`src/config/app.rs`).

File yang di-upload dari admin disimpan di `/app/storage/app`: screenshot di `public/`, CV di `private/`. Pasang **persistent storage** Coolify di `/app/storage/app`, kalau tidak, file-nya hilang setiap deploy.

Untuk download CV, tambahkan juga:

```ini
TURNSTILE_SITE_KEY=...           # Cloudflare → Turnstile → Add widget, untuk domain situs
TURNSTILE_SECRET_KEY=...
TELEGRAM_BOT_TOKEN=...           # opsional: notifikasi ke Telegram setiap ada yang download CV
TELEGRAM_CHAT_ID=...
```

Tanpa kunci Turnstile, form `/cv` menampilkan "CV tidak tersedia". Cara mendapatkan token bot dan chat ID ada di `.env.example`.

Akun admin dibuat sekali setelah deploy pertama, dari terminal container di Coolify:

```bash
./gpadaka admin:user
```

Tanpa terminal interaktif, isi password lewat environment supaya tidak tercatat di riwayat shell: `ADMIN_PASSWORD=... ./gpadaka admin:user --email kamu@contoh.com`.

Admin hanya bisa dibuka lewat Tailscale, di `https://admin.gpadaka.com`:

- `ADMIN_DOMAIN=admin.gpadaka.com` di environment Coolify membuat `/admin` hanya menjawab di host itu; di `gpadaka.com/admin` hasilnya 404.
- Record DNS `admin` mengarah ke IP Tailscale server (`100.64.50.20`), *DNS only* (tanpa proxy Cloudflare).
- Router Traefik untuk `admin.gpadaka.com` memakai allowlist IP Tailscale (`100.64.0.0/10`), jadi permintaan ke IP publik server dengan host itu ditolak.
- Sertifikatnya dari Let's Encrypt lewat DNS challenge Cloudflare, karena Let's Encrypt tidak bisa menjangkau IP Tailscale.
