use std::cell::Cell;

use virtual_qa::identity::{
    authorize, fetch_artifact, fetch_artifact_with_scope, verify_scope, Action, ActorId,
    ArtifactId, ArtifactStore, AuthError, Decision, DenialReason, InMemoryArtifactStore,
    InMemoryWorkspaceStore, Membership, MembershipStore, ProjectId, ReleaseId, Role, RunId,
    ScopedCache,
};
use virtual_qa::router::{route_authorized, route_cached};

struct Fixture {
    workspaces: InMemoryWorkspaceStore,
    artifacts: InMemoryArtifactStore,
    demo_a: ProjectId,
    demo_b: ProjectId,
    r1: ReleaseId,
    r2: ReleaseId,
    qa_a: ActorId,
    qa_b: ActorId,
    qa_lead_a: ActorId,
    po_a: ActorId,
    admin_a: ActorId,
    qa_no_art: ActorId,
    art_a: ArtifactId,
    art_b: ArtifactId,
}

fn setup() -> Fixture {
    let mut workspaces = InMemoryWorkspaceStore::new();
    let demo_a = ProjectId::new("DEMO_A").unwrap();
    let demo_b = ProjectId::new("DEMO_B").unwrap();
    workspaces.register_project(demo_a.clone()).unwrap();
    workspaces.register_project(demo_b.clone()).unwrap();

    let qa_a = ActorId::new("qa-a").unwrap();
    let qa_b = ActorId::new("qa-b").unwrap();
    let qa_lead_a = ActorId::new("qa-lead-a").unwrap();
    let po_a = ActorId::new("po-a").unwrap();
    let admin_a = ActorId::new("admin-a").unwrap();
    let qa_no_art = ActorId::new("qa-no-art").unwrap();

    workspaces
        .grant_membership(demo_a.clone(), qa_a.clone(), Role::Qa, true, true)
        .unwrap();
    workspaces
        .grant_membership(demo_b.clone(), qa_b.clone(), Role::Qa, true, true)
        .unwrap();
    workspaces
        .grant_membership(demo_a.clone(), qa_lead_a.clone(), Role::QaLead, true, true)
        .unwrap();
    workspaces
        .grant_membership(demo_a.clone(), po_a.clone(), Role::Po, true, false)
        .unwrap();
    workspaces
        .grant_membership(demo_a.clone(), admin_a.clone(), Role::Admin, false, false)
        .unwrap();
    workspaces
        .grant_membership(demo_a.clone(), qa_no_art.clone(), Role::Qa, true, false)
        .unwrap();

    let art_a = ArtifactId::new("art-a-1").unwrap();
    let art_b = ArtifactId::new("art-b-1").unwrap();
    let mut artifacts = InMemoryArtifactStore::new();
    artifacts.put(demo_a.clone(), art_a.clone(), b"fixture-image-a".to_vec());
    artifacts.put(demo_b.clone(), art_b.clone(), b"fixture-image-b".to_vec());

    Fixture {
        workspaces,
        artifacts,
        demo_a,
        demo_b,
        r1: ReleaseId::new("r1").unwrap(),
        r2: ReleaseId::new("r2").unwrap(),
        qa_a,
        qa_b,
        qa_lead_a,
        po_a,
        admin_a,
        qa_no_art,
        art_a,
        art_b,
    }
}

struct SpyArtifactStore<'a> {
    inner: &'a InMemoryArtifactStore,
    calls: Cell<usize>,
}

impl ArtifactStore for SpyArtifactStore<'_> {
    fn read_artifact(
        &self,
        scope: &virtual_qa::identity::Scope,
        artifact_id: &ArtifactId,
    ) -> Result<Option<Vec<u8>>, AuthError> {
        self.calls.set(self.calls.get() + 1);
        self.inner.read_artifact(scope, artifact_id)
    }
}

struct FailingMembershipStore;

impl MembershipStore for FailingMembershipStore {
    fn workspace_revision(&self, _project: &ProjectId) -> Result<Option<u64>, AuthError> {
        Err(AuthError::Infrastructure("store unavailable".to_owned()))
    }

    fn get_membership(
        &self,
        _project: &ProjectId,
        _actor: &ActorId,
    ) -> Result<Option<Membership>, AuthError> {
        Err(AuthError::Infrastructure("store unavailable".to_owned()))
    }
}

#[test]
fn id_types_reject_blank_and_padded_values() {
    assert!(matches!(ActorId::new(""), Err(AuthError::InvalidInput(_))));
    assert!(matches!(
        ProjectId::new("   "),
        Err(AuthError::InvalidInput(_))
    ));
    assert!(matches!(
        ReleaseId::new(" r1"),
        Err(AuthError::InvalidInput(_))
    ));
    assert!(matches!(RunId::new("run "), Err(AuthError::InvalidInput(_))));
    assert!(matches!(
        ArtifactId::new("\t"),
        Err(AuthError::InvalidInput(_))
    ));
}

