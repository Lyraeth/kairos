# Menjalankan server {#running-the-server}

## Alamat dan waktu mulai {#address-and-startup}

Kamu bisa langsung memberi alamat halaman saat memasang server, tanpa ditanya:

```shell
KAIROS_URL=https://status.example.com deploy/install.sh
```

Untuk menggantinya nanti, ubah `APP_URL` di `~/.local/share/kairos-server/.env`. Setelah itu, mulai ulang servernya:

```shell
systemctl --user restart kairos-server
```

Server mulai saat kamu login. Kalau mau server mulai saat komputer menyala, jalankan:

```shell
loginctl enable-linger
```

## Buka halamanmu ke internet {#put-it-on-the-internet}

Server hanya bisa diakses dari komputermu, di `127.0.0.1:8001`. [Cloudflare Tunnel](https://developers.cloudflare.com/cloudflare-one/connections/connect-networks/) bisa membukanya ke internet tanpa membuka port. Arahkan hostname kamu ke `http://localhost:8001`. Pakai hostname yang sama dengan `APP_URL`.

Reverse proxy lain juga bisa, asal memenuhi tiga syarat. Contoh di tabel ini untuk nginx.

| Syarat | Pengaturan nginx |
| --- | --- |
| Meneruskan header `Host` yang asli. Server memakainya untuk menyembunyikan bagian `/api` milikmu dari internet. | `proxy_set_header Host $host;` |
| Memberi tahu apakah pengunjung memakai HTTPS. | `proxy_set_header X-Forwarded-Proto $scheme;` |
| Langsung mengirim pembaruan live. | `proxy_buffering off;` |

## Tambahkan ke HP {#add-it-to-a-phone}

Buka halamanmu di HP, lalu ikuti cara untuk HP-mu:

- Di Android, buka menu Chrome, lalu pilih **Tambahkan ke layar utama**.
- Di iPhone, ketuk **Bagikan** di Safari, lalu pilih **Tambah ke Layar Utama**.

Halamanmu akan terbuka seperti aplikasi, dengan nama dan mascot kamu. Halaman ini tetap butuh internet. Setelah kamu ganti mascot, HP bisa menampilkan ikon lama untuk sementara.

## Perbarui Kairos {#update}

```shell
kairos update
```

Perintah ini menunjukkan apa saja yang baru, lalu minta izin dulu. Setelah kamu setuju, server dan agent diunduh, di-build, dan dipasang. Agent yang sedang jalan akan dimulai ulang.

Pembaruan berhenti tanpa mengubah apa pun kalau:

- repositorinya punya perubahan yang belum di-commit
- repositorinya tidak berada di branch `main`

Kalau repositorinya kamu pindahkan, tambahkan `--folder` dengan lokasi barunya. Cukup sekali.

Pengaturanmu tidak hilang. Halaman yang sedang terbuka memuat ulang sendiri kalau tampilannya berubah.

Untuk membaca log server, jalankan:

```shell
journalctl --user -u kairos-server
```

## Badge {#badge}

Server kamu menggambar badge status di `/badge.svg`. Pasang di README GitHub seperti ini:

```markdown
[![Lagi apa sekarang](https://status.example.com/badge.svg?lang=id)](https://status.example.com)
```

`?lang=id` membuat badge berbahasa Indonesia. Tanpa itu, badge memakai bahasa Inggris.

Badge hanya menyebut hal umum, misalnya sedang ngoding atau mendengarkan musik. Nama project, lagu, aplikasi, dan pesan statusmu tidak pernah disebut, karena GitHub menyimpan salinan gambar. Karena salinan itu juga, badge bisa terlambat beberapa menit.

Gambarnya tidak bisa dimuat saat komputermu mati.
