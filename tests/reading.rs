use json_ld_reader::{parse, read};

/// A page as a shop with an SEO plugin writes it: a graph whose things point at each other,
/// and a separate block for the product.
const SHOP: &str = r##"<!doctype html>
<html>
<head>
<script type="application/ld+json">
{
    "@context": "https://schema.org",
    "@graph": [
        {
            "@type": "WebPage",
            "@id": "https://shop.example/brot#webpage",
            "name": "Sauerteigbrot kaufen",
            "isPartOf": { "@id": "https://shop.example/#website" },
            "breadcrumb": { "@id": "https://shop.example/brot#breadcrumb" }
        },
        {
            "@type": "WebSite",
            "@id": "https://shop.example/#website",
            "name": "Die Bäckerei",
            "publisher": { "@id": "https://shop.example/#organization" }
        },
        {
            "@type": ["Organization", "Bakery"],
            "@id": "https://shop.example/#organization",
            "name": "Bäckerei Muster AG",
            "sameAs": ["https://instagram.example/muster", "https://facebook.example/muster"]
        },
        {
            "@type": "BreadcrumbList",
            "@id": "https://shop.example/brot#breadcrumb",
            "itemListElement": [
                { "@type": "ListItem", "position": 1, "name": "Start", "item": "https://shop.example/" },
                { "@type": "ListItem", "position": 2, "name": "Brot" }
            ]
        }
    ]
}
</script>
<script type="application/ld+json">{ this is not JSON }</script>
</head>
<body>
<script type="application/ld+json">
[{
    "@context": "https://schema.org/",
    "@type": "https://schema.org/Product",
    "name": " Sauerteigbrot ",
    "sku": 4217,
    "image": ["https://shop.example/brot-1.jpg", "https://shop.example/brot-2.jpg"],
    "brand": { "@type": "Brand", "name": "Muster" },
    "offers": [
        { "@type": "Offer", "price": "7,50", "priceCurrency": "CHF", "availability": "https://schema.org/InStock" },
        { "@type": "Offer", "price": 13, "priceCurrency": "CHF" }
    ],
    "aggregateRating": { "@type": "AggregateRating", "ratingValue": "4.8", "reviewCount": 127 }
}]
</script>
</body>
</html>"##;

#[test]
fn everything_a_page_describes_is_found() {
    let page = read(SHOP);
    let types: Vec<String> = page
        .things
        .iter()
        .map(|thing| thing.types().join("+"))
        .collect();

    assert_eq!(
        types,
        [
            "WebPage",
            "WebSite",
            "Organization+Bakery",
            "BreadcrumbList",
            "Product"
        ]
    );
    assert_eq!(page.errors.len(), 1);
    assert!(page.errors[0].starts_with("A JSON-LD block isn't valid JSON"));
}

#[test]
fn a_product_is_read_with_its_offers() {
    let page = read(SHOP);
    let product = page.first("Product").expect("a product");

    assert_eq!(product.text("name").as_deref(), Some("Sauerteigbrot"));
    assert_eq!(product.text("sku").as_deref(), Some("4217"));
    assert_eq!(product.text("brand").as_deref(), Some("Muster"));
    assert_eq!(
        product.text("image").as_deref(),
        Some("https://shop.example/brot-1.jpg")
    );
    assert_eq!(product.texts("image").len(), 2);
    assert_eq!(product.number("offers.price"), Some(7.5));
    assert_eq!(product.number("aggregateRating.ratingValue"), Some(4.8));
    assert_eq!(product.number("aggregateRating.reviewCount"), Some(127.0));

    let prices: Vec<Option<f64>> = product
        .things("offers")
        .iter()
        .map(|offer| offer.number("price"))
        .collect();
    assert_eq!(prices, [Some(7.5), Some(13.0)]);

    assert!(product.has("offers.availability"));
    assert!(!product.has("offers.seller"));
    assert_eq!(product.text("missing.entirely"), None);
}

#[test]
fn references_between_things_are_followed() {
    let page = read(SHOP);
    let web_page = page.first("WebPage").expect("a web page");

    assert_eq!(
        web_page.text("isPartOf.name").as_deref(),
        Some("Die Bäckerei")
    );
    assert_eq!(
        web_page.text("isPartOf.publisher.name").as_deref(),
        Some("Bäckerei Muster AG")
    );
    assert_eq!(web_page.texts("isPartOf.publisher.sameAs").len(), 2);

    let crumbs: Vec<String> = web_page
        .things("breadcrumb.itemListElement")
        .iter()
        .filter_map(|crumb| crumb.text("name"))
        .collect();
    assert_eq!(crumbs, ["Start", "Brot"]);
}

#[test]
fn types_match_however_the_page_wrote_them() {
    let page = read(SHOP);

    assert!(page.first("product").is_some());
    assert!(page.first("https://schema.org/Product").is_some());
    assert!(page.first("Bakery").is_some());
    assert_eq!(page.of_type("Organization").count(), 1);
    assert!(page.first("Recipe").is_none());
    assert_eq!(
        page.first_of(&["Article", "WebSite"])
            .and_then(|site| site.id()),
        Some("https://shop.example/#website")
    );
}

#[test]
fn a_page_without_structured_data_is_empty() {
    let page = read("<html><body><h1>Nothing here</h1></body></html>");

    assert!(page.is_empty());
    assert!(page.errors.is_empty());
}

#[test]
fn json_ld_itself_is_read_too() {
    let document =
        parse(r#"{ "@type": "Event", "name": "Brotmarkt", "location": { "name": "Markthalle" } }"#)
            .expect("valid JSON");

    assert_eq!(
        document
            .first("Event")
            .and_then(|event| event.text("location"))
            .as_deref(),
        Some("Markthalle")
    );
    assert!(parse("{ nope").is_err());
}

#[test]
fn a_page_does_not_decide_how_much_memory_a_property_costs() {
    let references = |id: &str| vec![serde_json::json!({ "@id": id }); 600];
    let page = serde_json::json!([
        { "@type": "Product", "offers": references("x") },
        { "@id": "x", "price": references("y") },
        { "@id": "y", "value": "12.50", "pad": "p".repeat(6000) },
    ]);
    let document = parse(&page.to_string()).expect("a document");
    let product = document.first("Product").expect("a product");

    // Before, this copied the last thing 360,000 times: two gigabytes for a page of 20 KB.
    assert_eq!(product.number("offers.price.value"), Some(12.5));
    assert_eq!(product.things("offers").len(), 600);
}
