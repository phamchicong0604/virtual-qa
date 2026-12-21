use std::collections::BTreeMap;
use std::error::Error;
use std::fmt;

/// Domain decision outcome following docs/20-rust.md.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Decision<T> {
    Ready(T),
    Clarify(Vec<String>),
    Blocked { reason: String },
}

fn validate_id(kind: &str, value: &str) -> Result<String, AuthError> {
    if value.trim().is_empty() || value.trim() != value {
        return Err(AuthError::InvalidInput(format!(
            "{kind} must be non-empty without surrounding whitespace"
        )));
    }
    Ok(value.to_owned())
}

macro_rules! id_type {
    ($name:ident, $label:literal) => {
        #[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub struct $name(String);

        impl $name {
            pub fn new(value: &str) -> Result<Self, AuthError> {
                validate_id($label, value).map(Self)
            }

            pub fn as_str(&self) -> &str {
                &self.0
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(&self.0)
            }
        }
    };
}

id_type!(ActorId, "actor_id");
id_type!(ProjectId, "project_id");
id_type!(ReleaseId, "release_id");
id_type!(RunId, "run_id");
id_type!(ArtifactId, "artifact_id");

/// Workspace roles aligned with the authorization matrix in docs/18-security.md.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    Qa,
    QaLead,
    Po,
    Admin,
}

/// Protected actions aligned with docs/18-security.md.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    ReadSource,
    ReadArtifact,
    CreatePlan,
    RunTest,
    ApprovePlan,
    ApproveSkill,
    ConfirmRule,
    ManageWorkspace,
    CancelOwnRun,
    CancelScopedRun,
    EmergencyCancel,
}

/// Membership record binding an actor to a workspace with explicit revision.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Membership {
    pub project_id: ProjectId,
    pub actor_id: ActorId,
    pub role: Role,
    pub can_read_source: bool,
    pub can_read_artifact: bool,
    pub revision: u64,
    pub active: bool,
}

impl Membership {
    pub fn allows(&self, action: Action) -> Result<(), DenialReason> {
        if !self.active {
            return Err(DenialReason::Revoked);
        }
        match action {
            Action::ReadSource => {
                if self.can_read_source {
                    Ok(())
                } else {
                    Err(DenialReason::MissingSourcePermission)
                }
            }
            Action::ReadArtifact => {
                if self.can_read_artifact {
                    Ok(())
                } else {
                    Err(DenialReason::MissingArtifactPermission)
                }
            }
            Action::CreatePlan | Action::RunTest | Action::CancelOwnRun => match self.role {
                Role::Qa | Role::QaLead => Ok(()),
                Role::Po | Role::Admin => Err(DenialReason::MissingActionPermission),
            },
            Action::ApprovePlan | Action::ApproveSkill | Action::CancelScopedRun => {
                match self.role {
                    Role::QaLead => Ok(()),
                    Role::Qa | Role::Po | Role::Admin => Err(DenialReason::MissingActionPermission),
                }
            }
            Action::ConfirmRule => match self.role {
                Role::Po => Ok(()),
                Role::Qa | Role::QaLead | Role::Admin => Err(DenialReason::MissingActionPermission),
            },
            Action::ManageWorkspace | Action::EmergencyCancel => match self.role {
                Role::Admin => Ok(()),
                Role::Qa | Role::QaLead | Role::Po => Err(DenialReason::MissingActionPermission),
            },
        }
    }
}

/// Specific authorization denial reasons without exposing workspace data.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DenialReason {
    UnknownProject,
    NotMember,
    Revoked,
    MissingSourcePermission,
    MissingArtifactPermission,
    MissingActionPermission,
    StaleRevision,
}

impl fmt::Display for DenialReason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let msg = match self {
            Self::UnknownProject => "access denied: unknown workspace",
            Self::NotMember => "access denied: actor is not a workspace member",
            Self::Revoked => "access denied: membership has been revoked",
            Self::MissingSourcePermission => "access denied: missing source read permission",
            Self::MissingArtifactPermission => "access denied: missing artifact read permission",
            Self::MissingActionPermission => "access denied: role cannot perform this action",
            Self::StaleRevision => "access denied: workspace or membership revision is stale",
        };
        f.write_str(msg)
    }
}

/// Distinguishes invalid input, authorization denial, and infrastructure failure.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AuthError {
    InvalidInput(String),
    Denied(DenialReason),
    Infrastructure(String),
}

impl fmt::Display for AuthError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidInput(msg) => write!(f, "invalid input: {msg}"),
            Self::Denied(reason) => write!(f, "{reason}"),
            Self::Infrastructure(msg) => write!(f, "infrastructure error: {msg}"),
        }
    }
}

impl Error for AuthError {}

/// Proof of authorization that can only be constructed by [`authorize`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Scope {
    actor_id: ActorId,
    project_id: ProjectId,
    role: Role,
    action: Action,
    membership_revision: u64,
    workspace_revision: u64,
}

