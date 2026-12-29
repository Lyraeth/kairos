# Perintah {#commands}

Perintah dan halaman pengaturan bisa memakai bahasa Indonesia. Jalankan `kairos language id` untuk menggantinya.

Menjalankan `kairos init` lagi hanya mengubah nama dan mascot. Server menyimpan keduanya, jadi tetap tampil saat agent offline.

## Sehari-hari {#everyday}

| Perintah | Kegunaan |
| --- | --- |
| `kairos start` | Jalankan agent di latar belakang, sekarang dan tiap login |
| `kairos stop` | Hentikan agent, dan jangan jalankan lagi saat login |
| `kairos run` | Jalankan agent di terminal ini saja |
| `kairos pause` | Tampil offline. Hanya nama dan mascot yang dibagikan |
| `kairos resume` | Mulai berbagi lagi |
| `kairos status` | Cek agent, server, dan semua pengaturan. Kamu juga melihat kenaikan limit 5 jam Claude dalam sejam terakhir, dan perkiraan kapan habisnya. Info limit ini tidak pernah dikirim |
| `kairos status "lagi ngopi" --for 30m` | Pasang pesan status selama 30 menit |
| `kairos status --clear` | Hapus pesan status |
| `kairos preview` | Lihat persis apa yang dikirim. Tambahkan `--room` untuk melihat yang diterima room |
| `kairos web` | Ubah semua pengaturan di halaman yang hanya bisa dibuka dari komputer ini. Tekan Ctrl+C untuk menutupnya |
| `kairos dashboard` | Pantau semua sesi aktif, limit Claude dan Codex, serta grafik pemakaian Claude selama 5 jam di terminal. Tekan ↑ dan ↓ untuk menggulir, `p` untuk menjeda berbagi, atau `q` untuk keluar |
| `kairos update` | Ambil versi terbaru, lalu build dan pasang. Tambahkan `--yes` untuk melewati pertanyaan |

## Halamanmu {#your-page}

| Perintah | Kegunaan |
| --- | --- |
| `kairos name "budi"` | Ganti nama di halamanmu |
| `kairos mascot fox` | Ganti mascot: `cat`, `fox`, `duck`, `owl`, `chicken`, `cow`, `goat`, `deer`, `monkey`, atau `capybara` |
| `kairos seasons on` / `off` | Pakaikan topi ke mascot saat musim liburan, atau tidak. Topinya muncul pada 20 sampai 26 Desember dan 31 Desember sampai 2 Januari |
| `kairos language id` | Ganti bahasa perintah dan halaman pengaturan: `en` (bawaan) atau `id`. Pengunjung memilih bahasanya sendiri di halamanmu |
| `kairos music on` / `off` | Tampilkan atau sembunyikan musik |
| `kairos limits on` / `off` | Tampilkan atau sembunyikan limit 5 jam dan mingguan Claude dan Codex di halamanmu. Awalnya kedua limit tersembunyi |
| `kairos today on` / `off` | Tampilkan atau sembunyikan lama online hari ini. Awalnya tersembunyi, dan hari sebelumnya tidak pernah disimpan |
| `kairos tokens on` / `off` | Tampilkan atau sembunyikan token yang dipakai Claude Code hari ini. Jumlahnya dihitung dari transkrip di komputer ini. Awalnya tersembunyi |
| `kairos viewers on` / `off` | Tampilkan atau sembunyikan jumlah orang yang melihat halamanmu. Tiap tab yang terbuka ikut dihitung. Awalnya tersembunyi, tapi kamu selalu bisa melihatnya di `kairos status` |

## Project dan aplikasi {#projects-and-apps}

| Perintah | Kegunaan |
| --- | --- |
| `kairos project add` / `remove` / `list` | Atur folder project yang namanya boleh tampil. Project lain tampil sebagai privat |
| `kairos project rooms on` / `off` | Tampilkan nama project itu di [room](rooms.md) juga, atau hanya di halamanmu. Awalnya mati |
| `kairos app auto on` / `off` | Tampilkan semua aplikasi yang kamu buka dan kenali editor, atau hanya aplikasi yang kamu izinkan |
| `kairos app hide` / `unhide` | Sembunyikan sebuah aplikasi, atau tampilkan lagi. Sebutkan nama aplikasinya |
| `kairos app add` / `remove` / `list` | Atur aplikasi yang boleh tampil. Tambahkan `--editor` supaya aplikasi itu juga dihitung sebagai ngoding |

## Room {#rooms}

| Perintah | Kegunaan |
| --- | --- |
| `kairos join <server> <code>` | Gabung ke [room](rooms.md) dengan kode undangan |
| `kairos leave <room>` | Keluar dari room |
| `kairos room open` | Dapatkan link untuk membuka room di browser |
| `kairos room list` | Lihat room yang kamu ikuti |

## Claude Code dan Codex {#claude-code-and-codex}

| Perintah | Kegunaan |
| --- | --- |
| `kairos claude install` / `uninstall` | Pasang atau lepas hook Claude Code. Perubahannya ditunjukkan dulu. Tambahkan `--yes` untuk melewati pertanyaan |
| `kairos codex install` / `uninstall` | Pasang atau lepas hook Codex, dengan cara yang sama |
