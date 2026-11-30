//! Every page of the docs site as a doc module. Run with `cargo test --doc`.
#![allow(rustdoc::broken_intra_doc_links, rustdoc::bare_urls, rustdoc::invalid_html_tags)]
include!(concat!(env!("OUT_DIR"), "/pages.rs"));
