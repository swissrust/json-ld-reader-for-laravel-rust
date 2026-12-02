//! Reads the [JSON-LD](https://json-ld.org) structured data of a web page.
//!
//! Pages tell search engines what they are about in `<script type="application/ld+json">`
//! blocks: a shop its products and prices, a newspaper its articles and authors, a venue its
//! events. This crate reads those blocks, so your application can use what the page says
//! instead of guessing it from the markup.
//!
//! ```
//! let page = json_ld_reader::read(r#"
//!     <script type="application/ld+json">
//!     {
//!         "@context": "https://schema.org",
//!         "@type": "Product",
//!         "name": "Sourdough starter",
//!         "offers": { "@type": "Offer", "price": "12.50", "priceCurrency": "CHF" }
//!     }
//!     </script>
//! "#);
//!
//! let product = page.first("Product").expect("the page describes a product");
//!
//! assert_eq!(product.text("name").as_deref(), Some("Sourdough starter"));
//! assert_eq!(product.number("offers.price"), Some(12.5));
//! assert_eq!(product.text("offers.priceCurrency").as_deref(), Some("CHF"));
//! ```
//!
//! Real pages are untidy, and the reader is made for them:
//!
//! - Things inside of an `@graph`, or in a list at the top, are found like any other.
//! - A thing that only points at another one by its `@id` is followed there.
//! - A value that is sometimes one and sometimes a list reads the same both ways.
//! - A price that is a number on one page and text on the next is a number on both.
//! - A block that isn't valid JSON doesn't stop the others. It is named in
//!   [`Document::errors`].
//!
//! The crate works in any Rust program. It is part of the packages for
//! [Laravel for Rust](https://github.com/laravel/rust-framework), where it reads pages that the
//! framework's HTTP client fetched.

#![warn(missing_docs)]

mod document;
mod html;
mod thing;

pub use document::{Document, parse, read};
pub use thing::Thing;
