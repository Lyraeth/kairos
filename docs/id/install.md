# Pasang Kairos {#install}

Kairos punya dua bagian, dan keduanya jalan di komputermu. Agent membaca apa yang sedang kamu lakukan. Server menampilkannya di halamanmu.

![Halaman Kairos dengan rubah pixel, berisi project, aktivitas Claude, musik, dan aplikasi yang sedang dibuka](../screenshot.png)

## Yang kamu butuhkan {#what-you-need}

Siapkan ini dulu:

- Linux dengan systemd
- Rust 1.99 atau lebih baru
- Node.js 22.18+, 24.11+, atau 26+
- npm 10 atau lebih baru

Ubuntu menyediakan npm versi lama. Kalau versimu terlalu lama, `deploy/install.sh` memberi tahu cara memasang yang baru.

Cuma mau gabung ke room teman? Kebutuhannya lebih sedikit, dan bisa dari Windows. Lihat [cara gabung ke room](rooms.md#join-a-room).

## Langkah pemasangan {#set-it-up}

**1. Ambil repositorinya.**

```shell
git clone https://github.com/Lyraeth/kairos.git
```

**2. Masuk ke foldernya.**

```shell
cd kairos
```

**3. Build dan pasang agent.**

```shell
cargo install --path agent
```

**4. Pilih nama dan mascot kamu.**

```shell
kairos init
```

**5. Build dan jalankan server.**

```shell
deploy/install.sh
```

Perintah ini menanyakan alamat halamanmu. Tekan Enter untuk memakai `http://localhost:8001`.

**6. Jalankan agent.**

```shell
kairos start
```

Mulai sekarang, agent juga jalan sendiri tiap kamu login.

Halamanmu sudah bisa dibuka di <http://localhost:8001>.

## Atur apa yang tampil {#choose-what-it-shows}

Nama aplikasi dan project tetap privat sampai kamu mengizinkannya. Kamu bisa mengubah semua pengaturan lewat browser:

```shell
kairos web
```

Untuk melihat persis apa yang dikirim, jalankan `kairos preview`.

Semua yang ada di tabel ini opsional. Yang tidak kamu pasang tidak akan tampil.

| Yang tampil | Cara memasang |
| --- | --- |
| Claude Code | Jalankan `kairos claude install` ([panduan Claude Code](integrations.md#claude-code)) |
| Codex | Jalankan `kairos codex install`, lalu percayai hook-nya lewat `/hooks` di Codex ([panduan Codex](integrations.md#codex)) |
| Musik | Pasang `playerctl` |
| AFK saat komputer tidak dipakai | Langsung jalan di GNOME |
| Aplikasi yang sedang dibuka, dan mascot di bar atas | Pasang [ekstensi GNOME](integrations.md#gnome), untuk GNOME 50 |
| Project dan bahasa pemrograman | Pasang [ekstensi VS Code](integrations.md#vs-code) |

## Langkah berikutnya {#what-next}

Setelah halamanmu jalan, kamu bisa:

- [membuka halamanmu ke internet](server.md#put-it-on-the-internet)
- [menambahkannya ke HP](server.md#add-it-to-a-phone)
- [memasang badge di README GitHub](server.md#badge)
- [memperbarui Kairos](server.md#update) dengan `kairos update`
