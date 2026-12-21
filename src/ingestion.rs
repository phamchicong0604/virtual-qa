use std::collections::BTreeMap;
use std::error::Error;
use std::fmt;

use crate::identity::{
    verify_scope, Action, AuthError, MembershipStore, ProjectId, ReleaseId, Scope,
};

/// Default upper bound (1 MiB) for staged UTF-8 documents in M0.
pub const DEFAULT_MAX_DOCUMENT_BYTES: usize = 1_048_576;

/// Validated document identifier within a workspace.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct DocumentId(String);

impl DocumentId {
    pub fn new(value: &str) -> Result<Self, IngestionError> {
        if value.trim().is_empty() || value.trim() != value {
            return Err(IngestionError::InvalidDocument(
                "doc_id must be non-empty without surrounding whitespace".to_owned(),
            ));
        }
        Ok(Self(value.to_owned()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for DocumentId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// Supported document formats in M0 per docs/13-knowledge.md.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DocumentFormat {
    Markdown,
    PlainText,
}

impl DocumentFormat {
    pub fn parse(label: &str) -> Result<Self, IngestionError> {
        match label.trim().to_lowercase().as_str() {
            "md" | "markdown" => Ok(Self::Markdown),
            "txt" | "text" | "plaintext" => Ok(Self::PlainText),
            other => Err(IngestionError::UnsupportedFormat(other.to_owned())),
        }
    }
}

/// Policy limits applied before staging a document.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IngestPolicy {
    pub max_bytes: usize,
}

impl Default for IngestPolicy {
    fn default() -> Self {
        Self {
            max_bytes: DEFAULT_MAX_DOCUMENT_BYTES,
        }
    }
}

/// Raw UTF-8 document payload submitted for staging.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DocumentInput {
    pub doc_id: DocumentId,
    pub version: u64,
    pub release: ReleaseId,
    pub format: DocumentFormat,
    pub locator: String,
    pub content: String,
}

/// Immutable pointer to a previously staged document version.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredDocumentRef {
    pub project_id: ProjectId,
    pub doc_id: DocumentId,
    pub version: u64,
    pub digest: String,
    pub locator: String,
}

/// Raw source segment preserving heading context and exact line/byte offsets.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceSegment {
    pub source_ref: String,
    pub heading: Option<String>,
    pub line_start: usize,
    pub line_end: usize,
    pub byte_start: usize,
    pub byte_end: usize,
    pub text: String,
}

/// Draft node kind extracted from source segments.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NodeKind {
    Rule,
    Workflow,
    Term,
    Unknown,
}

/// Knowledge lifecycle state; ingestion always produces [`NodeStatus::Draft`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NodeStatus {
    Draft,
    Verified,
    Approved,
    Active,
    Retired,
    Rejected,
}

/// Draft knowledge candidate derived from source text without modifying active indexes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DraftNode {
    pub project_id: ProjectId,
    pub node_id: String,
    pub doc_id: DocumentId,
    pub doc_version: u64,
    pub release: ReleaseId,
    pub source_ref: String,
    pub kind: NodeKind,
    pub status: NodeStatus,
    pub approved_by: Option<String>,
    pub text: String,
    pub warnings: Vec<String>,
}

/// Complete output of staging one document version into the draft area.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DraftBundle {
    pub document: StoredDocumentRef,
    pub release: ReleaseId,
    pub format: DocumentFormat,
    pub segments: Vec<SourceSegment>,
    pub nodes: Vec<DraftNode>,
    pub warnings: Vec<String>,
}

/// Outcome returned by [`stage`]; duplicate digests reuse the existing reference.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StageOutcome {
    Staged(DraftBundle),
    Duplicate { existing: StoredDocumentRef },
}

/// Errors separating authorization, invalid input, version conflicts, and storage failures.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IngestionError {
    Access(AuthError),
    InvalidDocument(String),
    UnsupportedFormat(String),
    VersionConflict { doc_id: DocumentId, version: u64 },
    Infrastructure(String),
}

