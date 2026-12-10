/*
 * Linkbreakers API
 *
 * The Linkbreakers REST API: links, QR codes, workflows, visitors and analytics, as JSON over HTTPS. Send a workspace API token as `Authorization: Bearer <token>`.  ## Entry points  `GET https://api.linkbreakers.com/` and `GET https://api.linkbreakers.com/v1` answer without credentials with the API's name, version and links. This document is served at `https://api.linkbreakers.com/openapi.json`.  ## Rate limits  Every response describes where the caller stands in the IETF `RateLimit-Policy` and `RateLimit` header fields (draft-ietf-httpapi-ratelimit-headers), and in `RateLimit-Limit`, `RateLimit-Remaining`, `RateLimit-Reset` and `X-RateLimit-Limit`, `X-RateLimit-Remaining`, `X-RateLimit-Reset` (a Unix timestamp) for clients that read those. A request past the limit gets `429 Too Many Requests` with `Retry-After` in seconds.  - Workspace API token: 720 requests per 60 seconds, per token. - Dashboard session or OAuth token: 600 requests per 60 seconds, per token. - No credentials: 300 requests per 60 seconds, per client IP.  Each plan also includes a number of API calls per billing cycle. Past it, calls answer `429` with the code `MAX_PUBLIC_API_QUERIED_REACHED` until the cycle renews or the plan changes.  ## Pagination  Every list pages with opaque cursors (AIP-158). Pass `pageSize`, then send the `nextPageToken` of each response back as `pageToken` (or its alias `cursor`) to get the next page. An empty or absent `nextPageToken` means the list is complete. Each list operation describes this in `x-pagination`.  ## Batches and background jobs  `POST /v1/links/bulk` creates up to 250 links in one transactional request; `POST /v1/links/batch` takes the same links as a bare JSON array. `POST /v1/links/bulk/jobs` accepts the same batch and answers `202 Accepted` at once with a link job and a `Location` header; poll `GET /v1/links/jobs/{id}` until `status` is `LINK_JOB_STATUS_SUCCEEDED` (the created link ids are in `linksBulkCreate.linkIds`) or `LINK_JOB_STATUS_FAILED` (`error` says why, and nothing was created). Link jobs can be read for 24 hours after they finish.  ## Paused workspaces  A free workspace whose members have not verified any email address is paused 7 days after sign-up. Its calls then answer `403` with the code `WORKSPACE_UNVERIFIED` and change nothing; QR codes and links keep working for visitors. To lift the pause, ask the workspace owner to verify their email: `POST /v1/members/email-verification` sends the verification email again, and works while the workspace is paused. `unverifiedPauseAt` on the workspace says when the pause starts.  ## Versioning and deprecation  The version is in the path: every operation lives under `/v1`. Within a version, changes are additive only: new operations, new optional request fields, new response fields and new enum values. Clients should ignore fields and enum values they do not know. Anything that would break an existing client ships under a new path version instead.  An operation is retired in two steps. First it is deprecated: it keeps working, is flagged `deprecated: true` in this document, and every response carries a `Deprecation` header field (RFC 9745) with the time it was deprecated and a `Link` with `rel=\"deprecation\"` to the policy. Then, at least 180 days later, it may be removed; that date is announced in advance in a `Sunset` header field (RFC 8594) and as `x-sunset` on the operation. The full policy: https://linkbreakers.com/help/article/api-versioning-and-deprecation-policy  A renamed operation keeps answering its former path while clients still call it, until that path's sunset at the latest: a former path no client calls for 14 days is removed. Responses on a former path carry the same `Deprecation`, `Sunset` and `Link` header fields; this document lists only the current path, and the policy lists the former paths that still answer.  ## Idempotent retries  Every POST, PUT and PATCH accepts an optional `Idempotency-Key` header (draft-ietf-httpapi-idempotency-key-header). Send a new unique value, such as a UUID, with each logical request and reuse it only to retry that request. A retry with the same key and the same request returns the first response, marked `Idempotent-Replayed: true`, instead of running again. Keys are scoped to the token and kept for 24 hours. The same key with a different request is refused with `422`, and a retry while the first request is still running gets `409` with `Retry-After`. Server errors (5xx) and refusals such as 401, 403 and 429 are not stored, so retrying them runs the request again.  ## Identifying your client  Send a `Linkbreakers-Client` request header saying which client made the call: `<client>/<version> (<details>)`, for example `my-integration/1.2.0 (python 3.12; linux)`. The official SDKs, the CLI and the MCP bridge set it for you, as `sdk-python/2.3.1 (python 3.12.4; linux)` or `cli/1.4.0 (darwin arm64)`. It is optional and changes nothing about how a request is handled; it tells us which clients and versions are in use, so we know what can be retired and what to fix first. Keep the details short and free of personal data. Browsers may send it too: it is allowed by CORS.
 *
 * The version of the OpenAPI document: 1.207.0
 * 
 * Generated by: https://openapi-generator.tech
 */

