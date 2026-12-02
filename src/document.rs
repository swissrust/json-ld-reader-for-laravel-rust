use std::collections::HashMap;
use std::sync::Arc;

use serde_json::Value;

use crate::html::blocks_in;
use crate::thing::Thing;

/// The structured data of a page.
#[derive(Debug, Clone, Default)]
pub struct Document {
    /// Everything the page describes, in the order it does: the things at the top of each
    /// block, and the things of each `@graph`.
    pub things: Vec<Thing>,
    /// What was wrong with the blocks that couldn't be read. One broken block doesn't stop the
    /// others.
    pub errors: Vec<String>,
}

impl Document {
    /// The things of a type, such as `Product`.
    pub fn of_type<'a>(&'a self, kind: &'a str) -> impl Iterator<Item = &'a Thing> {
        self.things.iter().filter(move |thing| thing.is(kind))
    }

    /// The first thing of a type, or `None` when the page describes no such thing.
    pub fn first(&self, kind: &str) -> Option<&Thing> {
        self.things.iter().find(|thing| thing.is(kind))
    }

    /// The first thing that is of any of the types. Useful where pages choose between related
    /// types, such as `Article`, `NewsArticle`, and `BlogPosting`.
    pub fn first_of(&self, kinds: &[&str]) -> Option<&Thing> {
        self.things
            .iter()
            .find(|thing| kinds.iter().any(|kind| thing.is(kind)))
    }

    /// Whether the page describes nothing.
    pub fn is_empty(&self) -> bool {
        self.things.is_empty()
    }
}

/// Reads the structured data of a page from its HTML.
///
/// It never fails: a page without JSON-LD gives an empty document, and blocks that can't be
/// read are named in [`Document::errors`].
pub fn read(html: &str) -> Document {
    let mut values = Vec::new();
    let mut errors = Vec::new();

    for block in blocks_in(html) {
        match serde_json::from_str::<Value>(block) {
            Ok(value) => values.push(value),
            Err(error) => errors.push(format!("A JSON-LD block isn't valid JSON: {error}.")),
        }
    }

    Document {
        things: things_in(values),
        errors,
    }
}

/// Reads structured data from JSON-LD itself, such as the body of an API's answer.
///
/// # Errors
///
/// Fails when the text isn't valid JSON.
pub fn parse(json: &str) -> Result<Document, serde_json::Error> {
    Ok(Document {
        things: things_in(vec![serde_json::from_str(json)?]),
        errors: Vec::new(),
    })
}

fn things_in(values: Vec<Value>) -> Vec<Thing> {
    let mut objects = Vec::new();
    for value in values {
        flatten(value, &mut objects);
    }

    let mut index = HashMap::new();
    for object in &objects {
        index_ids(object, &mut index);
    }
    let index = Arc::new(index);

    objects
        .into_iter()
        .map(|object| Thing::new(object, index.clone()))
        .collect()
}

/// The things at the top of a block: the block itself, the entries of a list, and the members
/// of a graph in place of the graph.
fn flatten(value: Value, objects: &mut Vec<Value>) {
    match value {
        Value::Array(entries) => entries
            .into_iter()
            .for_each(|entry| flatten(entry, objects)),
        Value::Object(mut object) => match object.remove("@graph") {
            Some(graph) => flatten(graph, objects),
            None => objects.push(Value::Object(object)),
        },
        _ => {}
    }
}

/// Remembers every thing that has an `@id` and says more than that, at any depth, so that
/// references find things that are nested too.
fn index_ids(value: &Value, index: &mut HashMap<String, Value>) {
    match value {
        Value::Array(entries) => entries.iter().for_each(|entry| index_ids(entry, index)),
        Value::Object(object) => {
            if let Some(id) = object.get("@id").and_then(Value::as_str)
                && object.len() > 1
            {
                index.entry(id.to_owned()).or_insert_with(|| value.clone());
            }
            object.values().for_each(|nested| index_ids(nested, index));
        }
        _ => {}
    }
}
