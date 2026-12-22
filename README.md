# Sentinel CMDB

CMDB (Configuration Management Database) open source yang menemukan aset TI secara otomatis, mencatat perubahannya, lalu menanyakan alasannya.

> **Status: tahap perencanaan.** Belum ada aplikasi yang bisa dipasang. Isi repo ini baru dokumen rancangan dan masih bisa berubah.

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

## Dokumen

1. [Kebutuhan bisnis](docs/01-BRD.md)
2. [Kebutuhan produk](docs/02-PRD.md)
3. [Gambaran arsitektur](docs/03-ARSITEKTUR.md)

## Lisensi

Belum ditentukan.
