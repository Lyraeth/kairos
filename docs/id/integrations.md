# Claude Code, Codex, dan ekstensi {#integrations}

Jalankan perintah untuk ekstensi GNOME dan VS Code dari folder repositori kairos.

## Claude Code {#claude-code}

Untuk menampilkan aktivitas Claude Code, jalankan:

```shell
kairos claude install
```

Perintah ini menunjukkan apa yang akan ditambahkan ke `~/.claude/settings.json`, lalu minta izin dulu. Cadangan file lama disimpan di folder yang sama. Hook dan pengaturanmu yang lain tidak berubah.

Hook-nya hanya menyimpan folder, status, dan waktu sesi di komputer ini. Prompt dan nama file tidak pernah disimpan. Untuk melepasnya, jalankan `kairos claude uninstall`. Yang dihapus hanya yang tadi ditambahkan.

### Limit Claude {#claude-limits}

Kairos juga mencatat limit 5 jam dan mingguan Claude lewat status line. Yang disimpan hanya:

- persentasenya
- waktu reset-nya
- kapan limit 5 jam naik

Catatan kenaikan itu tetap di komputer ini, dan diganti saat jendela 5 jam berikutnya mulai. Kenaikan sejak prompt terakhir dihitung untuk seluruh akunmu. Jadi, sesi lain dan claude.ai ikut terhitung.

Kalau kamu sudah punya status line, Kairos tidak mengubahnya. Tambahkan ini sendiri di awal `command`-nya:

```shell
input=$(cat); printf '%s' "$input" | kairos limits record; # lanjutan status line kamu
```

## Codex {#codex}

Untuk menampilkan aktivitas Codex, jalankan:

```shell
kairos codex install
```

Perintah ini menambahkan hook ke `~/.codex/hooks.json`, juga dengan izin dan cadangan. Untuk melepasnya, jalankan `kairos codex uninstall`.

Codex melewati hook baru sampai kamu mempercayainya. Buka Codex, jalankan `/hooks`, lalu percayai hook dari kairos. Ulangi kalau Codex bertanya lagi setelah hook-nya berubah.

Halamanmu dan room menampilkan satu baris untuk setiap sesi aktif, termasuk beberapa sesi dari AI yang sama. Sesi yang sedang bekerja muncul paling atas dengan latar biru. Kuning berarti AI minta izin. Abu-abu berarti sesi sedang jeda setelah AI selesai menjawab atau berhenti. Kalau AI bertanya lewat chat, statusnya juga jeda karena kairos tidak membaca isi pesan.

Durasi di tiap baris menunjukkan berapa lama sesi berada dalam status itu. Sesi hilang saat berakhir. Kalau tidak ada kabar dari AI, kairos menyembunyikan sesi setelah 15 menit untuk status kerja atau 10 menit untuk status lain.

### Limit Codex {#codex-limits}

Kairos membaca data pemakaian 5 jam dan mingguan terbaru dari catatan sesi di `$CODEX_HOME/sessions` (biasanya `~/.codex/sessions`). Semua sesi Codex memakai satu kelompok limit. Setelah reset, limit baru muncul lagi saat Codex melaporkan pemakaian. Grafik dan jumlah token tetap khusus Claude.

Dashboard terminal menampilkan limit yang tersedia meski kamu tidak membagikannya. Kalau kamu sudah mengaktifkan `kairos limits on` sebelum pembaruan ini, persentase dan waktu reset Claude dan Codex akan tampil di halamanmu. Room tidak menerima data ini. Warna batang berubah dari hijau ke kuning saat pemakaian mencapai 70%, lalu merah saat mencapai 90%.

## GNOME {#gnome}

Ekstensi GNOME memberi tahu kairos aplikasi apa yang sedang kamu buka. Mascot kamu juga muncul di bar atas. Klik mascotnya untuk:

- melihat isi halamanmu dan jumlah orang yang melihatnya
- membuka halamanmu
- menjeda berbagi

**1. Kemas ekstensinya.**

```shell
gnome-extensions pack gnome-extension --extra-source=panel.js --out-dir /tmp --force
```

**2. Pasang ekstensinya.**

```shell
gnome-extensions install --force /tmp/kairos@lyraeth.shell-extension.zip
```

**3. Logout, login lagi, lalu aktifkan ekstensinya.**

```shell
gnome-extensions enable kairos@lyraeth
```

`kairos update` tidak memperbarui ekstensi ini. Kalau pembaruan mengubah ekstensinya, ulangi langkah 1 dan 2.

## VS Code {#vs-code}

Ekstensi VS Code menampilkan project dan bahasa pemrograman yang sedang kamu buka. Nama file tidak pernah dikirim.

**1. Kemas ekstensinya.**

```shell
(cd vscode-extension && npx @vscode/vsce package --out /tmp/kairos.vsix)
```

**2. Pasang ekstensinya.**

```shell
code --install-extension /tmp/kairos.vsix
```