use crate::models;
use serde::{Deserialize, Serialize};

/// ContactSyncOptions : How contacts are made in a tool.
#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
pub struct ContactSyncOptions {
    /// The visitor attribute key whose answer is the visitor's marketing consent, e.g. a form checkbox. A new connection reads the Linkbreakers consent, \"$marketingConsent\" (a Consent form field or the chat bot): a visitor without it is treated as one who did not consent. Empty: nobody is subscribed to marketing by Linkbreakers. Answers read as yes: granted, true, yes, 1, on, accepted, agree, oui, si, ja. In Freshsales a contact created without consent is not subscribed and a consent subscribes one not subscribed. Pipedrive has no subscription Linkbreakers sets: there the answer only decides, with listRequiresConsent, who gets the person label.
    #[serde(rename = "consentAttributeKey", skip_serializing_if = "Option::is_none")]
    pub consent_attribute_key: Option<String>,
    /// Where the tool can, subscribe a consenting visitor through its double opt-in (a confirmation email) rather than directly. Constant Contact applies the account's own Confirmed Opt-in setting instead.
    #[serde(rename = "doubleOptIn", skip_serializing_if = "Option::is_none")]
    pub double_opt_in: Option<bool>,
    /// Answers sent to fields named differently in the tool. Answers whose key is a field of the tool still go there without a mapping.
    #[serde(rename = "fieldMappings", skip_serializing_if = "Option::is_none")]
    pub field_mappings: Option<Vec<models::ContactFieldMapping>>,
    /// Add contacts to the list only when they consented. Mailchimp keeps every contact in an audience, so there a visitor who did not consent is not synced at all. Klaviyo mails a list's members who never subscribed, so there the list always waits for consent: a visitor who did not consent is created as a profile outside the list.
    #[serde(rename = "listRequiresConsent", skip_serializing_if = "Option::is_none")]
    pub list_requires_consent: Option<bool>,
    /// For a deal: the pipeline, as listed by the CRM's pipelines.
    #[serde(rename = "pipelineId", skip_serializing_if = "Option::is_none")]
    pub pipeline_id: Option<String>,
    /// For a CRM: what is created with each contact.
    #[serde(rename = "recordKind", skip_serializing_if = "Option::is_none")]
    pub record_kind: Option<models::ContactRecordKind>,
    /// For a lead or deal: its title. \"{link}\" stands for the link's name and \"{name}\" for the visitor's name or email.
    #[serde(rename = "recordTitle", skip_serializing_if = "Option::is_none")]
    pub record_title: Option<String>,
    /// For a deal: the stage in that pipeline.
    #[serde(rename = "stageId", skip_serializing_if = "Option::is_none")]
    pub stage_id: Option<String>,
    /// Tags added to each contact, where the tool has tags. \"{link}\" stands for the name of the link the visitor came through.
    #[serde(rename = "tags", skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<String>>,
}

impl ContactSyncOptions {
    /// How contacts are made in a tool.
    pub fn new() -> ContactSyncOptions {
        ContactSyncOptions {
            consent_attribute_key: None,
            double_opt_in: None,
            field_mappings: None,
            list_requires_consent: None,
            pipeline_id: None,
            record_kind: None,
            record_title: None,
            stage_id: None,
            tags: None,
        }
    }
}

