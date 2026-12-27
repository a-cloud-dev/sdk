use crate::name::Name;
use crate::xml::Element;

/// One property a program sets or removes.
#[derive(Debug)]
pub struct Change<'a> {
    /// What was sent, with its text and children.
    pub element: &'a Element,
    pub is_set: bool,
}

impl Change<'_> {
    pub fn is(&self, name: Name) -> bool {
        name.is(self.element)
    }

    /// The new text, empty when the property is removed.
    pub fn text(&self) -> String {
        if self.is_set {
            self.element.text.trim().to_owned()
        } else {
            String::new()
        }
    }
}

/// A `COPY` or `MOVE`.
#[derive(Clone, Copy, Debug)]
pub struct Transfer {
    pub is_move: bool,
    /// Whether something at the destination may be replaced.
    pub overwrite: bool,
}
