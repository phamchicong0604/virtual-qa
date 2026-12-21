PRAGMA foreign_keys=ON;
BEGIN;
CREATE TABLE project(project_id TEXT PRIMARY KEY NOT NULL, revision INTEGER NOT NULL DEFAULT 1);
CREATE TABLE membership(
 project_id TEXT NOT NULL REFERENCES project, actor_id TEXT NOT NULL,
 role TEXT NOT NULL, revision INTEGER NOT NULL, PRIMARY KEY(project_id,actor_id));
CREATE TABLE document(
 project_id TEXT NOT NULL REFERENCES project, doc_id TEXT NOT NULL, version INTEGER NOT NULL,
 digest TEXT NOT NULL, locator TEXT NOT NULL,
 PRIMARY KEY(project_id,doc_id,version), UNIQUE(project_id,digest));
CREATE TABLE node(
 project_id TEXT NOT NULL, node_id TEXT NOT NULL, version INTEGER NOT NULL,
 doc_id TEXT NOT NULL, doc_version INTEGER NOT NULL, source_ref TEXT NOT NULL,
 kind TEXT NOT NULL, text TEXT NOT NULL, release TEXT NOT NULL, approved_by TEXT,
 status TEXT NOT NULL CHECK(status IN ('draft','verified','approved','active','retired','rejected')),
 CHECK(status!='active' OR length(trim(coalesce(approved_by,'')))>0),
 PRIMARY KEY(project_id,node_id,version),
 FOREIGN KEY(project_id,doc_id,doc_version) REFERENCES document);
CREATE INDEX lookup ON node(project_id,release,status,kind);
CREATE TABLE edge(
 project_id TEXT NOT NULL, from_id TEXT NOT NULL, from_version INTEGER NOT NULL,
 relation TEXT NOT NULL, to_id TEXT NOT NULL, to_version INTEGER NOT NULL, source_ref TEXT NOT NULL,
 PRIMARY KEY(project_id,from_id,from_version,relation,to_id,to_version),
 FOREIGN KEY(project_id,from_id,from_version) REFERENCES node,
 FOREIGN KEY(project_id,to_id,to_version) REFERENCES node);
CREATE INDEX impact ON edge(project_id,to_id,to_version);
CREATE TABLE skill(
 project_id TEXT NOT NULL REFERENCES project, scope TEXT NOT NULL, skill_id TEXT NOT NULL,
 version INTEGER NOT NULL, trigger_json TEXT NOT NULL, checks TEXT NOT NULL, policy TEXT NOT NULL,
 evaluation_ref TEXT, PRIMARY KEY(project_id,scope,skill_id,version));
CREATE TABLE proposal(
 project_id TEXT NOT NULL REFERENCES project, proposal_id TEXT NOT NULL, base_version INTEGER NOT NULL,
 delta TEXT NOT NULL, evidence TEXT NOT NULL, author TEXT NOT NULL, reviewer TEXT, state TEXT NOT NULL,
 CHECK(author!=reviewer), PRIMARY KEY(project_id,proposal_id));
CREATE TABLE plan(
 project_id TEXT NOT NULL REFERENCES project, plan_id TEXT NOT NULL, version INTEGER NOT NULL,
 context_hash TEXT NOT NULL, cases TEXT NOT NULL, approvals TEXT NOT NULL,
 PRIMARY KEY(project_id,plan_id,version));
CREATE TABLE run(
 project_id TEXT NOT NULL, run_id TEXT NOT NULL, plan_id TEXT NOT NULL, plan_version INTEGER NOT NULL,
 vm_image_digest TEXT NOT NULL, state TEXT NOT NULL, deadline TEXT NOT NULL, actor_id TEXT NOT NULL,
 request_key TEXT NOT NULL, payload_hash TEXT NOT NULL,
 PRIMARY KEY(project_id,run_id), UNIQUE(project_id,actor_id,request_key),
 FOREIGN KEY(project_id,plan_id,plan_version) REFERENCES plan);
CREATE INDEX queue ON run(project_id,state,deadline);
CREATE TABLE event(
 project_id TEXT NOT NULL, run_id TEXT NOT NULL, sequence INTEGER NOT NULL,
 at TEXT NOT NULL, kind TEXT NOT NULL, redacted_payload TEXT NOT NULL,
 PRIMARY KEY(project_id,run_id,sequence), FOREIGN KEY(project_id,run_id) REFERENCES run);
CREATE TABLE artifact(
 project_id TEXT NOT NULL, run_id TEXT NOT NULL, artifact_id TEXT NOT NULL,
 digest TEXT NOT NULL, path TEXT NOT NULL, expires_at TEXT NOT NULL,
 PRIMARY KEY(project_id,run_id,artifact_id), FOREIGN KEY(project_id,run_id) REFERENCES run);
PRAGMA user_version=1;
COMMIT;
