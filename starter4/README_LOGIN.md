# README_LOGIN.md — Sprint 04 • Vector Valley

Panduan singkat alur login, cara menjalankan build WASM & server, serta akun uji coba untuk proyek **Laboratorium Matriks (Sprint 04 • Vector Valley)** — Mata Kuliah Aljabar Linear (Praktikum), Kelas 2C / Kelompok 3 (Nurul Salmahat — `251524083`, Sahla Fadhilah Rahim — `251524085`).

## 1. Akun & Konfigurasi Uji Coba

- **URL Aplikasi:** `http://localhost:43106/`
- **Akun Uji (dari `server/game.db`):**
  - Username: `Nusa123`
  - Password: `NusaSukses`
- **Catatan Akun Baru / Lokal:** Login pertama menggunakan nama baru akan membuat akun lokal baru. Jika nama uji sudah dipakai, gunakan nama unik (contoh di jobsheet: `uji-sprint04` / `Vector-Uji-04!`).
- **Persistensi Data:** Progres penyelesaian panel/ruangan **B1–B4** tersimpan otomatis di database (`server/game.db`) tanpa tombol simpan manual, sehingga tetap bertahan setelah server di-*restart* atau peramban dimuat ulang.

## 2. Alur Login

1. Pastikan server Rust sudah berjalan dan buka `http://localhost:43106/` di peramban.
2. Masukkan **Username** dan **Password** akun uji (`Nusa123` / `NusaSukses`) atau kredensial akun lokal baru.
3. Setelah masuk, gerakkan karakter menggunakan **WASD** atau **tombol panah** ke area tangga/pintu ruangan, lalu tekan **E** (atau tombol **Interaksi (E)**) untuk membuka panel **B1–B4**.
4. Untuk menguji persistensi progres (Bagian 4 jobsheet): hentikan server dengan `Ctrl+C`, jalankan ulang server, buka kembali `http://localhost:43106/`, lalu login dengan username dan password yang sama.

## 3. Cara Menjalankan Program

### Prasyarat
- Rust & Cargo (`rustc`, `cargo`)
- Target WASM: `rustup target add wasm32-unknown-unknown`
- `wasm-pack`
- Perangkat build C/C++ (sesuai OS)

### Menjalankan Unit Test Rust
Dari folder `game_wasm`:
```bash
cargo test --locked