# Setup database sentinel_cmdb pada PostgreSQL 15 lokal (Windows)
$psql = "C:\Program Files\PostgreSQL\15\bin\psql.exe"

if (-not (Test-Path $psql)) {
    Write-Error "psql.exe tidak ditemukan di $psql. Pastikan PostgreSQL 15 terinstal."
    exit 1
}

Write-Host "Membuat database 'sentinel_cmdb' jika belum ada..." -ForegroundColor Cyan
$env:PGPASSWORD = Read-Host "Masukkan password user PostgreSQL 'postgres'"

& $psql -U postgres -h localhost -p 5432 -tc "SELECT 1 FROM pg_database WHERE datname = 'sentinel_cmdb'" |
    Select-String -Quiet "1"

if ($LASTEXITCODE -ne 0) {
    Write-Error "Gagal terhubung ke PostgreSQL 15. Pastikan service postgresql-x64-15 sedang berjalan."
    exit 1
}

$exists = & $psql -U postgres -h localhost -p 5432 -tAc "SELECT 1 FROM pg_database WHERE datname = 'sentinel_cmdb'"
if ($exists -ne "1") {
    & $psql -U postgres -h localhost -p 5432 -c "CREATE DATABASE sentinel_cmdb;"
    Write-Host "Database 'sentinel_cmdb' berhasil dibuat." -ForegroundColor Green
} else {
    Write-Host "Database 'sentinel_cmdb' sudah ada." -ForegroundColor Yellow
}

Write-Host "Selesai! Saat backend Rust dijalankan (cargo run), migrasi & seed otomatis berjalan." -ForegroundColor Green