impl Scope {
    pub fn actor_id(&self) -> &ActorId {
        &self.actor_id
    }

    pub fn project_id(&self) -> &ProjectId {
        &self.project_id
    }

    pub fn role(&self) -> Role {
        self.role
    }

    pub fn action(&self) -> Action {
        self.action
    }

    pub fn membership_revision(&self) -> u64 {
        self.membership_revision
    }

    pub fn workspace_revision(&self) -> u64 {
        self.workspace_revision
    }
}

/// Storage abstraction decoupling identity domain rules from persistence I/O.
pub trait MembershipStore {
    fn workspace_revision(&self, project: &ProjectId) -> Result<Option<u64>, AuthError>;

    fn get_membership(
        &self,
        project: &ProjectId,
        actor: &ActorId,
    ) -> Result<Option<Membership>, AuthError>;
}

/// In-memory workspace and membership registry for deterministic tests and demos.
#[derive(Debug, Default)]
pub struct InMemoryWorkspaceStore {
    workspace_revisions: BTreeMap<ProjectId, u64>,
    memberships: BTreeMap<(ProjectId, ActorId), Membership>,
}

impl InMemoryWorkspaceStore {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register_project(&mut self, project: ProjectId) -> Result<u64, AuthError> {
        if let Some(rev) = self.workspace_revisions.get(&project) {
            return Ok(*rev);
        }
        self.workspace_revisions.insert(project, 1);
        Ok(1)
    }

    pub fn grant_membership(
        &mut self,
        project: ProjectId,
        actor: ActorId,
        role: Role,
        can_read_source: bool,
        can_read_artifact: bool,
    ) -> Result<Membership, AuthError> {
        let next_rev = self.bump_workspace_revision(&project)?;
        let membership = Membership {
            project_id: project.clone(),
            actor_id: actor.clone(),
            role,
            can_read_source,
            can_read_artifact,
            revision: next_rev,
            active: true,
        };
        self.memberships
            .insert((project, actor), membership.clone());
        Ok(membership)
    }

    pub fn revoke_membership(
        &mut self,
        project: &ProjectId,
        actor: &ActorId,
    ) -> Result<Membership, AuthError> {
        if !self.workspace_revisions.contains_key(project) {
            return Err(AuthError::Denied(DenialReason::UnknownProject));
        }
        let key = (project.clone(), actor.clone());
        if !self.memberships.contains_key(&key) {
            return Err(AuthError::Denied(DenialReason::NotMember));
        }
        let next_rev = self.bump_workspace_revision(project)?;
        let entry = self
            .memberships
            .get_mut(&key)
            .ok_or(AuthError::Denied(DenialReason::NotMember))?;
        entry.active = false;
        entry.can_read_source = false;
        entry.can_read_artifact = false;
        entry.revision = next_rev;
        Ok(entry.clone())
    }

    fn bump_workspace_revision(&mut self, project: &ProjectId) -> Result<u64, AuthError> {
        let current = self
            .workspace_revisions
            .get(project)
            .copied()
            .ok_or(AuthError::Denied(DenialReason::UnknownProject))?;
        let next = current
            .checked_add(1)
            .ok_or_else(|| AuthError::Infrastructure("workspace revision overflow".to_owned()))?;
        self.workspace_revisions.insert(project.clone(), next);
        Ok(next)
    }
}

impl MembershipStore for InMemoryWorkspaceStore {
    fn workspace_revision(&self, project: &ProjectId) -> Result<Option<u64>, AuthError> {
        Ok(self.workspace_revisions.get(project).copied())
    }

    fn get_membership(
        &self,
        project: &ProjectId,
        actor: &ActorId,
    ) -> Result<Option<Membership>, AuthError> {
        Ok(self
            .memberships
            .get(&(project.clone(), actor.clone()))
            .cloned())
    }
}

/// Authorizes an actor to perform `action` in `project`, failing closed by default.
pub fn authorize(
    store: &dyn MembershipStore,
    actor: &ActorId,
    project: &ProjectId,
    action: Action,
) -> Result<Scope, AuthError> {
    let workspace_revision = store
        .workspace_revision(project)?
        .ok_or(AuthError::Denied(DenialReason::UnknownProject))?;
    let membership = store
        .get_membership(project, actor)?
        .ok_or(AuthError::Denied(DenialReason::NotMember))?;
    membership.allows(action).map_err(AuthError::Denied)?;
    Ok(Scope {
        actor_id: membership.actor_id,
        project_id: membership.project_id,
        role: membership.role,
        action,
        membership_revision: membership.revision,
        workspace_revision,
    })
}

