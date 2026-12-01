//! OpenSEO core: fetches a web page and produces an SEO report.
//!
//! This crate is UI-agnostic. The CLI (`openseo-cli`) and the desktop app both
//! consume it. See `PLAN.md` at the repository root for the roadmap.
//!
//! Entry points:
//! - [`review`]: normalize a URL, fetch it, analyze it.
//! - [`analyze`]: analyze HTML you already have (no network).
//! - [`render`]: analyze a page a browser rendered, and compare it with the raw HTML.
//! - [`crawl::crawl`]: robots.txt and sitemap checks for a page (extra requests).
//! - [`export`]: the report as a Markdown or standalone HTML document.

pub mod crawl;
pub mod export;
pub mod fetch;
pub mod head;
pub mod html;
pub mod keywords;
pub mod pagespeed;
pub mod render;
pub mod review;
pub mod robots;
pub mod rules;
pub mod source;
mod text;
pub mod url;

pub use fetch::{FetchOptions, UserAgent};
pub use review::{Analysis, Review, ReviewResult, analyze, analyze_with_text, review};

/// The crate version, shown in the CLI and app.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
