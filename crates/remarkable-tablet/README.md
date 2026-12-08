# remarkable-tablet

Async SSH/SFTP client for the reMarkable tablet: load the document tree, download and upload files, and read device info.

Built on [`russh`](https://crates.io/crates/russh) and [`remarkable-metadata`](https://crates.io/crates/remarkable-metadata). All remote access goes through the `TabletConnection` trait. `SshConnection` implements it for a real device, and the `test-utils` feature adds an in-memory `FakeConnection` for offline tests.

## Usage

```toml
[dependencies]
remarkable-tablet = "0.1"
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
```

```rust,no_run
use std::time::Duration;

use remarkable_metadata::{DocumentTree, Parent};
use remarkable_tablet::{ConnectOptions, SshConnection, load_all_metadata};

const DATA_DIR: &str = "/home/root/.local/share/remarkable/xochitl";

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let opts = ConnectOptions {
        user: "root".into(),
        // Shown under Settings → Help → Copyrights and licenses on the tablet.
        password: Some(std::env::var("REMARKABLE_PASSWORD")?),
        key_file: None,
        timeout: Duration::from_secs(10),
        verbose: false,
    };
    // 10.11.99.1 is the tablet's address over USB.
    let conn = SshConnection::connect("10.11.99.1", 22, &opts).await?;

    let tree = DocumentTree::build(load_all_metadata(&conn, DATA_DIR).await?);
    for entry in tree.child_entries(&Parent::Root) {
        println!("{}", entry.visible_name);
    }
    Ok(())
}
```

For a ready-made command-line tool built on this crate, see [`remarkable-cli`](https://crates.io/crates/remarkable-cli).

## License

MIT OR Apache-2.0.
