//! Publishes events and offers no function.

use acloud::prelude::*;

#[derive(Table)]
pub struct Item {
    pub id: Id,
    pub title: String,
}

/// A work item was created
/// or changed.
#[event(de = "Eine Aufgabe wurde angelegt oder geändert.")]
pub const ITEM_CHANGED: Event<Item>;

#[post("/items")]
fn create(input: Json<NewItem>) -> Result<Json<Item>> {
    let item = Item::insert(input)?;
    ITEM_CHANGED.publish(&item)?;
    Ok(Json(item))
}
