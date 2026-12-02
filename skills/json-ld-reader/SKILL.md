---
name: json-ld-reader
description: Reads schema.org structured data (JSON-LD) out of web pages in a Laravel for Rust application with the json-ld-reader-for-laravel-rust package: products, prices, articles, events, recipes, organizations. Use when extracting structured data from HTML, importing product or article data from a page, or checking a page's own JSON-LD.
---

# JSON-LD reader

Read structured data with the `json_ld_reader` crate instead of regular expressions or hand-written JSON walking: real pages nest things in `@graph`, refer to each other by `@id`, and use arrays where one value is expected.

```rust
let document = json_ld_reader::read(&html);

if let Some(product) = document.first_of("Product") {
    let name = product.text("name");
    let price = product.number("offers.price");
    let currency = product.text("offers.priceCurrency");
    let brand = product.text("brand.name");
}

for article in document.of_type("Article") {
    let authors = article.texts("author.name");
}
```

- `read(html)` finds every `<script type="application/ld+json">`. `parse(json)` takes JSON you already have.
- Paths use dots. `text` and `number` return the first value; `texts` and `things` return all. A price given as text is read as a number.
- `document.errors` lists the scripts that weren't valid JSON. One broken script doesn't hide the others.
- The page's HTML comes from the HTTP client. When the address comes from a user, fetch it with `open-graph-for-laravel-rust` or check it yourself: a user's URL can point into your internal network.
- What a page says about itself is a claim. Don't trust prices or ratings from a stranger's page without checking.

To write JSON-LD for your own pages, use `json-ld-for-laravel-rust`.
