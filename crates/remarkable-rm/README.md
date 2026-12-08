# remarkable-rm

Parser and PNG renderer for reMarkable `.rm` notebook page files.

Each page of a handwritten notebook on a reMarkable tablet is stored as a binary `.rm` file. This crate decodes the v6 format (firmware 3.x) into layers, strokes (pen, colour, thickness, points) and typed text, and rasterizes a page to PNG.

The reference implementation of the format is [rmscene](https://github.com/ricklupton/rmscene).

## Usage

```toml
[dependencies]
remarkable-rm = "0.1"
```

```rust,no_run
use remarkable_rm::{RenderOptions, parse_page, render_page};

fn main() -> anyhow::Result<()> {
    let bytes = std::fs::read("page.rm")?;
    let page = parse_page(&bytes)?;

    for layer in &page.layers {
        println!("layer {:?}: {} strokes", layer.name, layer.lines.len());
        for line in &layer.lines {
            println!("  {:?} {:?}, {} points", line.tool, line.color, line.points.len());
        }
    }

    let png = render_page(&page, RenderOptions::default())?;
    std::fs::write("page.png", png)?;
    Ok(())
}
```

Enable the `templates` feature to decode page templates (SVG or PNG) into a background with `decode_template` and draw strokes over it with `render_page_with_background`.

To find `.rm` files on a tablet and fetch them over SSH, see [`remarkable-tablet`](https://crates.io/crates/remarkable-tablet). For a ready-made command-line tool, see [`remarkable-cli`](https://crates.io/crates/remarkable-cli).

## License

MIT OR Apache-2.0.
