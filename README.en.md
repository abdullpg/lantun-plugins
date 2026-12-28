# Lantun plugins

[Bahasa Indonesia](README.md)

Code for writing [Lantun](https://github.com/abdullpg/lantun) plugins: the SDK, the packing tool,
examples and the sources of the official plugins. Ready-to-install builds live in
[abdullpg/data, folder `@lantun`](https://github.com/abdullpg/data/tree/main/@lantun).

| Folder | Contents |
|---|---|
| `sdk/` | the contract between the app and a plugin: an `Event` in, a `Reply` out |
| `tool/` | `lantun-pack`: makes a key or a new plugin, packs, signs and writes the list |
| `contoh/halo` | start here: one command, one switch, one test |
| `contoh/info-artis` | example of asking a website, opening a link and saving a file |
| `plugins/` | official plugins: [Version filter](plugins/saring-versi), [Copy lyrics](plugins/salin-lirik), [Search the web](plugins/cari-lagu), [Word-by-word lyrics](plugins/lirik-per-kata) |

The plugins' own interface is in Indonesian.

## Built into Lantun

No plugin needed for these:

| Feature | How to use it |
|---|---|
| Word-by-word lyrics | Open the lyrics; order the sources in Settings > Lyrics |
| Mini island | Appears when Lantun is out of focus; size and position in Settings > Island. Left alone for 10 seconds it tucks into a thin line |
| Sound effects | The **Audio** page: equalizer, bass, reverb, compressor and more |
| Wallpaper mode | Settings > Theater & wallpaper. On the desktop itself (early: Windows, macOS, Linux X11), through Wallpaper Engine or Lively, or in a browser |

**On Linux with Wayland** the wallpaper can't be put on the desktop yet. Switch wallpaper mode on,
copy the address, open it in a browser on the same computer and press F11.

A ready wallpaper pack (with no key in it) is in
[abdullpg/data, folder `wallpaper`](https://github.com/abdullpg/data/tree/main/wallpaper).
The wallpaper address holds your private key: don't share or upload it.

## Writing a plugin

You need [Rust](https://rustup.rs) and, once, `rustup target add wasm32-unknown-unknown`.

```sh
cargo run -p lantun-pack -- keygen            # your signing key, once
cargo run -p lantun-pack -- new my-plugin     # a skeleton that already works
cargo test -p my-plugin
cargo run -p lantun-pack -- pack my-plugin    # writes dist/my-plugin-0.1.0.zip
```

Install the `.zip` in Lantun from **Ctrl+K → Plugin → Install from .zip**.

The key is kept in `~/.lantun/publisher.key`, outside the repository. Never commit it, and keep a
backup. Without it you cannot publish updates, and whoever holds it can publish as you.

## How it works

A plugin's code is a WebAssembly module with no imports. It cannot touch anything by itself: it gets
one event, answers, and is thrown away. What must be remembered goes in `Reply::state` (8 KB at
most). The app carries out the answer only as far as the permissions in `plugin.json` allow.

| Permission | Allows | When |
|---|---|---|
| `toast` | a message on screen, under the plugin's name | any time |
| `skip` | skipping a song, 5 in a row at most | any time |
| `copy` | writing to the clipboard | only on a press |
| `player` | pause, play, previous | only on a press |
| `audio` | setting sound effects; the safety limiter stays on | only on a press |
| `lyrics` | reading the lyrics shown and adding a line under each | when lyrics are shown |
| `style` | CSS, pictures, fonts, theme variables | while enabled |
| `panel` | its own controls in Settings | when opened |
| `network` | HTTPS to the sites in `hosts` | any time, logged |
| `files` | reading a text file you choose, saving where you choose | only on a press |
| `links` | opening an `https` page after you agree | only on a press |

`network`, `files` and `links` reach outside the app, so Lantun asks for them in three steps and
keeps a log of their use. A plugin can never run a program, use JavaScript or HTML, read your
account, or open a file you did not pick.

CSS may only point at files inside the plugin (`url("assets/x.png")`). `@import`, web addresses and
`image-set()` are refused.

## Your own list

A list needs no server, only a public GitHub folder with `index.json` and `dist/`.

1. Make a folder in your public repository with a `list.json` containing `{ "name": "Your list" }`.
2. `cargo run -p lantun-pack -- all ../your-data-repo/folder`
3. Commit and push `dist/`, `index.json`, `SHA256SUMS`.
4. In Lantun: **Plugin → Sources**, paste the folder's address.

To update, raise `version` and pack again. Lantun never updates a plugin by itself: the user reads
the permissions again, and only an update signed with the same key is accepted. To withdraw a bad
version, write its content hash into `revoked.json` (`["<hash>"]`) in the list folder, then run
`index` again.

## Contributing

Send a pull request here. An official plugin is accepted if it does something Lantun does not already
do, asks for as few permissions as it can, has a test, and can be read in one sitting.

Security issues: see [SECURITY.md](SECURITY.md). MIT licensed.