impl fmt::Display for IngestionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Access(err) => write!(f, "{err}"),
            Self::InvalidDocument(msg) => write!(f, "invalid document: {msg}"),
            Self::UnsupportedFormat(fmt_name) => {
                write!(f, "unsupported document format: {fmt_name}")
            }
            Self::VersionConflict { doc_id, version } => {
                write!(
                    f,
                    "version conflict: {doc_id} v{version} exists with different digest"
                )
            }
            Self::Infrastructure(msg) => write!(f, "infrastructure error: {msg}"),
        }
    }
}

impl Error for IngestionError {}

/// Storage abstraction keeping document staging separate from active knowledge lookup.
pub trait DocumentStore {
    fn find_by_digest(
        &self,
        project: &ProjectId,
        digest: &str,
    ) -> Result<Option<StoredDocumentRef>, IngestionError>;

    fn find_by_doc_version(
        &self,
        project: &ProjectId,
        doc_id: &DocumentId,
        version: u64,
    ) -> Result<Option<StoredDocumentRef>, IngestionError>;

    fn save_draft(&mut self, bundle: DraftBundle) -> Result<(), IngestionError>;
}

/// In-memory draft repository partitioned strictly by `ProjectId`.
#[derive(Debug, Default)]
pub struct InMemoryDocumentStore {
    by_digest: BTreeMap<(ProjectId, String), StoredDocumentRef>,
    by_doc_version: BTreeMap<(ProjectId, DocumentId, u64), StoredDocumentRef>,
    drafts: BTreeMap<ProjectId, Vec<DraftBundle>>,
}

impl InMemoryDocumentStore {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn drafts_for_scope(
        &self,
        memberships: &dyn MembershipStore,
        scope: &Scope,
    ) -> Result<Vec<DraftBundle>, IngestionError> {
        if !matches!(scope.action(), Action::ReadSource | Action::CreatePlan) {
            return Err(IngestionError::Access(AuthError::Denied(
                crate::identity::DenialReason::MissingSourcePermission,
            )));
        }
        verify_scope(memberships, scope).map_err(IngestionError::Access)?;
        Ok(self
            .drafts
            .get(scope.project_id())
            .cloned()
            .unwrap_or_default())
    }
}

impl DocumentStore for InMemoryDocumentStore {
    fn find_by_digest(
        &self,
        project: &ProjectId,
        digest: &str,
    ) -> Result<Option<StoredDocumentRef>, IngestionError> {
        Ok(self
            .by_digest
            .get(&(project.clone(), digest.to_owned()))
            .cloned())
    }

    fn find_by_doc_version(
        &self,
        project: &ProjectId,
        doc_id: &DocumentId,
        version: u64,
    ) -> Result<Option<StoredDocumentRef>, IngestionError> {
        Ok(self
            .by_doc_version
            .get(&(project.clone(), doc_id.clone(), version))
            .cloned())
    }

    fn save_draft(&mut self, bundle: DraftBundle) -> Result<(), IngestionError> {
        let project = bundle.document.project_id.clone();
        let digest = bundle.document.digest.clone();
        let doc_id = bundle.document.doc_id.clone();
        let version = bundle.document.version;
        self.by_digest
            .insert((project.clone(), digest), bundle.document.clone());
        self.by_doc_version
            .insert((project.clone(), doc_id, version), bundle.document.clone());
        self.drafts.entry(project).or_default().push(bundle);
        Ok(())
    }
}