#[test]
fn at01_cross_workspace_query_and_warm_cache_are_denied_without_leakage() {
    let f = setup();
    let mut cache = ScopedCache::new();

    // Both DEMO_A and DEMO_B define feature "login" on release r1.
    let a = route_cached(&f.workspaces, &mut cache, &f.qa_a, &f.demo_a, &f.r1, "login").unwrap();
    let b = route_cached(&f.workspaces, &mut cache, &f.qa_b, &f.demo_b, &f.r1, "login").unwrap();
    match a {
        Decision::Ready(text) => {
            assert!(text.contains("fixture-a#1"));
            assert!(!text.contains("fixture-b#1"));
        }
        other => panic!("expected Ready for DEMO_A, got {other:?}"),
    }
    match b {
        Decision::Ready(text) => {
            assert!(text.contains("fixture-b#1"));
            assert!(!text.contains("fixture-a#1"));
        }
        other => panic!("expected Ready for DEMO_B, got {other:?}"),
    }

    // DEMO_A QA querying DEMO_B (even with warm cache) is denied with no DEMO_B content leaked.
    let err = route_cached(&f.workspaces, &mut cache, &f.qa_a, &f.demo_b, &f.r1, "login")
        .unwrap_err();
    assert_eq!(err, AuthError::Denied(DenialReason::NotMember));
    let rendered = err.to_string();
    assert!(!rendered.contains("fixture-b#1"));
    assert!(!rendered.contains("Access denied"));

    // Direct cache read is also blocked before lookup.
    assert_eq!(
        cache.get_for_actor(&f.workspaces, &f.qa_a, &f.demo_b, &f.r1, "login"),
        Err(AuthError::Denied(DenialReason::NotMember))
    );

    // Authorized scope with no active rule returns Decision::Blocked.
    assert_eq!(
        route_authorized(&f.workspaces, &f.qa_a, &f.demo_a, &f.r2, "login").unwrap(),
        Decision::Blocked {
            reason: "no active rule for this scope".to_owned(),
        }
    );
}

#[test]
fn at01_artifact_access_checks_workspace_and_separate_permission_before_store() {
    let f = setup();
    let spy = SpyArtifactStore {
        inner: &f.artifacts,
        calls: Cell::new(0),
    };

    // Allowed read in own workspace.
    let data = fetch_artifact(&f.workspaces, &spy, &f.qa_a, &f.demo_a, &f.art_a).unwrap();
    assert_eq!(data.as_deref(), Some(b"fixture-image-a".as_slice()));
    assert_eq!(spy.calls.get(), 1);

    // Cross-workspace artifact read is blocked before hitting the store.
    assert_eq!(
        fetch_artifact(&f.workspaces, &spy, &f.qa_a, &f.demo_b, &f.art_b),
        Err(AuthError::Denied(DenialReason::NotMember))
    );
    assert_eq!(spy.calls.get(), 1);

    // Missing separate artifact permission is blocked before hitting the store.
    assert_eq!(
        fetch_artifact(&f.workspaces, &spy, &f.qa_no_art, &f.demo_a, &f.art_a),
        Err(AuthError::Denied(DenialReason::MissingArtifactPermission))
    );
    assert_eq!(spy.calls.get(), 1);

    // ReadSource scope cannot be reused to read artifacts.
    let read_source_scope = authorize(&f.workspaces, &f.qa_a, &f.demo_a, Action::ReadSource).unwrap();
    assert_eq!(
        fetch_artifact_with_scope(&f.workspaces, &spy, &read_source_scope, &f.art_a),
        Err(AuthError::Denied(DenialReason::MissingArtifactPermission))
    );
    assert_eq!(spy.calls.get(), 1);
}

#[test]
fn at01_revocation_mid_session_invalidates_scope_cache_and_artifact_reads() {
    let mut f = setup();
    let mut cache = ScopedCache::new();
    let spy = SpyArtifactStore {
        inner: &f.artifacts,
        calls: Cell::new(0),
    };

    let old_source_scope =
        authorize(&f.workspaces, &f.qa_a, &f.demo_a, Action::ReadSource).unwrap();
    let old_art_scope =
        authorize(&f.workspaces, &f.qa_a, &f.demo_a, Action::ReadArtifact).unwrap();

    // Warm cache before revocation.
    cache
        .insert(
            &f.workspaces,
            &old_source_scope,
            &f.r1,
            "login",
            "cached-demo-a".to_owned(),
        )
        .unwrap();
    assert_eq!(
        cache
            .get(&f.workspaces, &old_source_scope, &f.r1, "login")
            .unwrap()
            .map(String::as_str),
        Some("cached-demo-a")
    );

    // Revoke membership mid-session.
    let revoked = f.workspaces.revoke_membership(&f.demo_a, &f.qa_a).unwrap();
    assert!(!revoked.active);
    assert!(revoked.revision > old_source_scope.membership_revision());

    // Immediately reject stale scope, warm cache, new query, and artifact fetch.
    assert_eq!(
        verify_scope(&f.workspaces, &old_source_scope),
        Err(AuthError::Denied(DenialReason::Revoked))
    );
    assert_eq!(
        cache.get(&f.workspaces, &old_source_scope, &f.r1, "login"),
        Err(AuthError::Denied(DenialReason::Revoked))
    );
    assert_eq!(
        route_cached(&f.workspaces, &mut cache, &f.qa_a, &f.demo_a, &f.r1, "login"),
        Err(AuthError::Denied(DenialReason::Revoked))
    );
    assert_eq!(
        fetch_artifact_with_scope(&f.workspaces, &spy, &old_art_scope, &f.art_a),
        Err(AuthError::Denied(DenialReason::Revoked))
    );
    assert_eq!(spy.calls.get(), 0);

    // Re-granting issues a higher revision; the old scope stays rejected.
    f.workspaces
        .grant_membership(f.demo_a.clone(), f.qa_a.clone(), Role::Qa, true, true)
        .unwrap();
    assert_eq!(
        verify_scope(&f.workspaces, &old_source_scope),
        Err(AuthError::Denied(DenialReason::StaleRevision))
    );
    assert_eq!(
        cache.get(&f.workspaces, &old_source_scope, &f.r1, "login"),
        Err(AuthError::Denied(DenialReason::StaleRevision))
    );
    // Fresh authorization succeeds with no stale cache hit.
    assert_eq!(
        cache
            .get_for_actor(&f.workspaces, &f.qa_a, &f.demo_a, &f.r1, "login")
            .unwrap(),
        None
    );
}

