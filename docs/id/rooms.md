# Room {#rooms}

Room menampilkan aktivitas beberapa orang di satu halaman. Hanya anggotanya yang bisa membuka halaman itu.

## Buat room {#host-a-room}

Server Kairos mana pun bisa punya room, di samping halaman pemiliknya.

Server yang khusus untuk room tidak butuh agent. Siapkan servernya dulu:

- Clone repositori di server itu, lalu jalankan `deploy/install.sh`.
- [Buka servernya ke internet](server.md#put-it-on-the-internet).
- Jalankan `loginctl enable-linger` supaya server tetap jalan setelah kamu logout.

Setelah itu, buat room di server:

**1. Masuk ke folder server.**

```shell
cd ~/.local/share/kairos-server
```

**2. Buat room-nya.**

```shell
./kairos-server rooms:create "Kantor"
```

Server menampilkan perintah berisi kode undangan. Bagikan perintah itu ke orang yang mau kamu ajak.

## Gabung ke room {#join-a-room}

Tiap orang gabung dari komputernya sendiri. Kamu tidak butuh halaman atau server, cukup agent. Kalau belum punya, ikuti panduan [Linux](#linux) atau [Windows](#windows).

**1. Gabung dengan perintah yang kamu terima.**

```shell
kairos join https://rooms.example.com kantor-k7f3m9q2xw4t
```

Saat pertama kali, perintah ini menanyakan nama dan mascot kamu. Agent yang sedang jalan mulai mengirim dalam hitungan detik.

**2. Buka room-nya.**

```shell
kairos room open
```

Kamu akan mendapat link untuk masuk. Link itu berlaku sekali, untuk satu browser, selama 2 menit. Kalau mau masuk dari browser atau profil lain, jalankan perintahnya lagi.

Browsermu mengingat room yang pernah dibuka dan menampilkan daftarnya di `/rooms`. Di server khusus room, daftar itu jadi halaman depan.

### Yang dilihat anggota lain {#what-members-see}

Anggota melihat isi halamanmu, kecuali limit dan token Claude serta lama online kamu. Nama project juga tetap privat. Server menyimpan nama dan mascot anggota, tapi tidak pernah menyimpan aktivitasnya.

| Perintah | Kegunaan |
| --- | --- |
| `kairos preview --room` | Lihat persis apa yang diterima room |
| `kairos project rooms on` | Tampilkan nama project yang sudah kamu izinkan |
| `kairos pause` | Sembunyikan aktivitasmu, termasuk di room |
| `kairos leave kantor` | Keluar dari room |

## Kelola room {#manage-rooms}

Jalankan perintah ini di server, dari folder yang sama. Awali dengan `./kairos-server`, misalnya `./kairos-server rooms:list`.

| Perintah | Kegunaan |
| --- | --- |
| `rooms:list` | Lihat semua room |
| `rooms:members kantor` | Lihat anggota sebuah room |
| `rooms:invite kantor` | Ganti kode undangan. Anggota yang sudah masuk tetap ada |
| `rooms:screen kantor` | Buat link untuk menampilkan room di TV atau layar bersama. Link lama tidak berlaku lagi. Tambahkan `--off` untuk menghapusnya saja |
| `rooms:remove kantor <id>` | Keluarkan anggota. Ganti juga kode undangannya kalau orang itu masih tahu kodenya |
| `rooms:delete kantor` | Hapus room |

## Linux {#linux}

Tanpa halaman sendiri, kamu cukup memasang agent. Kamu butuh Rust 1.99 atau lebih baru.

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

**4. Gabung dengan perintah yang kamu terima.**

```shell
kairos join https://rooms.example.com kantor-k7f3m9q2xw4t
```

**5. Jalankan agent.**

```shell
kairos start
```

Mulai sekarang, agent juga jalan sendiri tiap kamu login.

**6. Buka room di browser.**

```shell
kairos room open
```

## Windows {#windows}

Agent juga jalan di Windows 10 dan 11, tanpa server. Jalankan semua perintah ini di PowerShell. Kamu tidak perlu akses administrator.

**1. Pasang agent.**

```powershell
irm https://github.com/Lyraeth/kairos/releases/latest/download/install.ps1 | iex
```

**2. Gabung dengan perintah yang kamu terima.**

```powershell
kairos join https://rooms.example.com kantor-k7f3m9q2xw4t
```

**3. Jalankan agent.**

Agent butuh room sebagai tujuan, jadi gabung dulu sebelum langkah ini.

```powershell
kairos start
```

Agent jalan tanpa jendela, sekarang dan tiap kamu login. Untuk menghentikannya, jalankan `kairos stop`.

**4. Buka room di browser.**

```powershell
kairos room open
```

Kamu tidak butuh ekstensi. Agent membaca langsung dari Windows: aplikasi yang sedang dibuka, berapa lama komputer tidak dipakai, dan musik yang diputar.

Nama aplikasi tetap privat sampai kamu mengizinkannya. Untuk menampilkan semuanya, jalankan `kairos app auto on`. Untuk memasang rilis terbaru, jalankan `kairos update`.

### Hapus dari Windows {#remove-from-windows}

**1. Keluar dari tiap room.**

```powershell
kairos leave kantor
```

**2. Hentikan agent.**

```powershell
kairos stop
```

**3. Hapus folder `%LOCALAPPDATA%\Programs\Kairos` dan `%APPDATA%\kairos`.**