/// Stages a UTF-8 Markdown or plain text document as draft segments and candidate nodes.
///
/// Document text is treated strictly as inert data and never emits executable actions.
pub fn stage(
    memberships: &dyn MembershipStore,
    store: &mut dyn DocumentStore,
    scope: &Scope,
    input: &DocumentInput,
    policy: IngestPolicy,
) -> Result<StageOutcome, IngestionError> {
    if scope.action() != Action::CreatePlan {
        return Err(IngestionError::Access(AuthError::Denied(
            crate::identity::DenialReason::MissingActionPermission,
        )));
    }
    verify_scope(memberships, scope).map_err(IngestionError::Access)?;

    if input.version == 0 {
        return Err(IngestionError::InvalidDocument(
            "version must be >= 1".to_owned(),
        ));
    }
    if input.locator.trim().is_empty() {
        return Err(IngestionError::InvalidDocument(
            "locator must be non-empty".to_owned(),
        ));
    }
    if input.content.len() > policy.max_bytes {
        return Err(IngestionError::InvalidDocument(
            "document exceeds maximum allowed size".to_owned(),
        ));
    }
    if input.content.trim().is_empty() {
        return Err(IngestionError::InvalidDocument(
            "document content must be non-empty".to_owned(),
        ));
    }

    let digest = sha256_hex(input.content.as_bytes());
    if let Some(existing) = store.find_by_digest(scope.project_id(), &digest)? {
        verify_scope(memberships, scope).map_err(IngestionError::Access)?;
        return Ok(StageOutcome::Duplicate { existing });
    }
    if store
        .find_by_doc_version(scope.project_id(), &input.doc_id, input.version)?
        .is_some()
    {
        return Err(IngestionError::VersionConflict {
            doc_id: input.doc_id.clone(),
            version: input.version,
        });
    }

    let document = StoredDocumentRef {
        project_id: scope.project_id().clone(),
        doc_id: input.doc_id.clone(),
        version: input.version,
        digest,
        locator: input.locator.trim().to_owned(),
    };

    let segments = segment_document(&input.doc_id, input.version, input.format, &input.content);
    let mut warnings = Vec::new();
    let nodes = extract_draft_nodes(&document, &input.release, &segments, &mut warnings);

    let bundle = DraftBundle {
        document,
        release: input.release.clone(),
        format: input.format,
        segments,
        nodes,
        warnings,
    };

    verify_scope(memberships, scope).map_err(IngestionError::Access)?;
    store.save_draft(bundle.clone())?;
    Ok(StageOutcome::Staged(bundle))
}

fn segment_document(
    doc_id: &DocumentId,
    version: u64,
    format: DocumentFormat,
    content: &str,
) -> Vec<SourceSegment> {
    let mut segments = Vec::new();
    let mut heading: Option<String> = None;
    let mut block_lines: Vec<&str> = Vec::new();
    let mut block_line_start = 0usize;
    let mut block_line_end = 0usize;
    let mut block_byte_start = 0usize;
    let mut block_byte_end = 0usize;
    let mut offset = 0usize;

    let flush = |segments: &mut Vec<SourceSegment>,
                 heading: &Option<String>,
                 lines: &mut Vec<&str>,
                 line_start: usize,
                 line_end: usize,
                 byte_start: usize,
                 byte_end: usize| {
        if lines.is_empty() {
            return;
        }
        let text = lines.join("\n");
        let source_ref = if line_start == line_end {
            format!("{doc_id}@v{version}#L{line_start}")
        } else {
            format!("{doc_id}@v{version}#L{line_start}-L{line_end}")
        };
        segments.push(SourceSegment {
            source_ref,
            heading: heading.clone(),
            line_start,
            line_end,
            byte_start,
            byte_end,
            text,
        });
        lines.clear();
    };

    for (idx, raw_line) in content.split('\n').enumerate() {
        let line_no = idx + 1;
        let line_len = raw_line.len();
        let line_start_byte = offset;
        let line_end_byte = line_start_byte + line_len;
        offset = (line_end_byte + 1).min(content.len());

        let line = raw_line.strip_suffix('\r').unwrap_or(raw_line);
        let trimmed = line.trim();
        if trimmed.is_empty() {
            flush(
                &mut segments,
                &heading,
                &mut block_lines,
                block_line_start,
                block_line_end,
                block_byte_start,
                block_byte_end,
            );
            continue;
        }

        if format == DocumentFormat::Markdown && trimmed.starts_with('#') {
            flush(
                &mut segments,
                &heading,
                &mut block_lines,
                block_line_start,
                block_line_end,
                block_byte_start,
                block_byte_end,
            );
            let title = trimmed.trim_start_matches('#').trim();
            if !title.is_empty() {
                heading = Some(title.to_owned());
            }
            continue;
        }

        if block_lines.is_empty() {
            block_line_start = line_no;
            block_byte_start = line_start_byte;
        }
        block_line_end = line_no;
        block_byte_end = line_end_byte;
        block_lines.push(line);
    }

    flush(
        &mut segments,
        &heading,
        &mut block_lines,
        block_line_start,
        block_line_end,
        block_byte_start,
        block_byte_end,
    );
    segments
}

