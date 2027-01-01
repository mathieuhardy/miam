//! Attributes structures that takes part in the authorization.

use std::collections::HashSet;

use miam_core::{AttributeName, AttributeValue, IdFamily, UnixTimestamp};

/// The part of a request an attribute describes: subject, resource, action or environment.
/// Time, network location and threat level are environment attributes. The enforcement point's
/// context is one source of them.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum AttributeCategory {
    /// The attribute describes a subject.
    Subject,

    /// The attribute describes a resource.
    Resource,

    /// The attribute describes an action.
    Action,

    /// The attribute describes an environment.
    Environment,
}

/// The declaration, made by a model before evaluation, of the attributes it will read for a given
/// request. The decision point merges the declarations of the selected models, resolves them in
/// one pass under its limits, and checks in tests that a model reads nothing it did not declare.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AttributeRequirements {
    attributes: HashSet<(AttributeCategory, AttributeName)>,
}

impl Default for AttributeRequirements {
    fn default() -> Self {
        Self::new()
    }
}

impl AttributeRequirements {
    /// Creates a new requirement.
    ///
    /// # Returns
    /// An instance of [`AttributeRequirements`].
    pub fn new() -> Self {
        Self {
            attributes: HashSet::new(),
        }
    }

    /// Adds a new requirement tuple in the set.
    ///
    /// # Arguments
    /// * `category` - Category of the attribute.
    /// * `name` - Name of the attribute.
    pub fn add(&mut self, category: AttributeCategory, name: AttributeName) {
        let _ = self.attributes.insert((category, name));
    }

    /// Adds a list of requirement tuples.
    ///
    /// # Arguments
    /// * `other` - List of tuples to add.
    pub fn extend(&mut self, other: &AttributeRequirements) {
        self.attributes.extend(other.attributes.iter().cloned());
    }

    /// Gets an iterator on the set of requirements.
    ///
    /// # Returns
    /// An [`Iterator`].
    pub fn iter(&self) -> impl Iterator<Item = (AttributeCategory, &AttributeName)> {
        self.attributes.iter().map(|(c, n)| (*c, n))
    }
}

/// All values of one attribute for one request, with the provider that supplied them and the
/// retrieval time. An empty bag (`values` empty) is distinct from an absent attribute: the first
/// means the provider answered with nothing to say, the second means no provider was asked or none
/// answered. The source lets the catalogue map the bag to a trust level. The retrieval time lets
/// the decision point reject stale values against the attribute's maximum age.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AttributeBag<I>
where
    I: IdFamily,
{
    /// All values supplied for this attribute, possibly empty.
    pub values: Vec<AttributeValue>,

    /// Identifier of the provider that supplied the values. Resolved to a trust level through the
    /// tenant's attribute catalogue.
    pub source: I::AttributeSource,

    /// When the values were retrieved. Compared against the attribute's maximum age before use.
    pub retrieved_at: UnixTimestamp,
}