#[test]
fn role_matrix_matches_security_policy() {
    let f = setup();

    // QA can create plans, run tests, and cancel own run, but cannot approve or manage.
    assert!(authorize(&f.workspaces, &f.qa_a, &f.demo_a, Action::CreatePlan).is_ok());
    assert!(authorize(&f.workspaces, &f.qa_a, &f.demo_a, Action::RunTest).is_ok());
    assert!(authorize(&f.workspaces, &f.qa_a, &f.demo_a, Action::CancelOwnRun).is_ok());
    assert_eq!(
        authorize(&f.workspaces, &f.qa_a, &f.demo_a, Action::ApprovePlan),
        Err(AuthError::Denied(DenialReason::MissingActionPermission))
    );
    assert_eq!(
        authorize(&f.workspaces, &f.qa_a, &f.demo_a, Action::ConfirmRule),
        Err(AuthError::Denied(DenialReason::MissingActionPermission))
    );
    assert_eq!(
        authorize(&f.workspaces, &f.qa_a, &f.demo_a, Action::ManageWorkspace),
        Err(AuthError::Denied(DenialReason::MissingActionPermission))
    );

    // QA Lead approves plans/skills and cancels scoped runs.
    assert!(authorize(&f.workspaces, &f.qa_lead_a, &f.demo_a, Action::ApprovePlan).is_ok());
    assert!(authorize(&f.workspaces, &f.qa_lead_a, &f.demo_a, Action::ApproveSkill).is_ok());
    assert!(authorize(&f.workspaces, &f.qa_lead_a, &f.demo_a, Action::CancelScopedRun).is_ok());
    assert_eq!(
        authorize(&f.workspaces, &f.qa_lead_a, &f.demo_a, Action::ConfirmRule),
        Err(AuthError::Denied(DenialReason::MissingActionPermission))
    );

    // PO confirms business rules but cannot create plans or run tests.
    assert!(authorize(&f.workspaces, &f.po_a, &f.demo_a, Action::ConfirmRule).is_ok());
    assert_eq!(
        authorize(&f.workspaces, &f.po_a, &f.demo_a, Action::CreatePlan),
        Err(AuthError::Denied(DenialReason::MissingActionPermission))
    );
    assert_eq!(
        authorize(&f.workspaces, &f.po_a, &f.demo_a, Action::RunTest),
        Err(AuthError::Denied(DenialReason::MissingActionPermission))
    );

    // Admin manages workspaces and emergency cancels, but lacks default source/artifact read.
    assert!(authorize(&f.workspaces, &f.admin_a, &f.demo_a, Action::ManageWorkspace).is_ok());
    assert!(authorize(&f.workspaces, &f.admin_a, &f.demo_a, Action::EmergencyCancel).is_ok());
    assert_eq!(
        authorize(&f.workspaces, &f.admin_a, &f.demo_a, Action::ReadSource),
        Err(AuthError::Denied(DenialReason::MissingSourcePermission))
    );
    assert_eq!(
        authorize(&f.workspaces, &f.admin_a, &f.demo_a, Action::ReadArtifact),
        Err(AuthError::Denied(DenialReason::MissingArtifactPermission))
    );

    // Unknown workspace always fails closed.
    let unknown = ProjectId::new("OTHER").unwrap();
    assert_eq!(
        authorize(&f.workspaces, &f.qa_a, &unknown, Action::ReadSource),
        Err(AuthError::Denied(DenialReason::UnknownProject))
    );
}

#[test]
fn infrastructure_error_is_distinct_from_authorization_denial() {
    let failing = FailingMembershipStore;
    let actor = ActorId::new("qa-a").unwrap();
    let project = ProjectId::new("DEMO_A").unwrap();
    let release = ReleaseId::new("r1").unwrap();

    let err = route_authorized(&failing, &actor, &project, &release, "login").unwrap_err();
    assert!(matches!(err, AuthError::Infrastructure(_)));
}
