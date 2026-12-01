/*
 * Linkbreakers API
 *
 * The Linkbreakers REST API: links, QR codes, workflows, visitors and analytics, as JSON over HTTPS. Send a workspace API token as `Authorization: Bearer <token>`.  ## Entry points  `GET https://api.linkbreakers.com/` and `GET https://api.linkbreakers.com/v1` answer without credentials with the API's name, version and links. This document is served at `https://api.linkbreakers.com/openapi.json`.  ## Rate limits  Every response describes where the caller stands in the IETF `RateLimit-Policy` and `RateLimit` header fields (draft-ietf-httpapi-ratelimit-headers), and in `RateLimit-Limit`, `RateLimit-Remaining`, `RateLimit-Reset` and `X-RateLimit-Limit`, `X-RateLimit-Remaining`, `X-RateLimit-Reset` (a Unix timestamp) for clients that read those. A request past the limit gets `429 Too Many Requests` with `Retry-After` in seconds.  - Workspace API token: 720 requests per 60 seconds, per token. - Dashboard session or OAuth token: 600 requests per 60 seconds, per token. - No credentials: 300 requests per 60 seconds, per client IP.  Each plan also includes a number of API calls per billing cycle. Past it, calls answer `429` with the code `MAX_PUBLIC_API_QUERIED_REACHED` until the cycle renews or the plan changes.  ## Pagination  Every list pages with opaque cursors (AIP-158). Pass `pageSize`, then send the `nextPageToken` of each response back as `pageToken` (or its alias `cursor`) to get the next page. An empty or absent `nextPageToken` means the list is complete. Each list operation describes this in `x-pagination`.  ## Batches and background jobs  `POST /v1/links/bulk` creates up to 250 links in one transactional request; `POST /v1/links/batch` takes the same links as a bare JSON array. `POST /v1/links/bulk/jobs` accepts the same batch and answers `202 Accepted` at once with a link job and a `Location` header; poll `GET /v1/links/jobs/{id}` until `status` is `LINK_JOB_STATUS_SUCCEEDED` (the created link ids are in `linksBulkCreate.linkIds`) or `LINK_JOB_STATUS_FAILED` (`error` says why, and nothing was created). Link jobs can be read for 24 hours after they finish.  ## Paused workspaces  A free workspace whose members have not verified any email address is paused 7 days after sign-up. Its calls then answer `403` with the code `WORKSPACE_UNVERIFIED` and change nothing; QR codes and links keep working for visitors. To lift the pause, ask the workspace owner to verify their email: `POST /v1/members/email-verification` sends the verification email again, and works while the workspace is paused. `unverifiedPauseAt` on the workspace says when the pause starts.  ## Versioning and deprecation  The version is in the path: every operation lives under `/v1`. Within a version, changes are additive only: new operations, new optional request fields, new response fields and new enum values. Clients should ignore fields and enum values they do not know. Anything that would break an existing client ships under a new path version instead.  An operation is retired in two steps. First it is deprecated: it keeps working, is flagged `deprecated: true` in this document, and every response carries a `Deprecation` header field (RFC 9745) with the time it was deprecated and a `Link` with `rel=\"deprecation\"` to the policy. Then, at least 180 days later, it may be removed; that date is announced in advance in a `Sunset` header field (RFC 8594) and as `x-sunset` on the operation. The full policy: https://linkbreakers.com/help/article/api-versioning-and-deprecation-policy  A renamed operation keeps answering its former path while clients still call it, until that path's sunset at the latest: a former path no client calls for 14 days is removed. Responses on a former path carry the same `Deprecation`, `Sunset` and `Link` header fields; this document lists only the current path, and the policy lists the former paths that still answer.  ## Idempotent retries  Every POST, PUT and PATCH accepts an optional `Idempotency-Key` header (draft-ietf-httpapi-idempotency-key-header). Send a new unique value, such as a UUID, with each logical request and reuse it only to retry that request. A retry with the same key and the same request returns the first response, marked `Idempotent-Replayed: true`, instead of running again. Keys are scoped to the token and kept for 24 hours. The same key with a different request is refused with `422`, and a retry while the first request is still running gets `409` with `Retry-After`. Server errors (5xx) and refusals such as 401, 403 and 429 are not stored, so retrying them runs the request again.  ## Identifying your client  Send a `Linkbreakers-Client` request header saying which client made the call: `<client>/<version> (<details>)`, for example `my-integration/1.2.0 (python 3.12; linux)`. The official SDKs, the CLI and the MCP bridge set it for you, as `sdk-python/2.3.1 (python 3.12.4; linux)` or `cli/1.4.0 (darwin arm64)`. It is optional and changes nothing about how a request is handled; it tells us which clients and versions are in use, so we know what can be retired and what to fix first. Keep the details short and free of personal data. Browsers may send it too: it is allowed by CORS.
 *
 * The version of the OpenAPI document: 1.205.2
 * 
 * Generated by: https://openapi-generator.tech
 */

