//! `lantun-pack`: everything a plugin author needs, with no server and no account.
//!
//! Run from the folder that holds `plugins/`. `dist/` and the list are written there too, or into
//! the folder named last, for a list kept in its own repository.
//!
//! ```text
//! cargo run -p lantun-pack -- keygen          make your signing key, once
//! cargo run -p lantun-pack -- new <id>        start a plugin in plugins/<id>
//! cargo run -p lantun-pack -- pack <id> [out]    build, sign and zip into out/dist/
//! cargo run -p lantun-pack -- index [out]        write out/index.json from out/dist/
//! cargo run -p lantun-pack -- all [out]          pack every plugin, then index
//! ```
//!
//! `list.json` holds the list's name.
//!
//! The key is kept outside the repository, in `~/.lantun/publisher.key` (or `$LANTUN_KEY`). Anyone
//! who has it can publish as you: never commit it, and keep a copy somewhere safe.

use std::{
    collections::BTreeMap,
    error::Error,
    io::{Read, Write},
    path::{Path, PathBuf},
    process::Command,
};

use base64::{engine::general_purpose::STANDARD, Engine as _};
use ring::signature::{Ed25519KeyPair, KeyPair};
use sha2::{Digest, Sha256};

type Done = Result<(), Box<dyn Error>>;
type Files = BTreeMap<String, Vec<u8>>;

/// What goes into a package besides `plugin.wasm` and `plugin.sig`.
const KINDS: [&str; 10] = [
    "json", "css", "png", "jpg", "jpeg", "webp", "woff2", "md", "rs", "toml",
];

fn main() -> Done {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("keygen") => keygen(),
        Some("new") => new_plugin(args.get(1).ok_or("new <id>")?),
        Some("pack") => pack(&folder(args.get(1).ok_or("pack <id>")?), &out(args.get(2))),
        Some("index") => index(&out(args.get(1))),
        Some("all") => all(&out(args.get(1))),
        _ => Err(
            "usage: lantun-pack keygen | new <id> | pack <id> [out] | index [out] | all [out]"
                .into(),
        ),
    }
}

fn out(folder: Option<&String>) -> PathBuf {
    folder.map_or_else(|| ".".into(), PathBuf::from)
}

/// A plugin named by its id, or by the path of its folder.
fn folder(name: &str) -> PathBuf {
    let path = PathBuf::from(name);
    if path.join("plugin.json").is_file() {
        path
    } else {
        Path::new("plugins").join(name)
    }
}

fn all(out: &Path) -> Done {
    let mut folders: Vec<PathBuf> = std::fs::read_dir("plugins")?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.join("plugin.json").is_file())
        .collect();
    folders.sort();
    // A version that is no longer the current one leaves the list.
    let _ = std::fs::remove_dir_all(out.join("dist"));
    for dir in folders {
        pack(&dir, out)?;
    }
    index(out)
}

/// A plugin that already works: one command, one switch in its panel, and a test.
fn new_plugin(id: &str) -> Done {
    if id.is_empty()
        || !id
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
    {
        return Err("an id is small letters, digits and -".into());
    }
    let dir = Path::new("plugins").join(id);
    if dir.exists() {
        return Err(format!("{} is already there", dir.display()).into());
    }
    std::fs::create_dir_all(dir.join("src"))?;
    let kind: String = id
        .split('-')
        .flat_map(|w| {
            let mut c = w.chars();
            c.next()
                .map(|first| first.to_ascii_uppercase().to_string() + c.as_str())
        })
        .collect();
    for (name, text) in [
        ("plugin.json", include_str!("../template/plugin.json")),
        ("Cargo.toml", include_str!("../template/Cargo.toml.txt")),
        ("src/lib.rs", include_str!("../template/lib.rs")),
        ("README.md", include_str!("../template/README.md")),
    ] {
        std::fs::write(
            dir.join(name),
            text.replace("__ID__", id).replace("__NAME__", &kind),
        )?;
    }
    println!(
        "{} is ready: cargo test -p {id}, then cargo run -p lantun-pack -- pack {id}",
        dir.display()
    );
    Ok(())
}

fn key_path() -> Result<PathBuf, Box<dyn Error>> {
    if let Some(path) = std::env::var_os("LANTUN_KEY") {
        return Ok(path.into());
    }
    let home = std::env::var_os("USERPROFILE")
        .or_else(|| std::env::var_os("HOME"))
        .ok_or("no home folder")?;
    Ok(Path::new(&home).join(".lantun").join("publisher.key"))
}

fn key() -> Result<Ed25519KeyPair, Box<dyn Error>> {
    let path = key_path()?;
    let text = std::fs::read_to_string(&path)
        .map_err(|_| format!("no key at {}: run keygen", path.display()))?;
    let pkcs8 = STANDARD.decode(text.trim())?;
    Ed25519KeyPair::from_pkcs8(&pkcs8).map_err(|_| "the key file is damaged".into())
}

fn show(key: &Ed25519KeyPair) {
    let public = STANDARD.encode(key.public_key().as_ref());
    let hash = Sha256::digest(public.as_bytes());
    let code: Vec<String> = hash[..8]
        .chunks(2)
        .map(|p| format!("{:02X}{:02X}", p[0], p[1]))
        .collect();
    println!("public key: {public}\npublisher code: {}", code.join("-"));
}

fn keygen() -> Done {
    let path = key_path()?;
    if path.exists() {
        show(&key()?);
        println!("a key is already at {}; it is not replaced", path.display());
        return Ok(());
    }
    let pkcs8 = Ed25519KeyPair::generate_pkcs8(&ring::rand::SystemRandom::new())
        .map_err(|_| "no randomness")?;
    std::fs::create_dir_all(path.parent().ok_or("bad key path")?)?;
    std::fs::write(&path, STANDARD.encode(pkcs8.as_ref()))?;
    show(&key()?);
    println!(
        "kept at {}: back it up, and share it with no one",
        path.display()
    );
    Ok(())
}

