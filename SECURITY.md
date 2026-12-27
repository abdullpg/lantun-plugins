# Keamanan

## Yang dijaga aplikasi

| Ancaman | Penjagaan |
|---|---|
| Kode plugin menyentuh sistem | WebAssembly tanpa impor; batas kerja (fuel) dan memori |
| Skrip di jendela aplikasi | tidak ada JavaScript/HTML; hanya berkas jenis tertentu yang diterima |
| Zip jahat (path traversal, symlink, bom, nama perangkat Windows) | ditolak sebelum apa pun ditulis |
| Program yang menyamar | isi berkas harus cocok dengan namanya |
| CSS yang mengirim data | dibaca per token; hanya berkas milik plugin yang boleh dirujuk |
| Plugin diganti orang lain | wajib bertanda tangan Ed25519; pembaruan hanya dari kunci yang sama |
| Berkas diubah setelah disetujui | hash seluruh isi diperiksa tiap kali dijalankan |
| Unduhan diganti | hash SHA-256 dari daftar; zip harus cocok dengan izin yang tertulis di daftar |
| Akses ke jaringan lokal | hanya HTTPS ke nama yang disebut; alamat privat diblokir |
| Persetujuan dipalsukan oleh tema | CSS plugin dicabut saat dialog persetujuan; konfirmasi tautan memakai dialog sistem |

## Yang tidak bisa dijaga

- Tanda tangan membuktikan **siapa** pembuatnya, bukan bahwa niatnya baik.
- Plugin yang kamu beri `network` bisa mengirim apa yang dilihatnya ke situs yang disebut.
- Pemindai isi membantu membaca; ia bisa melewatkan sesuatu. Ini bukan antivirus.
- Kode sumber yang ikut dikemas tidak diverifikasi sama dengan modul yang berjalan.
- Celah di mesin WebAssembly, WebView2, atau Lantun sendiri tetap mungkin ada.

Kalau tampilan plugin membuat aplikasi susah dipakai: **Ctrl+Alt+Shift+P** mematikan semua plugin.

## Melapor

Temukan celah? Buka *security advisory* di repo ini, jangan issue publik.

## English

The app keeps plugin code away from the system (WebAssembly with no imports, limits on work and
memory), accepts no scripts or HTML, checks every archive before writing it, requires an Ed25519
signature, re-checks the content hash on every run, and only lets a plugin reach the hosts it names.

What it cannot do: a signature proves who made a plugin, not that they mean well. A plugin you grant
`network` can send what it sees to those hosts. The content scanner helps you read, it is not an
antivirus. If a plugin's styling makes the app hard to use, **Ctrl+Alt+Shift+P** turns them all off.

Found a hole? Open a security advisory on this repository, not a public issue.
