# Kebutuhan Bisnis

Versi umum. Isinya dapat berubah selama tahap perencanaan.

## Latar belakang

Perubahan pada aset TI sering terjadi tanpa catatan. Akibatnya, tim kesulitan saat menangani gangguan, mengalihkan pekerjaan, atau menghadapi audit. Aplikasi yang hanya mengandalkan input manual cenderung ditinggalkan, sehingga pencatatannya perlu berjalan otomatis.

## Tujuan

- Aset tercatat tanpa harus diketik satu per satu
- Perubahan diketahui tanpa bergantung pada ingatan
- Alasan perubahan bisa diisi dengan cepat
- Riwayat mudah dicari dan bisa dipakai sebagai bukti

## Pengguna

| Pengguna | Kebutuhan |
|---|---|
| Tim TI | Catatan terisi sendiri, cukup menambahkan alasan |
| Pemilik aset | Mengetahui dan menyetujui perubahan penting |
| Auditor | Melihat dan mengekspor bukti tanpa bisa mengubahnya |
| Administrator | Pemasangan dan pengaturan yang mudah |

## Ruang lingkup

**Termasuk:** inventaris aset, deteksi perubahan, alasan perubahan, relasi antar-CI, persetujuan perubahan, notifikasi, dan laporan.

**Tidak termasuk:** tiket layanan, pemantauan performa, pemindaian kerentanan, dan mengubah konfigurasi perangkat.

## Prinsip

- Aplikasi hanya membaca perangkat, tidak mengubahnya
- Data yang dikumpulkan dari komputer pengguna dibatasi seperlunya
- Riwayat tidak bisa diubah lewat aplikasi
- Satu instalasi untuk satu organisasi

## Dukungan terhadap ISO/IEC 27001:2022

Aplikasi dirancang untuk membantu menyediakan bukti bagi kontrol inventaris aset (A.5.9), manajemen konfigurasi (A.8.9), pencatatan log (A.8.15), dan manajemen perubahan (A.8.32). Memakai aplikasi ini tidak otomatis membuat organisasi patuh.
