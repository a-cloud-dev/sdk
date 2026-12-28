use std::panic::Location;

use serde::Serialize;

use super::Hit;
use crate::error::at;
use crate::{Result, Subject, host};

const MOST: u32 = 100;

/// Some hits, with where to continue.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
#[cfg_attr(not(feature = "host-side"), non_exhaustive)]
pub struct Found {
    pub hits: Vec<Hit>,
    /// Give it to [`Newest::after`]. Without it this was the last page.
    pub next: Option<String>,
}

/// A search through all entries, the last changed first. See [`newest`].
#[derive(Clone, Debug)]
#[must_use = "ask for a `page`, or go through the hits with `for`"]
pub struct Newest {
    query: String,
    about: Option<Subject>,
    after: Option<String>,
    location: &'static Location<'static>,
}

/// All of the plugin's own entries the person who asks may see, the last
/// changed first. It finds what [`find`](super::find) finds, without its limit
/// of 50.
///
/// Page by page, for a list that loads more:
///
/// ```no_run
/// # fn shown(after: Option<&str>) -> acloud::Result<acloud::search::Found> {
/// acloud::search::newest("spring").after(after).page(50)
/// # }
/// ```
///
/// Or one after the other, as many as you take:
///
/// ```no_run
/// # fn first() -> acloud::Result<()> {
/// for hit in acloud::search::newest("spring") {
///     let hit = hit?;
/// }
/// # Ok(())
/// # }
/// ```
///
/// A hit that is put again while somebody turns the pages moves to the front:
/// it does not come twice, and a new search shows it. Entries of the same
/// moment come in any order, always the same.
#[track_caller]
pub fn newest(query: impl Into<String>) -> Newest {
    Newest {
        query: query.into(),
        about: None,
        after: None,
        location: Location::caller(),
    }
}

impl Newest {
    /// Only entries about this thing.
    pub fn about(mut self, about: &Subject) -> Self {
        self.about = Some(about.clone());
        self
    }

    /// Continues after a page: its `next`, or `None` to begin. Another text,
    /// or the `next` of another search or person, is refused as invalid.
    pub fn after(mut self, next: Option<&str>) -> Self {
        self.after = next.map(str::to_owned);
        self
    }

    /// At most `limit` hits, 100 at the most.
    ///
    /// A page can hold fewer, even none, and still have a `next`: the server
    /// stops looking after a while, and leaves out what the person may not see.
    /// Only `next` tells whether there is more.
    pub fn page(&self, limit: u32) -> Result<Found> {
        let (about, after) = (self.about.as_ref(), self.after.as_deref());
        let found = host::search_newest(&self.query, about, after, limit);
        at(found, self.location)
    }
}

impl IntoIterator for Newest {
    type Item = Result<Hit>;
    type IntoIter = Hits;

    fn into_iter(self) -> Hits {
        Hits {
            search: Some(self),
            page: Vec::new().into_iter(),
        }
    }
}

/// The hits of [`newest`], one after the other. It asks for the next page when
/// it needs it, and ends after an error.
#[derive(Debug)]
pub struct Hits {
    search: Option<Newest>,
    page: std::vec::IntoIter<Hit>,
}

impl Iterator for Hits {
    type Item = Result<Hit>;

    fn next(&mut self) -> Option<Self::Item> {
        loop {
            if let Some(hit) = self.page.next() {
                return Some(Ok(hit));
            }
            let search = self.search.take()?;
            match search.page(MOST) {
                Ok(found) => {
                    self.page = found.hits.into_iter();
                    self.search = found.next.map(|next| search.after(Some(&next)));
                }
                Err(error) => return Some(Err(error)),
            }
        }
    }
}
