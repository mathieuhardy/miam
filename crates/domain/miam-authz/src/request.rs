//! Authorization request management with structures and validations.

use miam_core::{
    ActorChain, AttributeName, AttributeValue, IdFamily, ResourceRef, SubjectRef, TenantId,
};

use crate::AttributeCategory;

/// Error returned during creation of an authorization request.
#[derive(Debug, thiserror::Error)]
pub enum AuthorizationError {
    /// More than one tenant involved in the request.
    #[error("more than one tenant involved")]
    TenantMismatch,
}

/// The question asked of the decision point: may this subject, possibly through a chain of actors,
/// perform this action on this resource in this context?
/// Subject, actors and resource belong to one tenant by construction, so a cross-tenant request
/// cannot be built.
/// Attributes not supplied by the enforcement point are resolved by the decision point through
/// attribute providers.
#[derive(Clone, Debug)]
pub struct AuthorizationRequest<I>
where
    I: IdFamily,
{
    /// List of actors involved in the request.
    actors: ActorChain<I>,

    /// Action to be made.
    action: I::Action,

    /// Resource on which the action must be taken.
    resource: ResourceRef<I>,

    /// Context attached to this request with attributes and what they describe.
    context: Vec<(AttributeCategory, AttributeName, AttributeValue)>,
}