use crate::models;
use serde::{Deserialize, Serialize};

/// Workspace : The tenant boundary: the organization that owns links, members, settings, billing and analytics.
#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
pub struct Workspace {
    #[serde(rename = "country", skip_serializing_if = "Option::is_none")]
    pub country: Option<String>,
    #[serde(rename = "createdAt", skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    #[serde(rename = "description", skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// - DIGEST_FREQUENCY_UNSPECIFIED: Not specified; defaults to monthly  - DIGEST_FREQUENCY_NONE: No digest emails  - DIGEST_FREQUENCY_WEEKLY: Weekly digest every Monday  - DIGEST_FREQUENCY_MONTHLY: Monthly digest on the 1st of each month
    #[serde(rename = "digestFrequency", skip_serializing_if = "Option::is_none")]
    pub digest_frequency: Option<DigestFrequency>,
    #[serde(rename = "enforceMfa", skip_serializing_if = "Option::is_none")]
    pub enforce_mfa: Option<bool>,
    #[serde(rename = "enrollRequestedAt", skip_serializing_if = "Option::is_none")]
    pub enroll_requested_at: Option<String>,
    /// Frequently Asked Questions about this workspace stored as JSON
    #[serde(rename = "faq", skip_serializing_if = "Option::is_none")]
    pub faq: Option<String>,
    #[serde(rename = "id", skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    #[serde(rename = "inactiveSince", skip_serializing_if = "Option::is_none")]
    pub inactive_since: Option<String>,
    #[serde(rename = "linkSettingId", skip_serializing_if = "Option::is_none")]
    pub link_setting_id: Option<String>,
    #[serde(rename = "name", skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(rename = "publishedAt", skip_serializing_if = "Option::is_none")]
    pub published_at: Option<String>,
    #[serde(rename = "shortDescription", skip_serializing_if = "Option::is_none")]
    pub short_description: Option<String>,
    #[serde(rename = "slug", skip_serializing_if = "Option::is_none")]
    pub slug: Option<String>,
    /// - SUBSCRIPTION_TYPE_UNSPECIFIED: Subscription plan not yet assigned  - SUBSCRIPTION_TYPE_FREE_TRIAL: Workspace is currently in the free trial period  - SUBSCRIPTION_TYPE_SPONSORED_PRO: Workspace is on the sponsored pro plan with full pro features  - SUBSCRIPTION_TYPE_PRO_PLAN: Workspace has an active Pro plan subscription  - SUBSCRIPTION_TYPE_ENTERPRISE_PLAN: Workspace is managed under an Enterprise contract  - SUBSCRIPTION_TYPE_LIGHT_PLAN: Workspace has an active Light plan subscription  - SUBSCRIPTION_TYPE_REVIEW_REWARD: Workspace has the Pro plan for free for a while, in exchange for a review
    #[serde(rename = "subscriptionType", skip_serializing_if = "Option::is_none")]
    pub subscription_type: Option<SubscriptionType>,
    #[serde(rename = "tags", skip_serializing_if = "Option::is_none")]
    pub tags: Option<String>,
    #[serde(rename = "timezone", skip_serializing_if = "Option::is_none")]
    pub timezone: Option<String>,
    #[serde(rename = "trialEndsAt", skip_serializing_if = "Option::is_none")]
    pub trial_ends_at: Option<String>,
    /// When the workspace is paused for not having a verified email address. While it is in the future, the workspace works normally and a member has until then to verify their email. Once it has passed, every API call other than signing in, reading the member and workspace, switching workspace and requesting a verification email answers WORKSPACE_UNVERIFIED, until a member verifies their email. To lift it, ask the owner to verify their email: POST /v1/members/email-verification sends the verification email again. QR codes and links keep working for visitors throughout. Empty when the workspace is verified or paying.
    #[serde(rename = "unverifiedPauseAt", skip_serializing_if = "Option::is_none")]
    pub unverified_pause_at: Option<String>,
    #[serde(rename = "updatedAt", skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
    #[serde(rename = "verifiedAt", skip_serializing_if = "Option::is_none")]
    pub verified_at: Option<String>,
    #[serde(rename = "website", skip_serializing_if = "Option::is_none")]
    pub website: Option<String>,
}

