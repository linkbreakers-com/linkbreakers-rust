/*
 * Linkbreakers API
 *
 * The Linkbreakers REST API: links, QR codes, workflows, visitors and analytics, as JSON over HTTPS. Send a workspace API token as `Authorization: Bearer <token>`.  ## Entry points  `GET https://api.linkbreakers.com/` and `GET https://api.linkbreakers.com/v1` answer without credentials with the API's name, version and links. This document is served at `https://api.linkbreakers.com/openapi.json`.  ## Rate limits  Every response describes where the caller stands in the IETF `RateLimit-Policy` and `RateLimit` header fields (draft-ietf-httpapi-ratelimit-headers), and in `RateLimit-Limit`, `RateLimit-Remaining`, `RateLimit-Reset` and `X-RateLimit-Limit`, `X-RateLimit-Remaining`, `X-RateLimit-Reset` (a Unix timestamp) for clients that read those. A request past the limit gets `429 Too Many Requests` with `Retry-After` in seconds.  - Workspace API token: 720 requests per 60 seconds, per token. - Dashboard session or OAuth token: 600 requests per 60 seconds, per token. - No credentials: 300 requests per 60 seconds, per client IP.  Each plan also includes a number of API calls per billing cycle. Past it, calls answer `429` with the code `MAX_PUBLIC_API_QUERIED_REACHED` until the cycle renews or the plan changes.  ## Pagination  Every list pages with opaque cursors (AIP-158). Pass `pageSize`, then send the `nextPageToken` of each response back as `pageToken` (or its alias `cursor`) to get the next page. An empty or absent `nextPageToken` means the list is complete. Each list operation describes this in `x-pagination`.  ## Batches and background jobs  `POST /v1/links/bulk` creates up to 250 links in one transactional request; `POST /v1/links/batch` takes the same links as a bare JSON array. `POST /v1/links/bulk/jobs` accepts the same batch and answers `202 Accepted` at once with a link job and a `Location` header; poll `GET /v1/links/jobs/{id}` until `status` is `LINK_JOB_STATUS_SUCCEEDED` (the created link ids are in `linksBulkCreate.linkIds`) or `LINK_JOB_STATUS_FAILED` (`error` says why, and nothing was created). Link jobs can be read for 24 hours after they finish.  ## Paused workspaces  A free workspace whose members have not verified any email address is paused 7 days after sign-up. Its calls then answer `403` with the code `WORKSPACE_UNVERIFIED` and change nothing; QR codes and links keep working for visitors. To lift the pause, ask the workspace owner to verify their email: `POST /v1/members/email-verification` sends the verification email again, and works while the workspace is paused. `unverifiedPauseAt` on the workspace says when the pause starts.  ## Versioning and deprecation  The version is in the path: every operation lives under `/v1`. Within a version, changes are additive only: new operations, new optional request fields, new response fields and new enum values. Clients should ignore fields and enum values they do not know. Anything that would break an existing client ships under a new path version instead.  An operation is retired in two steps. First it is deprecated: it keeps working, is flagged `deprecated: true` in this document, and every response carries a `Deprecation` header field (RFC 9745) with the time it was deprecated and a `Link` with `rel=\"deprecation\"` to the policy. Then, at least 180 days later, it may be removed; that date is announced in advance in a `Sunset` header field (RFC 8594) and as `x-sunset` on the operation. The full policy: https://linkbreakers.com/help/article/api-versioning-and-deprecation-policy  A renamed operation keeps answering its former path while clients still call it, until that path's sunset at the latest: a former path no client calls for 14 days is removed. Responses on a former path carry the same `Deprecation`, `Sunset` and `Link` header fields; this document lists only the current path, and the policy lists the former paths that still answer.  ## Idempotent retries  Every POST, PUT and PATCH accepts an optional `Idempotency-Key` header (draft-ietf-httpapi-idempotency-key-header). Send a new unique value, such as a UUID, with each logical request and reuse it only to retry that request. A retry with the same key and the same request returns the first response, marked `Idempotent-Replayed: true`, instead of running again. Keys are scoped to the token and kept for 24 hours. The same key with a different request is refused with `422`, and a retry while the first request is still running gets `409` with `Retry-After`. Server errors (5xx) and refusals such as 401, 403 and 429 are not stored, so retrying them runs the request again.  ## Identifying your client  Send a `Linkbreakers-Client` request header saying which client made the call: `<client>/<version> (<details>)`, for example `my-integration/1.2.0 (python 3.12; linux)`. The official SDKs, the CLI and the MCP bridge set it for you, as `sdk-python/2.3.1 (python 3.12.4; linux)` or `cli/1.4.0 (darwin arm64)`. It is optional and changes nothing about how a request is handled; it tells us which clients and versions are in use, so we know what can be retired and what to fix first. Keep the details short and free of personal data. Browsers may send it too: it is allowed by CORS.
 *
 * The version of the OpenAPI document: 1.205.5
 * 
 * Generated by: https://openapi-generator.tech
 */

use crate::models;
use serde::{Deserialize, Serialize};

