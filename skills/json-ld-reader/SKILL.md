---
name: json-ld-reader
description: Reads the schema.org structured data (JSON-LD) that other web pages declare about themselves, in a Laravel for Rust application, with the json-ld-reader-for-laravel-rust package. It reads, for example, a product's name, price, and rating, an article's author and date, an event, a recipe, or an organization. Use when the user asks to import or extract a product, price, recipe, event, or article from a web page or URL, to scrape structured data, to compare prices from shop pages, to read or check a page's ld+json or schema.org data, or when code walks a page's JSON-LD by hand or with regular expressions.
---

# JSON-LD reader

Reach for the `json_ld_reader` crate whenever the application wants facts from another page's HTML: what a product costs, who wrote an article, when an event starts. Don't walk the JSON with `serde_json` by hand, and don't search the markup with selectors or regular expressions: pages put things in an `@graph`, point at each other by `@id`, write one value or a list, and write prices as numbers or as text. The reader evens that out.

Don't use it for:

- **Writing structured data for the application's own pages.** That is `json-ld-for-laravel-rust`.
- **A link preview** (title, description, image of a pasted link). That is `open-graph-for-laravel-rust`, which also fetches the page safely.
- **Pages that declare no JSON-LD.** Microdata and RDFa aren't read, and nothing is taken from the visible text. The document is empty then: have a fallback.
- **Fetching.** The crate reads text that the application already has.

There is no service provider, no configuration, no command, and no MCP tool. It is a plain library with `serde_json` as its only dependency.

## Core usage

```rust
use laravel::http::client;

let html = client::get("https://shop.example/brot").ensure_successful().await?;
let page = json_ld_reader::read(&html.text()); // never fails

if let Some(product) = page.first("Product") {
    product.text("name");                 // Some("Sauerteigbrot")
    product.number("offers.price");       // Some(7.5), whether the page wrote 7.5, "7.50", or "7,50"
    product.text("offers.priceCurrency"); // Some("CHF")
    product.text("brand");                // Some("Muster"), whether the brand is text or a thing with a name
    product.texts("image");               // every image's address, whether the page gave one or a list
}
```

| On a `Document` | Returns |
| --- | --- |
| `first("Product")` | `Option<&Thing>` |
| `first_of(&["Article", "NewsArticle", "BlogPosting"])` | `Option<&Thing>`, the first of any of the types |
| `of_type("Event")` | an iterator over `&Thing` |
| `things`, `errors` | `Vec<Thing>`, `Vec<String>` (fields) |
| `is_empty()` | `bool` |

| On a `Thing`, by a dotted path | Returns |
| --- | --- |
| `text("author.name")` | `Option<String>`, trimmed. The first entry of a list. |
| `texts("sameAs")` | `Vec<String>`, every entry |
| `number("aggregateRating.ratingValue")` | `Option<f64>` |
| `thing("location")`, `things("offers")` | `Option<Thing>`, `Vec<Thing>` |
| `has("offers.availability")` | `bool` |
| `types()`, `is("Bakery")`, `id()` | `Vec<&str>`, `bool`, `Option<&str>` |
| `as_value()` | `&serde_json::Value`, the thing as the page wrote it |

## Common tasks

**Every offer of a product**, not only the first:

```rust
for offer in product.things("offers") {
    let price = offer.number("price");
    let currency = offer.text("priceCurrency");
    let in_stock = offer.text("availability").is_some_and(|state| state.ends_with("InStock"));
}
```

**An article, whatever the page calls it:**

```rust
if let Some(article) = page.first_of(&["Article", "NewsArticle", "BlogPosting"]) {
    let headline = article.text("headline");
    let authors = article.texts("author.name"); // ["Anna Muster", "Beat Beispiel"]
    let published = article.text("datePublished"); // Some("2026-12-02"), as text
}
```

**JSON-LD without HTML**, such as an API's answer. `parse` returns a `Result<Document, serde_json::Error>`:

```rust
let document = json_ld_reader::parse(&body)?;
```

**A page with nothing to read.** Tell "no structured data" from "broken structured data":

```rust
if page.is_empty() && !page.errors.is_empty() {
    // The page has JSON-LD blocks, and none is valid JSON. page.errors says why.
}
```

## Mistakes to avoid

- `first_of` takes a slice, `first` takes one type: `page.first_of(&["Article", "NewsArticle"])`, `page.first("Product")`.
- `first` and `of_type` find the things at the top of a block and in an `@graph`, not nested ones. `page.of_type("Offer")` is empty on most product pages: use `product.things("offers")`.
- Paths are property names with dots. There are no indexes and no wildcards: `"offers.price"`, not `"offers[0].price"`.
- Every reader returns an `Option` or a `Vec`. A missing property is `None`, never a panic. Don't `unwrap` what a stranger's page may leave out.
- `number` returns an `f64`. Dates, currencies, and availability are text: parse a date yourself, and compare availability with `ends_with("InStock")`, because pages write `InStock`, `http://schema.org/InStock`, and `https://schema.org/InStock`.
- `read` takes the HTML, `parse` takes JSON. Giving `parse` a whole page is an error.
- What a page says about itself is a claim. Validate prices and ratings like any other input before storing or showing them, and let the templates escape the text.
- Get the HTML with the framework's HTTP client: `client::get(url).ensure_successful().await?.text()`. When a person chooses the address, that request can reach the internal network (SSRF). `open_graph::fetch` guards its own request, but it returns a preview, not the HTML, so it is no way around this. Fetch only from hosts the application knows, or check where the address leads first, and tell the user about the risk.

## Testing

The crate needs no application. Give `read` a piece of HTML in a plain `#[test]`:

```rust
#[test]
fn a_products_price_is_read() {
    let page = json_ld_reader::read(
        r#"<script type="application/ld+json">
            { "@type": "Product", "name": "Sauerteigbrot", "offers": { "price": "7,50", "priceCurrency": "CHF" } }
        </script>"#,
    );
    let product = page.first("Product").expect("a product");

    assert_eq!(product.text("name").as_deref(), Some("Sauerteigbrot"));
    assert_eq!(product.number("offers.price"), Some(7.5));
}
```

When the application fetches the page, fake the request with the framework's `client::fake().with("shop.example/*", client::response().header("content-type", "text/html").body(html))`.

README "Made for real pages" lists what the reader evens out, and "What it doesn't do" its limits.
