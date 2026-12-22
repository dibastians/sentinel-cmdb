# Gambaran Arsitektur

Versi umum. Isinya dapat berubah selama tahap perencanaan.

## Komponen

```
  Agen komputer        Pemindai jaringan
        │                     │
        └─────────┬───────────┘
                  ▼
        Aplikasi + Database
                  │
                  ▼
             Notifikasi
```

| Komponen | Tugas |
|---|---|
| Aplikasi | Halaman web, pembandingan data, persetujuan, laporan |
| Database | Data aset dan riwayat perubahan |
| Pemindai | Membaca perangkat di jaringan lokal |
| Agen | Melaporkan data komputer tempatnya terpasang |

## Teknologi yang direncanakan

- Backend: Rust
- Database: PostgreSQL
- Frontend: React dan TypeScript
- Pemasangan: container

## Mode pemasangan

- **Cloud:** aplikasi di server cloud, pemindai di jaringan lokal
- **Server sendiri:** semua komponen di satu server

## Prinsip keamanan

- Akses ke perangkat cukup hak baca
- Kredensial disimpan terenkripsi dan tidak ditampilkan kembali
- Tidak ada kata sandi bawaan
- Hak akses diperiksa di server
- Data rahasia tidak dikirim lewat notifikasi
