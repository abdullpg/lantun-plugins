# Plugin Lantun

[English](README.en.md)

Kode untuk membuat plugin [Lantun](https://github.com/abdullpg/lantun): SDK, alat kemas, contoh, dan
sumber plugin resmi. Plugin yang sudah jadi dan tinggal dipasang ada di
[abdullpg/data, folder `@lantun`](https://github.com/abdullpg/data/tree/main/@lantun).

| Folder | Isinya |
|---|---|
| `sdk/` | kontrak antara aplikasi dan plugin: `Event` yang masuk, `Reply` yang keluar |
| `tool/` | `lantun-pack`: bikin kunci, kerangka plugin, kemas, tanda tangan, tulis daftar |
| `contoh/halo` | mulai dari sini: satu perintah, satu tombol, satu tes |
| `contoh/info-artis` | contoh bertanya ke internet, membuka tautan, dan menyimpan berkas |
| `plugins/` | plugin resmi: [Saring Versi](plugins/saring-versi), [Salin Lirik](plugins/salin-lirik), [Cari di Web](plugins/cari-lagu), [Lirik Per Kata](plugins/lirik-per-kata) |

## Yang sudah bawaan Lantun

Tidak perlu plugin untuk ini:

| Fitur | Cara memakai |
|---|---|
| Lirik per kata | Buka lirik; urutan sumbernya diatur di Settings > Lirik (Limusic, Unison, LyricsPlus, Kugou, dan lainnya) |
| Mini island | Muncul saat Lantun tidak fokus; ukuran dan posisinya di Settings > Island. Didiamkan 10 detik, menyusut jadi garis tipis |
| Efek suara | Halaman **Audio**: equalizer, bass, reverb, kompresor, dan lainnya |
| Mode wallpaper | Settings > Theater & wallpaper. Bisa langsung di desktop (versi awal: Windows, macOS, Linux X11), lewat Wallpaper Engine atau Lively, atau dibuka di browser |

**Di Linux Wayland** wallpaper belum bisa ditempel langsung. Nyalakan mode wallpaper, salin
alamatnya, lalu buka di browser pada komputer yang sama dan tekan F11.

Paket wallpaper siap pasang (tanpa kunci) ada di
[abdullpg/data, folder `wallpaper`](https://github.com/abdullpg/data/tree/main/wallpaper).
Alamat wallpaper berisi kunci pribadimu: jangan dibagikan atau diunggah.

## Membuat plugin

Butuh [Rust](https://rustup.rs), lalu sekali saja `rustup target add wasm32-unknown-unknown`.

```sh
cargo run -p lantun-pack -- keygen              # kunci tanda tanganmu, sekali saja
cargo run -p lantun-pack -- new nama-plugin     # kerangka yang langsung jalan
cargo test -p nama-plugin
cargo run -p lantun-pack -- pack nama-plugin    # hasilnya dist/nama-plugin-0.1.0.zip
```

Pasang `.zip`-nya di Lantun lewat **Ctrl+K → Plugin → Pasang dari .zip**.

Kunci disimpan di `~/.lantun/publisher.key`, di luar repo. Jangan pernah di-commit, dan simpan
cadangannya. Tanpa kunci itu kamu tidak bisa menerbitkan pembaruan, dan siapa pun yang memegangnya
bisa menerbitkan atas namamu.

## Cara kerjanya

Kode plugin adalah modul WebAssembly tanpa impor. Ia tidak bisa menyentuh apa pun sendiri: ia
menerima satu kejadian, menjawab, lalu dibuang. Yang harus diingat ditaruh di `Reply::state`
(paling banyak 8 KB). Aplikasi menjalankan jawabannya hanya untuk izin yang tertulis di
`plugin.json`.

| Izin | Boleh | Kapan |
|---|---|---|
| `toast` | menampilkan pesan, dengan nama plugin di depannya | kapan saja |
| `skip` | melewati lagu, paling banyak 5 berturut-turut | kapan saja |
| `copy` | menulis ke papan klip | hanya saat ditekan |
| `player` | jeda, putar, lagu sebelumnya | hanya saat ditekan |
| `audio` | mengatur efek suara; limiter pengaman tetap menyala | hanya saat ditekan |
| `lyrics` | membaca lirik yang tampil dan menambah baris di bawahnya | saat lirik tampil |
| `style` | CSS, gambar, font, variabel tema | selama aktif |
| `panel` | kontrol sendiri di Settings | saat dibuka |
| `network` | HTTPS ke situs di `hosts` | kapan saja, tercatat |
| `files` | membaca teks yang dipilih pengguna, menyimpan di tempat yang dipilihnya | hanya saat ditekan |
| `links` | membuka halaman `https` setelah pengguna setuju | hanya saat ditekan |

`network`, `files`, dan `links` menjangkau luar aplikasi, jadi Lantun memintanya disetujui tiga
langkah dan mencatat pemakaiannya. Plugin tidak akan pernah bisa menjalankan program, memakai
JavaScript atau HTML, membaca akunmu, atau membuka berkas yang tidak kamu pilih.

CSS hanya boleh menunjuk berkas di dalam plugin (`url("assets/x.png")`). `@import`, alamat internet,
dan `image-set()` ditolak.

## Daftar plugin sendiri

Daftar tidak butuh server, cukup satu folder publik di GitHub berisi `index.json` dan `dist/`.

1. Buat folder di repo publikmu, isi `list.json` dengan `{ "name": "Nama daftarmu" }`.
2. `cargo run -p lantun-pack -- all ../repo-datamu/folder`
3. Commit dan push `dist/`, `index.json`, `SHA256SUMS`.
4. Di Lantun: **Plugin → Sumber**, tempel alamat foldernya.

Untuk pembaruan, naikkan `version` lalu kemas lagi. Lantun tidak memperbarui sendiri: pengguna
membaca izinnya lagi, dan hanya menerima pembaruan dari kunci yang sama. Untuk menarik versi
bermasalah, tulis hash isinya di `revoked.json` (`["<hash>"]`) di folder daftar, lalu
`index` lagi.

## Ikut menyumbang

Kirim PR ke repo ini. Plugin resmi diterima kalau mengerjakan sesuatu yang belum ada di Lantun,
meminta izin sesedikit mungkin, punya tes, dan kodenya bisa dibaca sekali duduk.

Celah keamanan: lihat [SECURITY.md](SECURITY.md). Lisensi MIT.
