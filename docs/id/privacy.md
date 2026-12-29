# Privasi {#privacy}

Halamanmu bisa dilihat siapa saja yang punya alamatnya. Karena itu, Kairos hanya berbagi sedikit sampai kamu mengizinkan lebih.

Jalankan `kairos preview` kapan saja untuk melihat persis apa yang dikirim. Untuk melihat yang diterima room, jalankan `kairos preview --room`.

## Tidak pernah dikirim {#never-sent}

Data ini tetap di komputermu:

- nama file, judul jendela, dan prompt
- nama project dan aplikasi yang belum kamu izinkan
- perkiraan kapan limit Claude kamu habis, yang hanya tampil di `kairos status` dan `kairos dashboard`

## Tersembunyi sampai kamu izinkan {#hidden-until-you-allow-it}

| Data | Cara menampilkan |
| --- | --- |
| Nama project | `kairos project add` |
| Nama aplikasi | `kairos app add`, atau `kairos app auto on` untuk semuanya |
| Limit Claude dan Codex | `kairos limits on` |
| Token yang dipakai hari ini | `kairos tokens on` |
| Lama online hari ini | `kairos today on` |
| Jumlah orang yang melihat halamanmu | `kairos viewers on` |
| Nama project di room | `kairos project rooms on` |

Untuk menyembunyikan satu aplikasi saja, pakai `kairos app hide`. Untuk menyembunyikan musik, pakai `kairos music off`.

## Yang disimpan {#what-is-kept}

Server hanya menyimpan status saat ini, tanpa riwayat. Server itu jalan di komputermu sendiri.

Nama dan mascot kamu juga disimpan, supaya tetap tampil saat agent offline. Server yang punya [room](rooms.md) menyimpan nama dan mascot anggotanya, tapi tidak pernah menyimpan aktivitasnya.

## Berhenti berbagi sementara {#disappear-for-a-while}

```shell
kairos pause
```

Kamu akan tampil offline, termasuk di room. Hanya nama dan mascot kamu yang tetap terlihat. Kalau sudah siap berbagi lagi, jalankan `kairos resume`.
