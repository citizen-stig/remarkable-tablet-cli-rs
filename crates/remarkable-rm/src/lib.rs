//! Parser and renderer for reMarkable `.rm` notebook page files.
//!
//! Notebook pages on the tablet are stored as a per-page binary format.
//! This crate decodes version 6 (firmware 3.x) into layers, strokes and
//! typed text and rasterizes a page to PNG. Older versions are rejected with
//! [`ParseError::UnsupportedVersion`].
//!
//! The reference implementation of the format is
//! [rmscene](https://github.com/ricklupton/rmscene). `spec §N` references in
//! the source point to the maintainer's unpublished format notes.

pub mod blocks;
pub mod crdt;
pub mod document;
pub mod error;
pub mod primitives;
pub mod render;
pub mod scene;
pub mod tag;
#[cfg(feature = "templates")]
pub mod templates;

pub use blocks::{BlockHeader, BlockType};
pub use crdt::{CrdtId, LwwValue};
pub use document::{Layer, Page, parse_page};
pub use error::ParseError;
pub use render::{
    BackgroundImage, DEFAULT_HEIGHT, DEFAULT_WIDTH, RenderError, RenderOptions, render_page,
    render_page_with_background,
};
pub use scene::line::{Line, Pen, PenColor, Point};
#[cfg(feature = "templates")]
pub use templates::{TemplateError, decode_template};

mod render_text;