impl<I> AuthorizationRequest<I>
where
    I: IdFamily,
{
    /// Creates a new request for a subject, a resource and an action.
    ///
    /// # Arguments
    /// * `actors` - List of actors involved in the request.
    /// * `action` - Action to be made on resource.
    /// * `resource` - Resource involved.
    ///
    /// # Returns
    /// A new [`AuthorizationRequest`] for actors.
    pub fn new(
        actors: ActorChain<I>,
        action: I::Action,
        resource: ResourceRef<I>,
        context: Vec<(AttributeCategory, AttributeName, AttributeValue)>,
    ) -> Result<Self, AuthorizationError> {
        if *actors.tenant() != resource.tenant {
            return Err(AuthorizationError::TenantMismatch);
        }

        Ok(Self {
            actors,
            action,
            resource,
            context,
        })
    }

    /// Shortcut when the subject acts for itself (no delegation chain).
    ///
    /// # Arguments
    /// * `subject` - The subject on whose behalf the request is made.
    /// * `action` - Action to be made on resource.
    /// * `resource` - Resource involved.
    ///
    /// # Returns
    /// A new [`AuthorizationRequest`] for one subject.
    pub fn for_subject(
        subject: SubjectRef<I>,
        action: I::Action,
        resource: ResourceRef<I>,
    ) -> Result<Self, AuthorizationError> {
        if subject.tenant != resource.tenant {
            return Err(AuthorizationError::TenantMismatch);
        }

        Ok(Self {
            actors: ActorChain::solo(subject),
            action,
            resource,
            context: Vec::new(),
        })
    }

    /// Gets the tenant scoping the request.
    ///
    /// # Returns
    /// A reference to a [`TenantId`].
    pub fn tenant(&self) -> &TenantId<I::Tenant> {
        self.actors.tenant()
    }

    /// Get the list of actors involved in the request.
    ///
    /// # Returns
    /// An reference to an [`ActorChain`].
    pub fn actors(&self) -> &ActorChain<I> {
        &self.actors
    }

    /// Returns the subject on whose behalf the request is performed.
    ///
    /// # Returns
    /// A reference to a [`SubjectRef`].
    pub fn subject(&self) -> &SubjectRef<I> {
        self.actors.subject()
    }

    /// Gets the action that must be performed on the resource.
    ///
    /// # Returns
    /// A reference to the action of the request.
    pub fn action(&self) -> &I::Action {
        &self.action
    }

    /// Gets the resource on which the action must be made.
    ///
    /// # Returns
    /// A reference to a [`ResourceRef`].
    pub fn resource(&self) -> &ResourceRef<I> {
        &self.resource
    }

    /// Gets the attributes context attached to the request.
    ///
    /// # Returns
    /// An array of attribute tuples.
    pub fn context(&self) -> &[(AttributeCategory, AttributeName, AttributeValue)] {
        &self.context
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use miam_core::{AttributeName, AttributeValue, ResourceId, StringIds, SubjectId, TenantId};

    #[test]
    fn build_a_auth_request() {
        let tenant_id = TenantId::new("tenant".to_string()).expect("valid tenant ID");
        let subject_id = SubjectId::new("subject".to_string()).expect("valid subject ID");
        let subject: SubjectRef<StringIds> = SubjectRef::new_user(tenant_id.clone(), subject_id);
        let actors = ActorChain::solo(subject.clone());
        let action = "authz.login".to_string();
        let resource_id = ResourceId::new("resource".to_string()).expect("valid resource ID");
        let resource_type = "document".to_string();
        let resource: ResourceRef<StringIds> =
            ResourceRef::new(tenant_id.clone(), resource_id, resource_type);
        let context = vec![
            (
                AttributeCategory::Subject,
                AttributeName::new("other-subject").expect("valid attribute name"),
                AttributeValue::String("other-subject".to_string()),
            ),
            (
                AttributeCategory::Environment,
                AttributeName::new("env").expect("valid attribute name"),
                AttributeValue::String("env".to_string()),
            ),
        ];

        let r = AuthorizationRequest::new(
            actors.clone(),
            action.clone(),
            resource.clone(),
            context.clone(),
        )
        .expect("valid request");

        assert_eq!(r.tenant(), &tenant_id);
        assert_eq!(r.actors(), &actors);
        assert_eq!(r.subject(), &subject);
        assert_eq!(r.action(), &action);
        assert_eq!(r.resource(), &resource);
        assert_eq!(r.context(), &context);
    }

    #[test]
    fn build_a_auth_request_for_subject() {
        let tenant_id = TenantId::new("tenant".to_string()).expect("valid tenant ID");
        let subject_id = SubjectId::new("subject".to_string()).expect("valid subject ID");
        let subject: SubjectRef<StringIds> = SubjectRef::new_user(tenant_id.clone(), subject_id);
        let action = "authz.login".to_string();
        let resource_id = ResourceId::new("resource".to_string()).expect("valid resource ID");
        let resource_type = "document".to_string();
        let resource: ResourceRef<StringIds> =
            ResourceRef::new(tenant_id.clone(), resource_id, resource_type);

        let r =
            AuthorizationRequest::for_subject(subject.clone(), action.clone(), resource.clone())
                .expect("valid request");

        assert_eq!(r.tenant(), &tenant_id);
        assert!(r.actors().actors().is_empty());
        assert_eq!(r.subject(), &subject);
        assert_eq!(r.action(), &action);
        assert_eq!(r.resource(), &resource);
        assert!(r.context().is_empty());
    }

    #[test]
    fn cross_tenant_errors() {
        let tenant_id = TenantId::new("tenant".to_string()).expect("valid tenant ID");
        let other_tenant_id = TenantId::new("other-tenant".to_string()).expect("valid tenant ID");
        let subject_id = SubjectId::new("subject".to_string()).expect("valid subject ID");
        let subject: SubjectRef<StringIds> = SubjectRef::new_user(tenant_id.clone(), subject_id);
        let actors = ActorChain::solo(subject.clone());
        let action = "authz.login".to_string();
        let resource_id = ResourceId::new("resource".to_string()).expect("valid resource ID");
        let resource_type = "document".to_string();
        let resource: ResourceRef<StringIds> =
            ResourceRef::new(other_tenant_id.clone(), resource_id, resource_type);

        let r =
            AuthorizationRequest::new(actors.clone(), action.clone(), resource.clone(), Vec::new());
        assert!(matches!(r, Err(AuthorizationError::TenantMismatch)));

        let r =
            AuthorizationRequest::for_subject(subject.clone(), action.clone(), resource.clone());
        assert!(matches!(r, Err(AuthorizationError::TenantMismatch)));
    }
}