/// LinkJob : Links being created in the background.  You get one back from `POST /v1/links/bulk/jobs`, and read it again with `GET /v1/links/jobs/{id}` until it is finished. Its status says where it stands:  - pending: accepted, waiting to run. - running: creating the links now. - succeeded: done; `linksBulkCreate.linkIds` holds the created link IDs. - failed: `error` says why. No link was created: a batch is all or nothing.  A link job can be read for 24 hours after it finishes.
#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
pub struct LinkJob {
    /// When the job finished, once it has.
    #[serde(rename = "completedAt", skip_serializing_if = "Option::is_none")]
    pub completed_at: Option<String>,
    /// When the job was accepted.
    #[serde(rename = "createdAt", skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// Set when status is LINK_JOB_STATUS_FAILED.
    #[serde(rename = "error", skip_serializing_if = "Option::is_none")]
    pub error: Option<Box<models::LinkJobError>>,
    /// Link job ID (UUID).
    #[serde(rename = "id", skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// How many links the job was submitted with.
    #[serde(rename = "itemCount", skip_serializing_if = "Option::is_none")]
    pub item_count: Option<i32>,
    /// Set when a LINK_JOB_TYPE_BULK_CREATE job succeeded.
    #[serde(rename = "linksBulkCreate", skip_serializing_if = "Option::is_none")]
    pub links_bulk_create: Option<Box<models::LinksBulkCreateResult>>,
    /// Where the job stands. Poll until LINK_JOB_STATUS_SUCCEEDED or LINK_JOB_STATUS_FAILED.   - LINK_JOB_STATUS_UNSPECIFIED: Not set.  - LINK_JOB_STATUS_PENDING: Accepted and waiting to run.  - LINK_JOB_STATUS_RUNNING: Running now.  - LINK_JOB_STATUS_SUCCEEDED: Finished; the result is set.  - LINK_JOB_STATUS_FAILED: Finished without doing its work; error says why. Nothing was created.
    #[serde(rename = "status", skip_serializing_if = "Option::is_none")]
    pub status: Option<Status>,
    /// Path to poll for this job's status.
    #[serde(rename = "statusUrl", skip_serializing_if = "Option::is_none")]
    pub status_url: Option<String>,
    /// What the job does.   - LINK_JOB_TYPE_UNSPECIFIED: Not set.  - LINK_JOB_TYPE_BULK_CREATE: Creates a batch of links (POST /v1/links/bulk/jobs).
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub r#type: Option<Type>,
}

impl LinkJob {
    /// Links being created in the background.  You get one back from `POST /v1/links/bulk/jobs`, and read it again with `GET /v1/links/jobs/{id}` until it is finished. Its status says where it stands:  - pending: accepted, waiting to run. - running: creating the links now. - succeeded: done; `linksBulkCreate.linkIds` holds the created link IDs. - failed: `error` says why. No link was created: a batch is all or nothing.  A link job can be read for 24 hours after it finishes.
    pub fn new() -> LinkJob {
        LinkJob {
            completed_at: None,
            created_at: None,
            error: None,
            id: None,
            item_count: None,
            links_bulk_create: None,
            status: None,
            status_url: None,
            r#type: None,
        }
    }
}
/// Where the job stands. Poll until LINK_JOB_STATUS_SUCCEEDED or LINK_JOB_STATUS_FAILED.   - LINK_JOB_STATUS_UNSPECIFIED: Not set.  - LINK_JOB_STATUS_PENDING: Accepted and waiting to run.  - LINK_JOB_STATUS_RUNNING: Running now.  - LINK_JOB_STATUS_SUCCEEDED: Finished; the result is set.  - LINK_JOB_STATUS_FAILED: Finished without doing its work; error says why. Nothing was created.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize)]
pub enum Status {
    #[serde(rename = "LINK_JOB_STATUS_UNSPECIFIED")]
    LinkJobStatusUnspecified,
    #[serde(rename = "LINK_JOB_STATUS_PENDING")]
    LinkJobStatusPending,
    #[serde(rename = "LINK_JOB_STATUS_RUNNING")]
    LinkJobStatusRunning,
    #[serde(rename = "LINK_JOB_STATUS_SUCCEEDED")]
    LinkJobStatusSucceeded,
    #[serde(rename = "LINK_JOB_STATUS_FAILED")]
    LinkJobStatusFailed,
    /// A value this version of the SDK does not know: the API added it after this release.
    #[serde(rename = "UNKNOWN", other)]
    Unknown,
}

impl Default for Status {
    fn default() -> Status {
        Self::LinkJobStatusUnspecified
    }
}
/// What the job does.   - LINK_JOB_TYPE_UNSPECIFIED: Not set.  - LINK_JOB_TYPE_BULK_CREATE: Creates a batch of links (POST /v1/links/bulk/jobs).
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize)]
pub enum Type {
    #[serde(rename = "LINK_JOB_TYPE_UNSPECIFIED")]
    LinkJobTypeUnspecified,
    #[serde(rename = "LINK_JOB_TYPE_BULK_CREATE")]
    LinkJobTypeBulkCreate,
    /// A value this version of the SDK does not know: the API added it after this release.
    #[serde(rename = "UNKNOWN", other)]
    Unknown,
}

impl Default for Type {
    fn default() -> Type {
        Self::LinkJobTypeUnspecified
    }
}

