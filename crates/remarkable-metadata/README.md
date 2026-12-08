# remarkable-metadata

Parse reMarkable tablet `.metadata` / `.content` JSON files and build the folder tree you see on the device.

The tablet stores every document and folder as flat `<uuid>.metadata` + `<uuid>.content` files. This crate turns them into typed entries, links them into a tree, and resolves human-readable paths like `/Work/Meeting Notes` back to entries. It does no I/O: you pass it bytes, it returns data.

## Usage

```toml
[dependencies]
remarkable-metadata = "0.1"
```

```rust,no_run
use remarkable_metadata::{
    DocumentEntry, DocumentTree, Parent, Resolved, extract_uuid, parse_content, parse_metadata,
    resolve_path,
};

fn main() -> anyhow::Result<()> {
    // A local copy of /home/root/.local/share/remarkable/xochitl
    let dir = std::path::Path::new("xochitl");
    let mut entries = Vec::new();
    for file in std::fs::read_dir(dir)? {
        let name = file?.file_name().to_string_lossy().into_owned();
        let Some(uuid) = extract_uuid(&name) else { continue };
        let raw = parse_metadata(&std::fs::read(dir.join(&name))?)?;
        let content = std::fs::read(dir.join(format!("{uuid}.content")))
            .ok()
            .map(|bytes| parse_content(&bytes))
            .transpose()?;
        entries.push(DocumentEntry::from_raw(uuid, raw, content)?);
    }

    let tree = DocumentTree::build(entries);
    for entry in tree.child_entries(&Parent::Root) {
        println!("{}", entry.visible_name);
    }

    if let Resolved::Entry(entry) = resolve_path(&tree, "/Work/Meeting Notes")? {
        println!("{} -> {}", entry.visible_name, entry.uuid);
    }
    Ok(())
}
```

Enable the `clap` feature to use `SortField` and `EntryKindFilter` directly as `clap` value enums.

To load these files straight from a tablet over SSH, see [`remarkable-tablet`](https://crates.io/crates/remarkable-tablet).

## License

MIT OR Apache-2.0.
