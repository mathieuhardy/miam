//! Structures related to actors of a request.

use crate::{IdFamily, SubjectRef, TenantId};

/// Maximum number of actors allowed in an [`ActorChain`].
pub const MAX_ACTOR_CHAIN_DEPTH: usize = 4;

/// Error related to [`ActorChain`].
#[derive(Debug, thiserror::Error)]
pub enum ActorChainError {
    /// More than one tenant involved in the request.
    #[error("more than one tenant involved")]
    TenantMismatch,

    /// No actors provided: use [`ActorChain::solo()`].
    #[error("no actors provided")]
    NoActors,

    /// An actor appears more than once, or repeats the subject.
    #[error("a subject is duplicated in the chain")]
    RepeatedActor,

    /// Chain holds more than [`MAX_ACTOR_CHAIN_DEPTH`] actors.
    #[error("actor chain deeper than {MAX_ACTOR_CHAIN_DEPTH}")]
    MaxDepthExceeded,
}

/// The subject on whose behalf a request is made, and the ordered list of actors acting for it,
/// closest actor first (delegation, token exchange, support impersonation).
/// Construction refuses chains that cross tenants, repeat a party or exceed the maximum depth, so
/// every chain held by the program is well formed.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ActorChain<I>
where
    I: IdFamily,
{
    /// The subject on whose behalf a request is made.
    subject: SubjectRef<I>,

    /// The list of actors acting for it.
    actors: Vec<SubjectRef<I>>,
}

impl<I> ActorChain<I>
where
    I: IdFamily,
{
    /// Builds a new [`ActorChain`].
    ///
    /// # Arguments
    /// * `subject` - Subject on whose behalf a request is made.
    /// * `actors` - List of actors acting for it (closest first).
    ///
    /// # Errors
    /// Returns an [`ActorChainError`] when `actors` is empty, when any actor belongs to another
    /// tenant, when the subject or an actor appears twice, or when the chain holds more than
    /// [`MAX_ACTOR_CHAIN_DEPTH`] actors.
    pub fn new(
        subject: SubjectRef<I>,
        actors: Vec<SubjectRef<I>>,
    ) -> Result<Self, ActorChainError> {
        if actors.is_empty() {
            return Err(ActorChainError::NoActors);
        }

        if actors.len() > MAX_ACTOR_CHAIN_DEPTH {
            return Err(ActorChainError::MaxDepthExceeded);
        }

        if actors.iter().any(|a| a.tenant != subject.tenant) {
            return Err(ActorChainError::TenantMismatch);
        }

        for (i, actor) in actors.iter().enumerate() {
            if actor == &subject || actors.iter().skip(i + 1).any(|a| a == actor) {
                return Err(ActorChainError::RepeatedActor);
            }
        }

        Ok(Self { subject, actors })
    }

    /// Shortcut when there is no delegation.
    ///
    /// # Arguments
    /// * `subject` - Subject on whose behalf a request is made.
    pub fn solo(subject: SubjectRef<I>) -> Self {
        Self {
            subject,
            actors: Vec::new(),
        }
    }

    /// Returns the tenant identifier.
    ///
    /// # Returns
    /// A reference to a [`TenantId`].
    pub fn tenant(&self) -> &TenantId<I::Tenant> {
        &self.subject.tenant
    }

    /// Returns the subject of the actor chain.
    ///
    /// # Returns
    /// A reference to a [`SubjectRef`].
    pub fn subject(&self) -> &SubjectRef<I> {
        &self.subject
    }

    /// Returns the list of actors of the actor chain.
    ///
    /// # Returns
    /// An array of [`SubjectRef`].
    pub fn actors(&self) -> &[SubjectRef<I>] {
        &self.actors
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::{StringIds, SubjectId};

    fn user(tenant: &str, id: &str) -> SubjectRef<StringIds> {
        let tenant = TenantId::new(tenant.to_string()).expect("valid tenant ID");
        let id = SubjectId::new(id.to_string()).expect("valid subject ID");
        SubjectRef::new_user(tenant, id)
    }

    #[test]
    fn builds_a_solo_chain() {
        let subject = user("tenant", "subject");

        let chain = ActorChain::solo(subject.clone());
        assert_eq!(chain.tenant(), &subject.tenant);
        assert_eq!(chain.subject(), &subject);
        assert!(chain.actors().is_empty());
    }

    #[test]
    fn builds_a_valid_chain() {
        let subject = user("tenant", "subject-1");
        let actor_1 = user("tenant", "subject-2");
        let actor_2 = user("tenant", "subject-3");
        let actor_3 = user("tenant", "subject-4");

        let chain = ActorChain::new(
            subject.clone(),
            vec![actor_1.clone(), actor_2.clone(), actor_3.clone()],
        )
        .expect("valid chain");

        assert_eq!(chain.tenant(), &subject.tenant);
        assert_eq!(chain.subject(), &subject);
        assert_eq!(chain.actors(), &[actor_1, actor_2, actor_3]);
    }

    #[test]
    fn new_rejects_empty_actors() {
        let subject = user("tenant", "subject");

        let chain = ActorChain::new(subject, Vec::new());
        assert!(matches!(chain, Err(ActorChainError::NoActors)));
    }

    #[test]
    fn new_rejects_chain_beyond_max_depth() {
        let subject = user("tenant", "subject");
        let actors = (1..=MAX_ACTOR_CHAIN_DEPTH + 1)
            .map(|i| user("tenant", &format!("actor-{i}")))
            .collect();

        let chain = ActorChain::new(subject, actors);
        assert!(matches!(chain, Err(ActorChainError::MaxDepthExceeded)));
    }

    #[test]
    fn new_rejects_cross_tenant_actor() {
        let subject = user("tenant", "subject");
        let other = user("other-tenant", "actor");

        let chain = ActorChain::new(subject, vec![other]);
        assert!(matches!(chain, Err(ActorChainError::TenantMismatch)));
    }

    #[test]
    fn new_rejects_actor_equal_to_subject() {
        let subject = user("tenant", "subject");

        let chain = ActorChain::new(subject.clone(), vec![subject]);
        assert!(matches!(chain, Err(ActorChainError::RepeatedActor)));
    }

    #[test]
    fn new_rejects_duplicated_actors() {
        let subject = user("tenant", "subject");
        let actor = user("tenant", "actor");

        let chain = ActorChain::new(subject, vec![actor.clone(), actor]);
        assert!(matches!(chain, Err(ActorChainError::RepeatedActor)));
    }
}