impl Workspace {
    /// The tenant boundary: the organization that owns links, members, settings, billing and analytics.
    pub fn new() -> Workspace {
        Workspace {
            country: None,
            created_at: None,
            description: None,
            digest_frequency: None,
            enforce_mfa: None,
            enroll_requested_at: None,
            faq: None,
            id: None,
            inactive_since: None,
            link_setting_id: None,
            name: None,
            published_at: None,
            short_description: None,
            slug: None,
            subscription_type: None,
            tags: None,
            timezone: None,
            trial_ends_at: None,
            unverified_pause_at: None,
            updated_at: None,
            verified_at: None,
            website: None,
        }
    }
}
/// - DIGEST_FREQUENCY_UNSPECIFIED: Not specified; defaults to monthly  - DIGEST_FREQUENCY_NONE: No digest emails  - DIGEST_FREQUENCY_WEEKLY: Weekly digest every Monday  - DIGEST_FREQUENCY_MONTHLY: Monthly digest on the 1st of each month
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize)]
pub enum DigestFrequency {
    #[serde(rename = "DIGEST_FREQUENCY_UNSPECIFIED")]
    DigestFrequencyUnspecified,
    #[serde(rename = "DIGEST_FREQUENCY_NONE")]
    DigestFrequencyNone,
    #[serde(rename = "DIGEST_FREQUENCY_WEEKLY")]
    DigestFrequencyWeekly,
    #[serde(rename = "DIGEST_FREQUENCY_MONTHLY")]
    DigestFrequencyMonthly,
    /// A value this version of the SDK does not know: the API added it after this release.
    #[serde(rename = "UNKNOWN", other)]
    Unknown,
}

impl Default for DigestFrequency {
    fn default() -> DigestFrequency {
        Self::DigestFrequencyUnspecified
    }
}
/// - SUBSCRIPTION_TYPE_UNSPECIFIED: Subscription plan not yet assigned  - SUBSCRIPTION_TYPE_FREE_TRIAL: Workspace is currently in the free trial period  - SUBSCRIPTION_TYPE_SPONSORED_PRO: Workspace is on the sponsored pro plan with full pro features  - SUBSCRIPTION_TYPE_PRO_PLAN: Workspace has an active Pro plan subscription  - SUBSCRIPTION_TYPE_ENTERPRISE_PLAN: Workspace is managed under an Enterprise contract  - SUBSCRIPTION_TYPE_LIGHT_PLAN: Workspace has an active Light plan subscription  - SUBSCRIPTION_TYPE_REVIEW_REWARD: Workspace has the Pro plan for free for a while, in exchange for a review
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize)]
pub enum SubscriptionType {
    #[serde(rename = "SUBSCRIPTION_TYPE_UNSPECIFIED")]
    SubscriptionTypeUnspecified,
    #[serde(rename = "SUBSCRIPTION_TYPE_FREE_TRIAL")]
    SubscriptionTypeFreeTrial,
    #[serde(rename = "SUBSCRIPTION_TYPE_SPONSORED_PRO")]
    SubscriptionTypeSponsoredPro,
    #[serde(rename = "SUBSCRIPTION_TYPE_PRO_PLAN")]
    SubscriptionTypeProPlan,
    #[serde(rename = "SUBSCRIPTION_TYPE_ENTERPRISE_PLAN")]
    SubscriptionTypeEnterprisePlan,
    #[serde(rename = "SUBSCRIPTION_TYPE_LIGHT_PLAN")]
    SubscriptionTypeLightPlan,
    #[serde(rename = "SUBSCRIPTION_TYPE_REVIEW_REWARD")]
    SubscriptionTypeReviewReward,
    /// A value this version of the SDK does not know: the API added it after this release.
    #[serde(rename = "UNKNOWN", other)]
    Unknown,
}

impl Default for SubscriptionType {
    fn default() -> SubscriptionType {
        Self::SubscriptionTypeUnspecified
    }
}

