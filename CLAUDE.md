# Sentinel CMDB

CMDB open source: Rust (Axum, SQLx), PostgreSQL, dan React.

**Repo ini public.** Semua yang di-commit bisa dibaca siapa saja, termasuk riwayatnya.

## Aturan
- Jangan menulis nama klien, IP asli, topologi jaringan, atau kondisi keamanan perusahaan mana pun. Data contoh harus karangan.
- Jangan commit password, token, private key, atau `.env`.
- Catatan internal tidak disimpan di sini.
- Kerjakan di branch sendiri dari `main`, push, lalu buat pull request. Penggabungan ke `main` diputuskan pemilik.
- Dokumen ditulis dalam bahasa Indonesia yang sederhana.

## Status
Kode awal sudah bisa di-build dan dijalankan di komputer sendiri, tetapi belum untuk server. Penemuan aset otomatis belum dibuat.

## Perintah
- Backend: `cargo test` dan `cargo build` di `backend/`
- Frontend: `npm run build` di `frontend/`
- Uji API: `python3 scripts/uji_api.py`, saat backend berjalan dengan `SEED_DEMO_DATA=true`. Isi `SEED_DEMO_PASSWORD` yang sama untuk backend dan tes