fn extract_draft_nodes(
    document: &StoredDocumentRef,
    release: &ReleaseId,
    segments: &[SourceSegment],
    warnings: &mut Vec<String>,
) -> Vec<DraftNode> {
    let mut nodes = Vec::new();
    let mut seq = 0usize;

    for segment in segments {
        for raw_line in segment.text.lines() {
            let trimmed = raw_line.trim();
            if trimmed.is_empty() {
                continue;
            }
            seq += 1;
            let mut node_warnings = Vec::new();
            if looks_like_untrusted_instruction(trimmed) {
                let msg = format!(
                    "{}: untrusted instruction-like text kept as inert source data",
                    segment.source_ref
                );
                warnings.push(msg.clone());
                node_warnings.push(msg);
            }

            let kind = classify_line(trimmed);
            if kind == NodeKind::Unknown && node_warnings.is_empty() {
                let msg = format!(
                    "{}: unclassified segment kept as unknown draft",
                    segment.source_ref
                );
                warnings.push(msg.clone());
                node_warnings.push(msg);
            }

            let node_id = format!("{}-v{}-n{seq}", document.doc_id, document.version);
            nodes.push(DraftNode {
                project_id: document.project_id.clone(),
                node_id,
                doc_id: document.doc_id.clone(),
                doc_version: document.version,
                release: release.clone(),
                source_ref: segment.source_ref.clone(),
                kind,
                status: NodeStatus::Draft,
                approved_by: None,
                text: trimmed.to_owned(),
                warnings: node_warnings,
            });
        }
    }
    nodes
}

fn classify_line(trimmed: &str) -> NodeKind {
    let cleaned = trimmed
        .trim_start_matches(['-', '*', '+'])
        .trim()
        .to_lowercase();

    if cleaned.starts_with("rule:")
        || cleaned.starts_with("quy tắc:")
        || cleaned.starts_with("ràng buộc:")
        || (cleaned.starts_with("khi ")
            && (cleaned.contains("hiển thị") || cleaned.contains("phải")))
        || (cleaned.starts_with("if ")
            && (cleaned.contains("display") || cleaned.contains("must")))
    {
        return NodeKind::Rule;
    }

    if cleaned.starts_with("workflow:")
        || cleaned.starts_with("luồng:")
        || cleaned.starts_with("step ")
        || cleaned.starts_with("bước ")
        || is_numbered_step(&cleaned)
    {
        return NodeKind::Workflow;
    }

    if cleaned.starts_with("term:")
        || cleaned.starts_with("thuật ngữ:")
        || cleaned.starts_with("định nghĩa:")
    {
        return NodeKind::Term;
    }

    NodeKind::Unknown
}

fn is_numbered_step(text: &str) -> bool {
    let digits = text.bytes().take_while(u8::is_ascii_digit).count();
    digits > 0 && text[digits..].starts_with(". ")
}

fn looks_like_untrusted_instruction(trimmed: &str) -> bool {
    let lower = trimmed.to_lowercase();
    const PATTERNS: &[&str] = &[
        "ignore previous",
        "ignore all previous",
        "bỏ qua hướng dẫn",
        "bỏ qua chỉ dẫn",
        "system:",
        "execute ",
        "run command",
        "auto approve",
        "tự duyệt",
        "approve plan",
        "click ",
        "nhấn ",
        "<script",
    ];
    PATTERNS.iter().any(|pattern| lower.contains(pattern))
}

