//! Attributes structures that takes part in the authorization.

use std::collections::{HashMap, HashSet};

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

/// Error returned during creation of an authorization request.
#[derive(Debug, thiserror::Error)]
pub enum EvaluationError {
    /// Atttribute is missing.
    #[error("missing attribute")]
    MissingAttribute,
}

/// The attribute snapshot of one decision, keyed by category and name, built once by the decision
/// point and shared by every model it evaluates. An absent attribute is distinct from an empty
/// bag. Reading an absent attribute a rule depends on makes that rule Indeterminate, never a
/// neutral default.
pub struct ResolvedAttributes<I>
where
    I: IdFamily,
{
    attributes: HashMap<(AttributeCategory, AttributeName), AttributeBag<I>>,
}

impl<I> Default for ResolvedAttributes<I>
where
    I: IdFamily,
{
    fn default() -> Self {
        Self::new()
    }
}

impl<I> ResolvedAttributes<I>
where
    I: IdFamily,
{
    /// Builds a new resolved attribute list.
    ///
    /// # Returns
    /// A instance of [`ResolvedAttributes`].
    pub fn new() -> Self {
        Self {
            attributes: HashMap::new(),
        }
    }

    /// Inserts a new bag of attributes for a couple of category/name.
    ///
    /// # Arguments
    /// * `category` - Category of attributes to be inserted.
    /// * `name` - Name of attributes to be inserted.
    /// * `bag` - List of attributes to insert.
    pub fn insert(
        &mut self,
        category: AttributeCategory,
        name: AttributeName,
        bag: AttributeBag<I>,
    ) {
        let _ = self.attributes.insert((category, name), bag);
    }

    /// Retrieve a list of attributes.
    ///
    /// # Arguments
    /// * `category` - Category of attributes to retrieve.
    /// * `name` - Name of attributes to retrieve.
    ///
    /// # Returns
    /// A reference to a [`AttributeBag`] or None.
    pub fn get(
        &self,
        category: AttributeCategory,
        name: &AttributeName,
    ) -> Option<&AttributeBag<I>> {
        self.attributes.get(&(category, name.clone()))
    }

    /// Retrieve a required list of attributes.
    ///
    /// # Arguments
    /// * `category` - Category of attributes to retrieve.
    /// * `name` - Name of attributes to retrieve.
    ///
    /// # Returns
    /// A reference to a [`AttributeBag`] or en error.
    pub fn require(
        &self,
        category: AttributeCategory,
        name: &AttributeName,
    ) -> Result<&AttributeBag<I>, EvaluationError> {
        self.attributes
            .get(&(category, name.clone()))
            .ok_or(EvaluationError::MissingAttribute)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use miam_core::StringIds;

    #[test]
    fn add_attribute_requirements() {
        let mut r = AttributeRequirements::default();
        assert_eq!(r.iter().count(), 0);

        r.add(
            AttributeCategory::Subject,
            AttributeName::new("attr-1").expect("valid attribute name"),
        );
        r.add(
            AttributeCategory::Subject,
            AttributeName::new("attr-2").expect("valid attribute name"),
        );
        assert_eq!(r.iter().count(), 2);

        let mut r2 = AttributeRequirements::new();
        assert_eq!(r2.iter().count(), 0);

        r2.extend(&r);
        assert_eq!(r2.iter().count(), 2);
    }

    #[test]
    fn add_resolved_attributes() {
        let attr_name = AttributeName::new("attr-1").expect("valid attribute name");

        let mut r = ResolvedAttributes::<StringIds>::new();
        assert!(r.get(AttributeCategory::Subject, &attr_name).is_none());

        let bag = AttributeBag::<StringIds> {
            values: vec![
                AttributeValue::String("v-1".to_string()),
                AttributeValue::String("v-2".to_string()),
            ],
            source: "source".to_string(),
            retrieved_at: UnixTimestamp::from_secs(0),
        };

        r.insert(AttributeCategory::Subject, attr_name.clone(), bag);

        let retrieved = r.get(AttributeCategory::Subject, &attr_name);
        assert!(retrieved.is_some());

        let retrieved = retrieved.unwrap();
        assert_eq!(retrieved.values.len(), 2);
        assert_eq!(retrieved.source, "source".to_string());
    }

    #[test]
    fn require_resolved_attributes() {
        let attr_name = AttributeName::new("attr-1").expect("valid attribute name");

        let mut r = ResolvedAttributes::<StringIds>::new();
        assert!(r.get(AttributeCategory::Subject, &attr_name).is_none());

        let bag = AttributeBag::<StringIds> {
            values: vec![
                AttributeValue::String("v-1".to_string()),
                AttributeValue::String("v-2".to_string()),
            ],
            source: "source".to_string(),
            retrieved_at: UnixTimestamp::from_secs(0),
        };

        r.insert(AttributeCategory::Subject, attr_name.clone(), bag);

        let retrieved = r
            .require(AttributeCategory::Subject, &attr_name)
            .expect("existing bag");
        assert_eq!(retrieved.values.len(), 2);
        assert_eq!(retrieved.source, "source".to_string());

        let retrieved = r.require(AttributeCategory::Environment, &attr_name);
        assert!(matches!(retrieved, Err(EvaluationError::MissingAttribute)));
    }
}