/// Re-validates a previously issued scope against current store state and revisions.
pub fn verify_scope(store: &dyn MembershipStore, scope: &Scope) -> Result<(), AuthError> {
    let workspace_revision = store
        .workspace_revision(scope.project_id())?
        .ok_or(AuthError::Denied(DenialReason::UnknownProject))?;
    let membership = store
        .get_membership(scope.project_id(), scope.actor_id())?
        .ok_or(AuthError::Denied(DenialReason::NotMember))?;
    if !membership.active {
        return Err(AuthError::Denied(DenialReason::Revoked));
    }
    if membership.revision != scope.membership_revision()
        || workspace_revision != scope.workspace_revision()
    {
        return Err(AuthError::Denied(DenialReason::StaleRevision));
    }
    membership
        .allows(scope.action())
        .map_err(AuthError::Denied)
}

/// Artifact storage trait accessed only with an authorized [`Scope`].
pub trait ArtifactStore {
    fn read_artifact(
        &self,
        scope: &Scope,
        artifact_id: &ArtifactId,
    ) -> Result<Option<Vec<u8>>, AuthError>;
}

/// Authorizes artifact read permission before touching the underlying artifact store.
pub fn fetch_artifact(
    memberships: &dyn MembershipStore,
    artifacts: &dyn ArtifactStore,
    actor: &ActorId,
    project: &ProjectId,
    artifact_id: &ArtifactId,
) -> Result<Option<Vec<u8>>, AuthError> {
    let scope = authorize(memberships, actor, project, Action::ReadArtifact)?;
    artifacts.read_artifact(&scope, artifact_id)
}

/// Re-verifies an existing artifact-read scope before touching the underlying artifact store.
pub fn fetch_artifact_with_scope(
    memberships: &dyn MembershipStore,
    artifacts: &dyn ArtifactStore,
    scope: &Scope,
    artifact_id: &ArtifactId,
) -> Result<Option<Vec<u8>>, AuthError> {
    if scope.action() != Action::ReadArtifact {
        return Err(AuthError::Denied(DenialReason::MissingArtifactPermission));
    }
    verify_scope(memberships, scope)?;
    artifacts.read_artifact(scope, artifact_id)
}

/// In-memory artifact store partitioned strictly by `(ProjectId, ArtifactId)`.
#[derive(Debug, Default)]
pub struct InMemoryArtifactStore {
    items: BTreeMap<(ProjectId, ArtifactId), Vec<u8>>,
}

impl InMemoryArtifactStore {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn put(&mut self, project: ProjectId, artifact_id: ArtifactId, bytes: Vec<u8>) {
        self.items.insert((project, artifact_id), bytes);
    }
}

impl ArtifactStore for InMemoryArtifactStore {
    fn read_artifact(
        &self,
        scope: &Scope,
        artifact_id: &ArtifactId,
    ) -> Result<Option<Vec<u8>>, AuthError> {
        Ok(self
            .items
            .get(&(scope.project_id().clone(), artifact_id.clone()))
            .cloned())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct CacheKey {
    project_id: ProjectId,
    release_id: ReleaseId,
    actor_id: ActorId,
    membership_revision: u64,
    workspace_revision: u64,
    normalized_query: String,
}

impl CacheKey {
    fn from_scope(scope: &Scope, release: &ReleaseId, query: &str) -> Self {
        Self {
            project_id: scope.project_id().clone(),
            release_id: release.clone(),
            actor_id: scope.actor_id().clone(),
            membership_revision: scope.membership_revision(),
            workspace_revision: scope.workspace_revision(),
            normalized_query: query.trim().to_lowercase(),
        }
    }
}

/// Revision-partitioned cache that verifies current authorization before every read or write.
#[derive(Debug)]
pub struct ScopedCache<V> {
    entries: BTreeMap<CacheKey, V>,
}

impl<V> Default for ScopedCache<V> {
    fn default() -> Self {
        Self {
            entries: BTreeMap::new(),
        }
    }
}

impl<V> ScopedCache<V> {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn insert(
        &mut self,
        store: &dyn MembershipStore,
        scope: &Scope,
        release: &ReleaseId,
        query: &str,
        value: V,
    ) -> Result<(), AuthError> {
        if scope.action() != Action::ReadSource {
            return Err(AuthError::Denied(DenialReason::MissingSourcePermission));
        }
        verify_scope(store, scope)?;
        let key = CacheKey::from_scope(scope, release, query);
        self.entries.insert(key, value);
        Ok(())
    }

    pub fn get(
        &self,
        store: &dyn MembershipStore,
        scope: &Scope,
        release: &ReleaseId,
        query: &str,
    ) -> Result<Option<&V>, AuthError> {
        if scope.action() != Action::ReadSource {
            return Err(AuthError::Denied(DenialReason::MissingSourcePermission));
        }
        verify_scope(store, scope)?;
        let key = CacheKey::from_scope(scope, release, query);
        Ok(self.entries.get(&key))
    }

    pub fn get_for_actor(
        &self,
        store: &dyn MembershipStore,
        actor: &ActorId,
        project: &ProjectId,
        release: &ReleaseId,
        query: &str,
    ) -> Result<Option<&V>, AuthError> {
        let scope = authorize(store, actor, project, Action::ReadSource)?;
        let key = CacheKey::from_scope(&scope, release, query);
        Ok(self.entries.get(&key))
    }
}
