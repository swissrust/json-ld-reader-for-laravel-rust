# JSON-LD Reader for Laravel Rust

[![crates.io](https://img.shields.io/crates/v/json-ld-reader-for-laravel-rust.svg)](https://crates.io/crates/json-ld-reader-for-laravel-rust)
[![docs.rs](https://img.shields.io/docsrs/json-ld-reader-for-laravel-rust)](https://docs.rs/json-ld-reader-for-laravel-rust)
[![tests](https://github.com/swissrust/json-ld-reader-for-laravel-rust/actions/workflows/tests.yml/badge.svg)](https://github.com/swissrust/json-ld-reader-for-laravel-rust/actions/workflows/tests.yml)
[![license](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE.md)

Reads the [JSON-LD](https://json-ld.org) structured data of a web page.

Pages tell search engines what they are about in `<script type="application/ld+json">` blocks: a shop its products and prices, a newspaper its articles and authors, a venue its events. Read those blocks, and your application uses what the page says instead of guessing it from the markup, which breaks with every redesign.

A price comparison wants the price on a shop's page. A calendar imports a venue's events. A recipe box fills in a recipe from the link a person pasted. Somewhere in the page's HTML is a block like this one:

```html
<script type="application/ld+json">
{
    "@context": "https://schema.org",
    "@type": "Product",
    "name": "Sauerteigbrot",
    "image": ["https://shop.example/brot-1.jpg", "https://shop.example/brot-2.jpg"],
    "brand": { "@type": "Brand", "name": "Muster" },
    "offers": { "@type": "Offer", "price": "7,50", "priceCurrency": "CHF" }
}
</script>
```

Give the reader the whole page, and ask for what you want by its path:

```rust
let page = json_ld_reader::read(&html);

if let Some(product) = page.first("Product") {
    product.text("name");                 // Some("Sauerteigbrot")
    product.number("offers.price");       // Some(7.5)
    product.text("offers.priceCurrency"); // Some("CHF")
    product.text("brand");                // Some("Muster")
    product.texts("image");               // ["https://shop.example/brot-1.jpg", "https://shop.example/brot-2.jpg"]
}
```

The same five lines read the next shop, which writes the price as a number, the brand as plain text, one image instead of a list, and the product inside of an `@graph`. Read with `serde_json` by hand, each of those is another `match`, and each is found when an import fails. [Made for real pages](#made-for-real-pages) lists what is evened out.

This package reads the pages of others, to use their facts. Three packages work with what pages say about themselves. Which one fits which need:

| You want to | Use |
| --- | --- |
| show a link someone pasted with its title, description, and image | [Open Graph for Laravel Rust](https://github.com/swissrust/open-graph-for-laravel-rust) |
| read what another page says it is, such as a product's price or an article's author | [JSON-LD Reader for Laravel Rust](https://github.com/swissrust/json-ld-reader-for-laravel-rust) |
| tell search engines what your own page is, such as a product with its price and rating | [JSON-LD for Laravel Rust](https://github.com/swissrust/json-ld-for-laravel-rust) |
| write the title, description, and Open Graph tags of your own pages | the framework's `laravel::head` |

It only finds what a page declares. A page without JSON-LD gives an empty document: see [What it doesn't do](#what-it-doesnt-do).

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

`read` never fails. A page without structured data gives an empty document, and a block that isn't valid JSON is named in `page.errors` without stopping the others:

```rust
let page = json_ld_reader::read("<html><body><h1>No structured data</h1></body></html>");

page.is_empty(); // true
page.errors;     // []

let page = json_ld_reader::read(r#"<script type="application/ld+json">{ "@type": "Product", </script>"#);

page.is_empty(); // true
page.errors;     // ["A JSON-LD block isn't valid JSON: EOF while parsing a value at line 1 column 21."]
```

The crate has no HTTP client of its own, and reads any text: a page from the framework's client, a file, a fixture in a test.

> [!WARNING]
> When the address comes from a person, fetching it is dangerous: the request comes from inside your network. Check where it leads first. [Open Graph for Laravel Rust](https://github.com/swissrust/open-graph-for-laravel-rust) explains the problem.

### JSON-LD you already have

Some APIs answer with JSON-LD itself. `parse` reads it without the HTML around it, and fails when the text isn't valid JSON:

```rust
let document = json_ld_reader::parse(
    r#"{ "@type": "Event", "name": "Brotmarkt", "startDate": "2027-03-14T09:00:00+01:00", "location": { "@type": "Place", "name": "Markthalle" } }"#,
)?;

if let Some(event) = document.first("Event") {
    event.text("startDate"); // Some("2027-03-14T09:00:00+01:00")
    event.text("location");  // Some("Markthalle")
}
```

### Finding things

```rust
page.first("Product");                                     // Option<&Thing>: the first product
page.of_type("Event");                                     // an iterator over every event
page.first_of(&["Article", "NewsArticle", "BlogPosting"]); // the first thing of any of these types
page.things;                                               // Vec<Thing>: everything, in the page's order
```

Types match however the page wrote them: `Product`, `product`, `schema:Product`, and `https://schema.org/Product` are the same. A thing with several types, such as `["Organization", "Bakery"]`, is found by each.

These look at the things a page describes at the top of its blocks and in an `@graph`, not at the things inside of them. A product's offers are reached from the product, with `product.things("offers")`.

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

Where a step of a path holds a list, `text`, `number`, and `thing` take its first entry, and `texts` and `things` take all:

```rust
// "offers": [
//     { "@type": "Offer", "price": "7,50", "priceCurrency": "CHF", "availability": "https://schema.org/InStock" },
//     { "@type": "Offer", "price": 13, "priceCurrency": "CHF" }
// ]
product.number("offers.price"); // Some(7.5), the first offer's

for offer in product.things("offers") {
    let price = offer.number("price"); // Some(7.5), then Some(13.0)
    let in_stock = offer.text("availability").is_some_and(|state| state.ends_with("InStock")); // true, then false
}

// "author": [{ "@type": "Person", "name": "Anna Muster" }, { "@type": "Person", "name": "Beat Beispiel" }]
article.text("author");       // Some("Anna Muster")
article.texts("author.name"); // ["Anna Muster", "Beat Beispiel"]
```

A property the page doesn't have is `None` or an empty list, at any depth: `product.text("offers.seller.name")` is `None`, not an error. Text is trimmed.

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
