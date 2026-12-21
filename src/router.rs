use crate::identity::{
    authorize, verify_scope, Action, ActorId, AuthError, Decision, MembershipStore, ProjectId,
    ReleaseId, ScopedCache,
};

const DATA: &str = include_str!("../examples/knowledge.tsv");

/// Filters active fixture knowledge by project, release, and normalized query.
pub fn route(project: &str, release: &str, query: &str) -> Result<Option<String>, String> {
    let normalized = query.to_lowercase();
    let feature = match normalized.trim() {
        "login" | "đăng nhập" | "kiểm thử đăng nhập" | "sign in" => "login",
        _ => return Ok(None),
    };
    let mut has_rule = false;
    let mut results = Vec::new();
    for (index, row) in DATA.lines().enumerate().skip(1) {
        let fields: Vec<_> = row.split('\t').collect();
        if fields.len() != 8 || fields.iter().any(|field| field.trim().is_empty()) {
            return Err(format!("Invalid record at line {}", index + 1));
        }
        if fields[0] == project
            && fields[1] == release
            && fields[2] == feature
            && fields[5] == "active"
        {
            has_rule |= fields[4] == "rule";
            results.push(format!(
                "{} {} [{}] {}",
                fields[3], fields[4], fields[6], fields[7]
            ));
        }
    }
    Ok(has_rule.then(|| results.join("\n")))
}

/// Authorizes workspace source access before routing any knowledge query.
pub fn route_authorized(
    store: &dyn MembershipStore,
    actor: &ActorId,
    project: &ProjectId,
    release: &ReleaseId,
    query: &str,
) -> Result<Decision<String>, AuthError> {
    let scope = authorize(store, actor, project, Action::ReadSource)?;
    match route(scope.project_id().as_str(), release.as_str(), query) {
        Ok(Some(context)) => {
            verify_scope(store, &scope)?;
            Ok(Decision::Ready(context))
        }
        Ok(None) => {
            verify_scope(store, &scope)?;
            Ok(Decision::Blocked {
                reason: "no active rule for this scope".to_owned(),
            })
        }
        Err(message) => Err(AuthError::Infrastructure(message)),
    }
}

/// Routes a query through a revision-partitioned cache, enforcing authorization on every read.
pub fn route_cached(
    store: &dyn MembershipStore,
    cache: &mut ScopedCache<String>,
    actor: &ActorId,
    project: &ProjectId,
    release: &ReleaseId,
    query: &str,
) -> Result<Decision<String>, AuthError> {
    let scope = authorize(store, actor, project, Action::ReadSource)?;
    if let Some(hit) = cache.get(store, &scope, release, query)? {
        verify_scope(store, &scope)?;
        return Ok(Decision::Ready(hit.clone()));
    }
    match route(scope.project_id().as_str(), release.as_str(), query) {
        Ok(Some(context)) => {
            cache.insert(store, &scope, release, query, context.clone())?;
            verify_scope(store, &scope)?;
            Ok(Decision::Ready(context))
        }
        Ok(None) => {
            verify_scope(store, &scope)?;
            Ok(Decision::Blocked {
                reason: "no active rule for this scope".to_owned(),
            })
        }
        Err(message) => Err(AuthError::Infrastructure(message)),
    }
}