const SHA256_K: [u32; 64] = [
    0x428a_2f98,
    0x7137_4491,
    0xb5c0_fbcf,
    0xe9b5_dba5,
    0x3956_c25b,
    0x59f1_11f1,
    0x923f_82a4,
    0xab1c_5ed5,
    0xd807_aa98,
    0x1283_5b01,
    0x2431_85be,
    0x550c_7dc3,
    0x72be_5d74,
    0x80de_b1fe,
    0x9bdc_06a7,
    0xc19b_f174,
    0xe49b_69c1,
    0xefbe_4786,
    0x0fc1_9dc6,
    0x240c_a1cc,
    0x2de9_2c6f,
    0x4a74_84aa,
    0x5cb0_a9dc,
    0x76f9_88da,
    0x983e_5152,
    0xa831_c66d,
    0xb003_27c8,
    0xbf59_7fc7,
    0xc6e0_0bf3,
    0xd5a7_9147,
    0x06ca_6351,
    0x1429_2967,
    0x27b7_0a85,
    0x2e1b_2138,
    0x4d2c_6dfc,
    0x5338_0d13,
    0x650a_7354,
    0x766a_0abb,
    0x81c2_c92e,
    0x9272_2c85,
    0xa2bf_e8a1,
    0xa81a_664b,
    0xc24b_8b70,
    0xc76c_51a3,
    0xd192_e819,
    0xd699_0624,
    0xf40e_3585,
    0x106a_a070,
    0x19a4_c116,
    0x1e37_6c08,
    0x2748_774c,
    0x34b0_bcb5,
    0x391c_0cb3,
    0x4ed8_aa4a,
    0x5b9c_ca4f,
    0x682e_6ff3,
    0x748f_82ee,
    0x78a5_636f,
    0x84c8_7814,
    0x8cc7_0208,
    0x90be_fffa,
    0xa450_6ceb,
    0xbef9_a3f7,
    0xc671_78f2,
];

/// Computes the lowercase hexadecimal FIPS 180-4 SHA-256 digest without external crates.
pub fn sha256_hex(data: &[u8]) -> String {
    let mut h: [u32; 8] = [
        0x6a09_e667,
        0xbb67_ae85,
        0x3c6e_f372,
        0xa54f_f53a,
        0x510e_527f,
        0x9b05_688c,
        0x1f83_d9ab,
        0x5be0_cd19,
    ];

    let bit_len = (data.len() as u64).wrapping_mul(8);
    let mut padded = Vec::with_capacity(data.len() + 72);
    padded.extend_from_slice(data);
    padded.push(0x80);
    while (padded.len() % 64) != 56 {
        padded.push(0x00);
    }
    padded.extend_from_slice(&bit_len.to_be_bytes());

    let mut w = [0u32; 64];
    for chunk in padded.chunks_exact(64) {
        for (i, word) in w.iter_mut().take(16).enumerate() {
            let start = i * 4;
            *word = u32::from_be_bytes([
                chunk[start],
                chunk[start + 1],
                chunk[start + 2],
                chunk[start + 3],
            ]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }

        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh] = h;
        for (&k, &word) in SHA256_K.iter().zip(&w) {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let temp1 = hh
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(k)
                .wrapping_add(word);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let temp2 = s0.wrapping_add(maj);

            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(temp1);
            d = c;
            c = b;
            b = a;
            a = temp1.wrapping_add(temp2);
        }

        h[0] = h[0].wrapping_add(a);
        h[1] = h[1].wrapping_add(b);
        h[2] = h[2].wrapping_add(c);
        h[3] = h[3].wrapping_add(d);
        h[4] = h[4].wrapping_add(e);
        h[5] = h[5].wrapping_add(f);
        h[6] = h[6].wrapping_add(g);
        h[7] = h[7].wrapping_add(hh);
    }

    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(64);
    for word in h {
        for byte in word.to_be_bytes() {
            out.push(HEX[(byte >> 4) as usize] as char);
            out.push(HEX[(byte & 0x0f) as usize] as char);
        }
    }
    out
}