/// The files under `dir` that belong in a package, by their path from it.
fn collect(dir: &Path, prefix: &str, into: &mut Files) -> Done {
    for entry in std::fs::read_dir(dir)? {
        let entry = entry?;
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.starts_with('.') || name == "target" {
            continue;
        }
        let path = format!("{prefix}{name}");
        if entry.file_type()?.is_dir() {
            collect(&entry.path(), &format!("{path}/"), into)?;
        } else if name == "LICENSE"
            || name
                .rsplit_once('.')
                .is_some_and(|(_, e)| KINDS.contains(&e))
        {
            into.insert(path, std::fs::read(entry.path())?);
        }
    }
    Ok(())
}

fn framed(files: &Files) -> Sha256 {
    let mut hash = Sha256::new();
    for (name, bytes) in files {
        for part in [name.as_bytes(), bytes] {
            hash.update((part.len() as u64).to_le_bytes());
            hash.update(part);
        }
    }
    hash
}

fn pack(dir: &Path, out: &Path) -> Done {
    let key = key()?;
    let mut files = Files::new();
    collect(dir, "", &mut files)?;
    let manifest: serde_json::Value =
        serde_json::from_slice(files.get("plugin.json").ok_or("no plugin.json")?)?;
    let id = manifest["id"]
        .as_str()
        .ok_or("plugin.json: no id")?
        .to_string();
    let version = manifest["version"]
        .as_str()
        .ok_or("plugin.json: no version")?
        .to_string();

    if dir.join("Cargo.toml").is_file() {
        let built = Command::new("cargo")
            .args([
                "build",
                "--release",
                "--target",
                "wasm32-unknown-unknown",
                "-p",
                &id,
            ])
            .status()?;
        if !built.success() {
            return Err("the plugin did not build".into());
        }
        let module = Path::new("target/wasm32-unknown-unknown/release")
            .join(format!("{}.wasm", id.replace('-', "_")));
        files.insert("plugin.wasm".into(), std::fs::read(module)?);
    }

    let mut signed = b"lantun-plugin-v1\0".to_vec();
    signed.extend_from_slice(&framed(&files).finalize());
    let signature = serde_json::json!({
        "key": STANDARD.encode(key.public_key().as_ref()),
        "sig": STANDARD.encode(key.sign(&signed).as_ref()),
    });
    files.insert("plugin.sig".into(), serde_json::to_vec(&signature)?);

    std::fs::create_dir_all(out.join("dist"))?;
    let file = out.join("dist").join(format!("{id}-{version}.zip"));
    let mut zip = zip::ZipWriter::new(std::fs::File::create(&file)?);
    // A fixed date: the same files make the same zip.
    let options =
        zip::write::SimpleFileOptions::default().last_modified_time(zip::DateTime::default());
    for (name, bytes) in &files {
        zip.start_file(name.as_str(), options)?;
        zip.write_all(bytes)?;
    }
    zip.finish()?;
    println!("{}", file.display());
    Ok(())
}

/// `index.json` (the list the app reads) and `SHA256SUMS`, from the zips in `dist/`.
fn index(out: &Path) -> Done {
    let mut zips: Vec<PathBuf> = std::fs::read_dir(out.join("dist"))?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().is_some_and(|e| e == "zip"))
        .collect();
    zips.sort();
    let (mut plugins, mut sums) = (Vec::new(), String::new());
    for path in zips {
        let bytes = std::fs::read(&path)?;
        let mut zip = zip::ZipArchive::new(std::io::Cursor::new(&bytes))?;
        let mut read = |name: &str| -> Result<serde_json::Value, Box<dyn Error>> {
            let mut text = String::new();
            zip.by_name(name)?.read_to_string(&mut text)?;
            Ok(serde_json::from_str(&text)?)
        };
        let m = read("plugin.json")?;
        let publisher = read("plugin.sig")?["key"].clone();
        let file = format!(
            "dist/{}",
            path.file_name().ok_or("no name")?.to_string_lossy()
        );
        let sha256 = format!("{:x}", Sha256::digest(&bytes));
        sums.push_str(&format!("{sha256}  {file}\n"));
        plugins.push(serde_json::json!({
            "id": m["id"], "name": m["name"], "version": m["version"],
            "description": m["description"], "author": m["author"],
            "permissions": m["permissions"], "hosts": m["hosts"].as_array().cloned().unwrap_or_default(),
            "publisher": publisher,
            "file": file, "sha256": sha256,
        }));
    }
    // Withdrawn hashes are written by hand in revoked.json, and carried along.
    let revoked: serde_json::Value = match std::fs::read(out.join("revoked.json")) {
        Ok(text) => serde_json::from_slice(&text)?,
        Err(_) => serde_json::json!([]),
    };
    let name = std::fs::read(out.join("list.json"))
        .ok()
        .and_then(|t| serde_json::from_slice::<serde_json::Value>(&t).ok())
        .and_then(|v| v["name"].as_str().map(str::to_string))
        .unwrap_or_else(|| "Plugins".into());
    let list =
        serde_json::json!({ "index": 1, "name": name, "plugins": plugins, "revoked": revoked });
    std::fs::write(
        out.join("index.json"),
        serde_json::to_string_pretty(&list)? + "\n",
    )?;
    std::fs::write(out.join("SHA256SUMS"), sums)?;
    println!("index.json and SHA256SUMS written");
    Ok(())
}
