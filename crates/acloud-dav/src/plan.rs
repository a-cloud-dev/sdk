use crate::Name;
use crate::name::{names, unknown};
use crate::refusal::{Answer, Refusal};
use crate::server::Call;
use crate::xml::Element;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Shape {
    Every,
    Names,
    Chosen,
}

pub(crate) struct Wanted {
    pub name: Option<Name>,
    pub empty: String,
}

impl Wanted {
    fn known(name: Name) -> Self {
        Self {
            name: Some(name),
            empty: format!("<{}/>", name.tag),
        }
    }
}

/// Which properties an answer tells, and how.
pub(crate) struct Plan {
    pub props: Vec<Wanted>,
    pub shape: Shape,
    pub is_minimal: bool,
}

fn chosen(call: &Call<'_>, prop: &Element) -> Vec<Wanted> {
    prop.children
        .iter()
        .map(
            |element| match call.dav.names.iter().find(|name| name.is(element)) {
                Some(name) => Wanted::known(*name),
                None => Wanted {
                    name: None,
                    empty: unknown(element),
                },
            },
        )
        .collect()
}

impl Plan {
    fn new(call: &Call<'_>, shape: Shape, props: Vec<Wanted>) -> Self {
        Self {
            props,
            shape,
            is_minimal: call.wants_minimal(),
        }
    }

    fn unasked(call: &Call<'_>) -> Vec<Wanted> {
        call.dav
            .unasked
            .iter()
            .copied()
            .map(Wanted::known)
            .collect()
    }

    pub fn propfind(call: &Call<'_>, root: Option<&Element>) -> Answer<Self> {
        let Some(root) = root else {
            return Ok(Self::new(call, Shape::Every, Self::unasked(call)));
        };
        if !root.is(crate::DAV, "propfind") {
            return Err(Refusal::bad_request("Expected a DAV:propfind request"));
        }
        if let Some(prop) = root.child(crate::DAV, "prop") {
            return Ok(Self::new(call, Shape::Chosen, chosen(call, prop)));
        }
        if root.child(crate::DAV, "propname").is_some() {
            let every = call.dav.names.iter().copied().map(Wanted::known).collect();
            return Ok(Self::new(call, Shape::Names, every));
        }
        Ok(Self::new(call, Shape::Every, Self::unasked(call)))
    }

    /// The properties a report names, or the usual ones of a file.
    pub fn report(call: &Call<'_>, root: &Element) -> Self {
        let props = root
            .child(crate::DAV, "prop")
            .map(|prop| chosen(call, prop))
            .unwrap_or_default();
        if !props.is_empty() {
            return Self::new(call, Shape::Chosen, props);
        }
        let usual = [
            names::RESOURCE_TYPE,
            names::ETAG,
            names::CONTENT_LENGTH,
            names::CONTENT_TYPE,
            names::LAST_MODIFIED,
        ];
        Self::new(
            call,
            Shape::Every,
            usual.into_iter().map(Wanted::known).collect(),
        )
    }

    pub fn wants(&self, name: Name) -> bool {
        self.props.iter().any(|prop| prop.name == Some(name))
    }
}
