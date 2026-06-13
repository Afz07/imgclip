# imgclip

Salin dan tempel gambar lewat clipboard langsung dari terminal di Linux — bekerja di **X11 maupun Wayland**, dengan deteksi otomatis.

`imgclip` menjembatani clipboard gambar dengan command-line, sehingga kamu bisa memindahkan gambar antara file dan clipboard lewat skrip atau perintah, bukan hanya lewat mouse. Berguna terutama untuk otomasi: menyimpan gambar dari clipboard ke file bernama-tanggal, atau menaruh gambar hasil skrip ke clipboard agar siap ditempel.

## Kenapa ini ada

Linux menangani clipboard gambar lewat dua sistem berbeda — `xclip` untuk X11 dan `wl-clipboard` untuk Wayland — dengan antarmuka yang berbeda dan tidak intuitif. `imgclip` menyatukan keduanya di balik satu perintah sederhana, dan memilih jalur yang benar secara otomatis sesuai display server yang sedang aktif.

## Prasyarat

Pasang tool clipboard sesuai display server kamu (cek dengan `echo $XDG_SESSION_TYPE`):

- **Wayland:** `wl-clipboard` (menyediakan `wl-copy` dan `wl-paste`)
- **X11:** `xclip`

Contoh pemasangan:

```sh
# Debian / Ubuntu
sudo apt install wl-clipboard   # untuk Wayland
sudo apt install xclip          # untuk X11

# Fedora
sudo dnf install wl-clipboard
sudo dnf install xclip

# Arch
sudo pacman -S wl-clipboard
sudo pacman -S xclip
```

## Instalasi

Butuh [Rust](https://rustup.rs) terpasang.

```sh
cargo install --git https://github.com/afz07/imgclip
```

Atau build dari sumber:

```sh
git clone https://github.com/afz07/imgclip
cd imgclip
cargo build --release
# binary ada di target/release/imgclip
```

## Pemakaian

Salin gambar dari file ke clipboard:

```sh
imgclip copy gambar.png
```

Ambil gambar dari clipboard dan simpan ke file:

```sh
imgclip paste hasil.png
```

Jika berhasil, perintah selesai tanpa output. Jika gagal, pesan error yang jelas dicetak ke stderr.

## Catatan

- Saat ini mendukung format PNG.
- Untuk nama file yang mengandung spasi, bungkus dengan tanda kutip atau gunakan autocomplete (Tab).

## Lisensi

MIT — lihat berkas [LICENSE](LICENSE).
