# JSON-LD Reader for Laravel Rust

[![crates.io](https://img.shields.io/crates/v/json-ld-reader-for-laravel-rust.svg)](https://crates.io/crates/json-ld-reader-for-laravel-rust)
[![docs.rs](https://img.shields.io/docsrs/json-ld-reader-for-laravel-rust)](https://docs.rs/json-ld-reader-for-laravel-rust)
[![tests](https://github.com/swissrust/json-ld-reader-for-laravel-rust/actions/workflows/tests.yml/badge.svg)](https://github.com/swissrust/json-ld-reader-for-laravel-rust/actions/workflows/tests.yml)
[![license](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE.md)

Reads the [JSON-LD](https://json-ld.org) structured data of a web page.

Pages tell search engines what they are about in `<script type="application/ld+json">` blocks: a shop its products and prices, a newspaper its articles and authors, a venue its events. Read those blocks, and your application uses what the page says instead of guessing it from the markup, which breaks with every redesign.

```rust
let page = json_ld_reader::read(&html);

if let Some(product) = page.first("Product") {
    product.text("name");                 // Some("Sauerteigbrot")
    product.number("offers.price");       // Some(7.5)
    product.text("offers.priceCurrency"); // Some("CHF")
    product.text("brand");                // Some("Muster")
    product.texts("image");               // every image's address
}
```

To write structured data for your own pages, see [JSON-LD for Laravel Rust](https://github.com/swissrust/json-ld-for-laravel-rust).

## Installation

```shell
cargo add json-ld-reader-for-laravel-rust
```

There is nothing to register and nothing to configure. The crate's only dependency is `serde_json`, and it works in any Rust program.

## Usage

### Reading a page

Fetch the page with the framework's HTTP client, and read it:

```rust
use laravel::http::client;

let html = client::get("https://shop.example/brot").ensure_successful().await?;
let page = json_ld_reader::read(&html.text());
```

`read` never fails. A page without structured data gives an empty document, and a block that isn't valid JSON is named in `page.errors` without stopping the others.

> [!WARNING]
> When the address comes from a person, fetching it is dangerous: the request comes from inside your network. Check where it leads first. [Open Graph for Laravel Rust](https://github.com/swissrust/open-graph-for-laravel-rust) explains the problem.

### Finding things

```rust
page.first("Product");                           // the first product, if there is one
page.of_type("Offer");                           // every offer
page.first_of(&["Article", "NewsArticle", "BlogPosting"]);
page.things;                                     // everything, in the page's order
```

Types match however the page wrote them: `Product`, `product`, `schema:Product`, and `https://schema.org/Product` are the same.

### Reading properties

Properties are read by their path, with a dot between the steps:

| Method | Returns | Example |
| --- | --- | --- |
| `text(path)` | `Option<String>` | `article.text("author.name")` |
| `texts(path)` | `Vec<String>` | `organization.texts("sameAs")` |
| `number(path)` | `Option<f64>` | `product.number("aggregateRating.ratingValue")` |
| `thing(path)` | `Option<Thing>` | `event.thing("location")` |
| `things(path)` | `Vec<Thing>` | `product.things("offers")` |
| `has(path)` | `bool` | `product.has("offers.availability")` |
| `types()`, `is(kind)`, `id()` | | `thing.is("Bakery")` |
| `as_value()` | `&serde_json::Value` | the thing as the page wrote it |

```rust
for offer in product.things("offers") {
    let price = offer.number("price");
    let in_stock = offer.text("availability").is_some_and(|state| state.ends_with("InStock"));
}
```

## Made for real pages

The same data is written in many ways. The reader evens them out:

- **Graphs and lists.** Things inside of an `@graph`, or in a list at the top of a block, are found like any other.
- **References.** SEO plugins write a graph whose things point at each other: `"publisher": { "@id": "#organization" }`. A path walks through the reference, so `web_page.text("isPartOf.publisher.name")` works.
- **One or many.** `"image"` is one address on one page and a list on the next. `text` reads the first, `texts` reads all, on both.
- **Numbers as text.** `"price": 7.5`, `"7.50"`, `"7,50"`, and `"1'299.00"` are all numbers for `number`.
- **Things as text.** `text("brand")` gives the brand's name whether the page wrote `"Muster"` or `{ "@type": "Brand", "name": "Muster" }`.
- **Old wrappers.** JSON inside of an HTML comment or a CDATA section is read.

## What it doesn't do

- **It isn't a JSON-LD processor.** It doesn't expand contexts or compact IRIs as the JSON-LD specification describes. It reads schema.org data the way pages write it, which is what link previews, price comparisons, and importers need.
- **It reads JSON-LD only**, not Microdata or RDFa, the two older ways to mark up a page.
- **It doesn't check the data.** A page may say anything about itself. Treat what you read as a stranger's input.

## AI agents

The repository ships an [agent skill](skills/json-ld-reader/SKILL.md) that tells coding agents how to use this package. Copy `skills/json-ld-reader` into your application's `.agents/skills/` directory.

The package has no service provider and no tools of its own: it is a plain library, and an agent that writes code with it needs nothing else.

## License

JSON-LD Reader for Laravel Rust is open-source software licensed under the [MIT license](LICENSE.md).
