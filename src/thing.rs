use std::collections::HashMap;
use std::sync::Arc;

use serde_json::Value;

/// The things of a document by their `@id`, to follow references.
pub(crate) type Index = Arc<HashMap<String, Value>>;

/// One thing a page describes, such as a product, an article, or a person.
///
/// Properties are read by their path: `"name"`, or `"offers.price"` for the price of the offer.
/// Where a step of the path holds a list, the first entry is taken. Use [`Thing::things`] and
/// [`Thing::texts`] to read all of a list.
#[derive(Debug, Clone)]
pub struct Thing {
    value: Value,
    index: Index,
}

impl Thing {
    pub(crate) fn new(value: Value, index: Index) -> Self {
        Self { value, index }
    }

    /// The thing's types, such as `["Product"]`, without the `https://schema.org/` in front.
    pub fn types(&self) -> Vec<&str> {
        match &self.value["@type"] {
            Value::String(kind) => vec![short(kind)],
            Value::Array(kinds) => kinds.iter().filter_map(Value::as_str).map(short).collect(),
            _ => Vec::new(),
        }
    }

    /// Whether the thing is of a type, such as `Product`. Upper and lower case count as the
    /// same, because pages write `product` too.
    pub fn is(&self, kind: &str) -> bool {
        self.types()
            .iter()
            .any(|own| own.eq_ignore_ascii_case(short(kind)))
    }

    /// The thing's `@id`, which is how other things point at it.
    pub fn id(&self) -> Option<&str> {
        self.value["@id"].as_str()
    }

    /// A property as text. A number or a boolean is written out, and a thing stands for its
    /// `name`, or else its `url`.
    pub fn text(&self, path: &str) -> Option<String> {
        self.value(path).and_then(text_of)
    }

    /// A property's every entry as text, whether the page gave one or a list.
    pub fn texts(&self, path: &str) -> Vec<String> {
        self.entries(path).into_iter().filter_map(text_of).collect()
    }

    /// A property as a number, whether the page wrote `12.5`, `"12.5"`, or `"12,50"`.
    pub fn number(&self, path: &str) -> Option<f64> {
        match self.value(path)? {
            Value::Number(number) => number.as_f64(),
            Value::String(text) => number_in(text),
            _ => None,
        }
    }

    /// A property that is a thing of its own, such as an article's `author`.
    pub fn thing(&self, path: &str) -> Option<Thing> {
        self.entries(path)
            .into_iter()
            .find(|value| value.is_object())
            .map(|value| Thing::new(value.clone(), self.index.clone()))
    }

    /// A property's every entry that is a thing, such as a product's `offers`, or the
    /// `itemListElement` of a breadcrumb.
    pub fn things(&self, path: &str) -> Vec<Thing> {
        self.entries(path)
            .into_iter()
            .filter(|value| value.is_object())
            .map(|value| Thing::new(value.clone(), self.index.clone()))
            .collect()
    }

    /// Whether the thing has a property.
    pub fn has(&self, path: &str) -> bool {
        self.value(path).is_some()
    }

    /// The thing as the page wrote it.
    pub fn as_value(&self) -> &Value {
        &self.value
    }

    /// The first value at the path.
    fn value(&self, path: &str) -> Option<&Value> {
        self.entries(path).into_iter().next()
    }

    /// Every value at the path. Lists along the way are walked through, and references are
    /// followed.
    ///
    /// Nothing is copied on the way, and a step holds `MOST_ENTRIES` at most: the page decides
    /// how long its lists are and how often they point at the same thing, and must not decide
    /// how much memory reading one property takes.
    fn entries(&self, path: &str) -> Vec<&Value> {
        let mut current = vec![&self.value];

        for step in path.split('.') {
            current = current
                .into_iter()
                .filter_map(|value| value.get(step))
                .flat_map(|value| match value {
                    Value::Array(entries) => entries.iter().collect(),
                    Value::Null => Vec::new(),
                    value => vec![value],
                })
                .take(MOST_ENTRIES)
                .map(|value| self.resolved(value))
                .collect();
        }

        current
    }

    /// A value that only points at another thing, as `{"@id": "#author"}` does, becomes that
    /// thing.
    fn resolved<'a>(&'a self, value: &'a Value) -> &'a Value {
        let reference = value
            .as_object()
            .filter(|object| object.len() == 1)
            .and_then(|object| object.get("@id"))
            .and_then(Value::as_str);

        reference.and_then(|id| self.index.get(id)).unwrap_or(value)
    }
}

/// How many entries of a list are read at one step of a path.
const MOST_ENTRIES: usize = 1000;

/// A type without its vocabulary: `Product` for `https://schema.org/Product` and
/// `schema:Product`.
fn short(kind: &str) -> &str {
    kind.rsplit(['/', '#', ':']).next().unwrap_or(kind)
}

fn text_of(value: &Value) -> Option<String> {
    match value {
        Value::String(text) => Some(text.trim().to_owned()).filter(|text| !text.is_empty()),
        Value::Number(number) => Some(number.to_string()),
        Value::Bool(flag) => Some(flag.to_string()),
        Value::Object(object) => ["@value", "name", "url", "@id"]
            .iter()
            .find_map(|key| object.get(*key).and_then(text_of)),
        _ => None,
    }
}

/// The number in a text such as `12.50`, `12,50`, `1'299.00`, or `CHF 12.50`.
fn number_in(text: &str) -> Option<f64> {
    let digits: String = text
        .chars()
        .filter(|character| character.is_ascii_digit() || matches!(character, '.' | ',' | '-'))
        .collect();

    // With both signs, the last one is the decimal sign and the other groups thousands. A lone
    // comma is a decimal sign, unless exactly three digits follow it.
    let commas = digits.matches(',').count();
    let decimal = match (digits.rfind('.'), digits.rfind(',')) {
        (Some(point), Some(comma)) => Some(point.max(comma)),
        (Some(point), None) => Some(point),
        (None, Some(comma)) if commas == 1 && digits.len() - comma != 4 => Some(comma),
        _ => None,
    };

    let normalized: String = digits
        .char_indices()
        .filter_map(|(at, character)| match character {
            '.' | ',' if Some(at) == decimal => Some('.'),
            '.' | ',' => None,
            character => Some(character),
        })
        .collect();

    normalized.parse().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_are_read_however_they_are_written() {
        assert_eq!(number_in("12.50"), Some(12.5));
        assert_eq!(number_in("12,50"), Some(12.5));
        assert_eq!(number_in("1'299.00"), Some(1299.0));
        assert_eq!(number_in("1.299,00"), Some(1299.0));
        assert_eq!(number_in("1,299.00"), Some(1299.0));
        assert_eq!(number_in("1,299"), Some(1299.0));
        assert_eq!(number_in("1,299,000"), Some(1_299_000.0));
        assert_eq!(number_in("CHF 12.50"), Some(12.5));
        assert_eq!(number_in("-3"), Some(-3.0));
        assert_eq!(number_in("free"), None);
    }

    #[test]
    fn a_type_is_read_without_its_vocabulary() {
        assert_eq!(short("https://schema.org/Product"), "Product");
        assert_eq!(short("schema:Product"), "Product");
        assert_eq!(short("Product"), "Product");
    }
}
