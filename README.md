# Sentinel CMDB

CMDB (Configuration Management Database) open source yang menemukan aset TI secara otomatis, mencatat perubahannya, lalu menanyakan alasannya.

> **Status: kode awal, belum untuk dipakai di server.** Inventaris, relasi, perubahan (RFC), CSV, dan log audit sudah bisa dicoba di komputer sendiri. Penemuan aset otomatis belum dibuat.

## Masalah yang ingin diselesaikan

Banyak organisasi tidak punya catatan Configuration Item (CI). Saat sebuah CI berubah, tidak ada yang mencatat, lalu informasinya sulit dicari ketika diperlukan. Penyebabnya sederhana: membuat dokumentasi secara manual itu melelahkan.

## Cara kerja yang direncanakan

```
Pindai otomatis → Temukan perubahan → Tanya alasannya → Riwayat dan bukti audit
```

## Fitur yang direncanakan

- Penemuan aset otomatis: komputer, server, perangkat jaringan, dan penyimpanan
- Deteksi perubahan dengan nilai sebelum dan sesudah
- Permintaan alasan lewat email, Telegram, WhatsApp, atau Microsoft Teams
- Relasi antar-CI dan analisis dampak
- Pengajuan dan persetujuan perubahan
- Laporan untuk auditor
- Bisa dipasang di cloud maupun di server sendiri

## Mencoba di komputer sendiri

Perlu Rust, Node.js 20 atau lebih baru, dan PostgreSQL 15 atau lebih baru.

1. Buat database `sentinel_cmdb` (di Windows bisa memakai `scripts/setup-db.ps1`).
2. Salin `backend/.env.example` menjadi `backend/.env`, lalu isi. `JWT_SECRET` wajib minimal 32 karakter acak.
3. Jalankan backend: `cd backend && cargo run`
4. Jalankan frontend: `cd frontend && npm install && npm run dev`, lalu buka http://localhost:5173

Admin pertama dibuat dari `ADMIN_EMAIL` dan `ADMIN_PASSWORD`. Untuk mencoba dengan data contoh, isi `SEED_DEMO_DATA=true` dan `SEED_DEMO_PASSWORD` (minimal 12 karakter). Akun contohnya `admin@cmdb.local`, `ops@cmdb.local`, dan `auditor@cmdb.local`. Ketiganya memakai password itu, jadi jangan dipakai di server.

Tes: `cargo test` di `backend`, dan `python3 scripts/uji_api.py` saat backend berjalan dengan data contoh. Isi `SEED_DEMO_PASSWORD` yang sama di terminal tempat tes dijalankan.

## Dokumen

1. [Kebutuhan bisnis](docs/01-BRD.md)
2. [Kebutuhan produk](docs/02-PRD.md)
3. [Gambaran arsitektur](docs/03-ARSITEKTUR.md)

## Lisensi

Belum ditentukan.
