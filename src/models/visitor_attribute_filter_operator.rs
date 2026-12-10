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

/// VisitorAttributeFilterOperator : How an attribute filter compares a visitor's attribute with its value. The operators are the ones a VISITOR_DATA_CONDITION workflow step uses, so a filter and a condition written the same way select the same visitors.  STRING_* operators compare the raw value and are case-sensitive. An absent attribute reads as an empty string, so STRING_NOT_EQUALS, STRING_NOT_CONTAINS and STRING_IS_EMPTY also match visitors who do not have the attribute. NUMBER_* and DATE_* operators only match values captured as a number or a date. BOOLEAN_IS_FALSE matches anything that is not true, including an absent attribute.   - VISITOR_ATTRIBUTE_FILTER_OPERATOR_STRING_EQUALS: The attribute equals the value  - VISITOR_ATTRIBUTE_FILTER_OPERATOR_STRING_NOT_EQUALS: The attribute differs from the value, or is absent  - VISITOR_ATTRIBUTE_FILTER_OPERATOR_STRING_CONTAINS: The attribute contains the value  - VISITOR_ATTRIBUTE_FILTER_OPERATOR_STRING_NOT_CONTAINS: The attribute does not contain the value, or is absent  - VISITOR_ATTRIBUTE_FILTER_OPERATOR_STRING_STARTS_WITH: The attribute starts with the value  - VISITOR_ATTRIBUTE_FILTER_OPERATOR_STRING_ENDS_WITH: The attribute ends with the value  - VISITOR_ATTRIBUTE_FILTER_OPERATOR_STRING_IS_EMPTY: The attribute is empty or absent. No value needed.  - VISITOR_ATTRIBUTE_FILTER_OPERATOR_STRING_IS_NOT_EMPTY: The attribute is set to a non-empty value. No value needed.  - VISITOR_ATTRIBUTE_FILTER_OPERATOR_NUMBER_EQUALS: The number equals the value  - VISITOR_ATTRIBUTE_FILTER_OPERATOR_NUMBER_NOT_EQUALS: The number differs from the value  - VISITOR_ATTRIBUTE_FILTER_OPERATOR_NUMBER_GREATER_THAN: The number is greater than the value  - VISITOR_ATTRIBUTE_FILTER_OPERATOR_NUMBER_LESS_THAN: The number is less than the value  - VISITOR_ATTRIBUTE_FILTER_OPERATOR_NUMBER_GREATER_OR_EQUAL: The number is greater than or equal to the value  - VISITOR_ATTRIBUTE_FILTER_OPERATOR_NUMBER_LESS_OR_EQUAL: The number is less than or equal to the value  - VISITOR_ATTRIBUTE_FILTER_OPERATOR_DATE_EQUALS: The date equals the value  - VISITOR_ATTRIBUTE_FILTER_OPERATOR_DATE_BEFORE: The date is before the value  - VISITOR_ATTRIBUTE_FILTER_OPERATOR_DATE_AFTER: The date is after the value  - VISITOR_ATTRIBUTE_FILTER_OPERATOR_DATE_BEFORE_OR_EQUAL: The date is on or before the value  - VISITOR_ATTRIBUTE_FILTER_OPERATOR_DATE_AFTER_OR_EQUAL: The date is on or after the value  - VISITOR_ATTRIBUTE_FILTER_OPERATOR_BOOLEAN_IS_TRUE: The attribute is true. No value needed.  - VISITOR_ATTRIBUTE_FILTER_OPERATOR_BOOLEAN_IS_FALSE: The attribute is not true, including absent. No value needed.  - VISITOR_ATTRIBUTE_FILTER_OPERATOR_EXISTS: The visitor has the attribute, whatever its value. No value needed.  - VISITOR_ATTRIBUTE_FILTER_OPERATOR_NOT_EXISTS: The visitor does not have the attribute. No value needed.
/// How an attribute filter compares a visitor's attribute with its value. The operators are the ones a VISITOR_DATA_CONDITION workflow step uses, so a filter and a condition written the same way select the same visitors.  STRING_* operators compare the raw value and are case-sensitive. An absent attribute reads as an empty string, so STRING_NOT_EQUALS, STRING_NOT_CONTAINS and STRING_IS_EMPTY also match visitors who do not have the attribute. NUMBER_* and DATE_* operators only match values captured as a number or a date. BOOLEAN_IS_FALSE matches anything that is not true, including an absent attribute.   - VISITOR_ATTRIBUTE_FILTER_OPERATOR_STRING_EQUALS: The attribute equals the value  - VISITOR_ATTRIBUTE_FILTER_OPERATOR_STRING_NOT_EQUALS: The attribute differs from the value, or is absent  - VISITOR_ATTRIBUTE_FILTER_OPERATOR_STRING_CONTAINS: The attribute contains the value  - VISITOR_ATTRIBUTE_FILTER_OPERATOR_STRING_NOT_CONTAINS: The attribute does not contain the value, or is absent  - VISITOR_ATTRIBUTE_FILTER_OPERATOR_STRING_STARTS_WITH: The attribute starts with the value  - VISITOR_ATTRIBUTE_FILTER_OPERATOR_STRING_ENDS_WITH: The attribute ends with the value  - VISITOR_ATTRIBUTE_FILTER_OPERATOR_STRING_IS_EMPTY: The attribute is empty or absent. No value needed.  - VISITOR_ATTRIBUTE_FILTER_OPERATOR_STRING_IS_NOT_EMPTY: The attribute is set to a non-empty value. No value needed.  - VISITOR_ATTRIBUTE_FILTER_OPERATOR_NUMBER_EQUALS: The number equals the value  - VISITOR_ATTRIBUTE_FILTER_OPERATOR_NUMBER_NOT_EQUALS: The number differs from the value  - VISITOR_ATTRIBUTE_FILTER_OPERATOR_NUMBER_GREATER_THAN: The number is greater than the value  - VISITOR_ATTRIBUTE_FILTER_OPERATOR_NUMBER_LESS_THAN: The number is less than the value  - VISITOR_ATTRIBUTE_FILTER_OPERATOR_NUMBER_GREATER_OR_EQUAL: The number is greater than or equal to the value  - VISITOR_ATTRIBUTE_FILTER_OPERATOR_NUMBER_LESS_OR_EQUAL: The number is less than or equal to the value  - VISITOR_ATTRIBUTE_FILTER_OPERATOR_DATE_EQUALS: The date equals the value  - VISITOR_ATTRIBUTE_FILTER_OPERATOR_DATE_BEFORE: The date is before the value  - VISITOR_ATTRIBUTE_FILTER_OPERATOR_DATE_AFTER: The date is after the value  - VISITOR_ATTRIBUTE_FILTER_OPERATOR_DATE_BEFORE_OR_EQUAL: The date is on or before the value  - VISITOR_ATTRIBUTE_FILTER_OPERATOR_DATE_AFTER_OR_EQUAL: The date is on or after the value  - VISITOR_ATTRIBUTE_FILTER_OPERATOR_BOOLEAN_IS_TRUE: The attribute is true. No value needed.  - VISITOR_ATTRIBUTE_FILTER_OPERATOR_BOOLEAN_IS_FALSE: The attribute is not true, including absent. No value needed.  - VISITOR_ATTRIBUTE_FILTER_OPERATOR_EXISTS: The visitor has the attribute, whatever its value. No value needed.  - VISITOR_ATTRIBUTE_FILTER_OPERATOR_NOT_EXISTS: The visitor does not have the attribute. No value needed.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize)]
pub enum VisitorAttributeFilterOperator {
    #[serde(rename = "VISITOR_ATTRIBUTE_FILTER_OPERATOR_UNSPECIFIED")]
    VisitorAttributeFilterOperatorUnspecified,
    #[serde(rename = "VISITOR_ATTRIBUTE_FILTER_OPERATOR_STRING_EQUALS")]
    VisitorAttributeFilterOperatorStringEquals,
    #[serde(rename = "VISITOR_ATTRIBUTE_FILTER_OPERATOR_STRING_NOT_EQUALS")]
    VisitorAttributeFilterOperatorStringNotEquals,
    #[serde(rename = "VISITOR_ATTRIBUTE_FILTER_OPERATOR_STRING_CONTAINS")]
    VisitorAttributeFilterOperatorStringContains,
    #[serde(rename = "VISITOR_ATTRIBUTE_FILTER_OPERATOR_STRING_NOT_CONTAINS")]
    VisitorAttributeFilterOperatorStringNotContains,
    #[serde(rename = "VISITOR_ATTRIBUTE_FILTER_OPERATOR_STRING_STARTS_WITH")]
    VisitorAttributeFilterOperatorStringStartsWith,
    #[serde(rename = "VISITOR_ATTRIBUTE_FILTER_OPERATOR_STRING_ENDS_WITH")]
    VisitorAttributeFilterOperatorStringEndsWith,
    #[serde(rename = "VISITOR_ATTRIBUTE_FILTER_OPERATOR_STRING_IS_EMPTY")]
    VisitorAttributeFilterOperatorStringIsEmpty,
    #[serde(rename = "VISITOR_ATTRIBUTE_FILTER_OPERATOR_STRING_IS_NOT_EMPTY")]
    VisitorAttributeFilterOperatorStringIsNotEmpty,
    #[serde(rename = "VISITOR_ATTRIBUTE_FILTER_OPERATOR_NUMBER_EQUALS")]
    VisitorAttributeFilterOperatorNumberEquals,
    #[serde(rename = "VISITOR_ATTRIBUTE_FILTER_OPERATOR_NUMBER_NOT_EQUALS")]
    VisitorAttributeFilterOperatorNumberNotEquals,
    #[serde(rename = "VISITOR_ATTRIBUTE_FILTER_OPERATOR_NUMBER_GREATER_THAN")]
    VisitorAttributeFilterOperatorNumberGreaterThan,
    #[serde(rename = "VISITOR_ATTRIBUTE_FILTER_OPERATOR_NUMBER_LESS_THAN")]
    VisitorAttributeFilterOperatorNumberLessThan,
    #[serde(rename = "VISITOR_ATTRIBUTE_FILTER_OPERATOR_NUMBER_GREATER_OR_EQUAL")]
    VisitorAttributeFilterOperatorNumberGreaterOrEqual,
    #[serde(rename = "VISITOR_ATTRIBUTE_FILTER_OPERATOR_NUMBER_LESS_OR_EQUAL")]
    VisitorAttributeFilterOperatorNumberLessOrEqual,
    #[serde(rename = "VISITOR_ATTRIBUTE_FILTER_OPERATOR_DATE_EQUALS")]
    VisitorAttributeFilterOperatorDateEquals,
    #[serde(rename = "VISITOR_ATTRIBUTE_FILTER_OPERATOR_DATE_BEFORE")]
    VisitorAttributeFilterOperatorDateBefore,
    #[serde(rename = "VISITOR_ATTRIBUTE_FILTER_OPERATOR_DATE_AFTER")]
    VisitorAttributeFilterOperatorDateAfter,
    #[serde(rename = "VISITOR_ATTRIBUTE_FILTER_OPERATOR_DATE_BEFORE_OR_EQUAL")]
    VisitorAttributeFilterOperatorDateBeforeOrEqual,
    #[serde(rename = "VISITOR_ATTRIBUTE_FILTER_OPERATOR_DATE_AFTER_OR_EQUAL")]
    VisitorAttributeFilterOperatorDateAfterOrEqual,
    #[serde(rename = "VISITOR_ATTRIBUTE_FILTER_OPERATOR_BOOLEAN_IS_TRUE")]
    VisitorAttributeFilterOperatorBooleanIsTrue,
    #[serde(rename = "VISITOR_ATTRIBUTE_FILTER_OPERATOR_BOOLEAN_IS_FALSE")]
    VisitorAttributeFilterOperatorBooleanIsFalse,
    #[serde(rename = "VISITOR_ATTRIBUTE_FILTER_OPERATOR_EXISTS")]
    VisitorAttributeFilterOperatorExists,
    #[serde(rename = "VISITOR_ATTRIBUTE_FILTER_OPERATOR_NOT_EXISTS")]
    VisitorAttributeFilterOperatorNotExists,

    /// A value this version of the SDK does not know: the API added it after this release.
    #[serde(rename = "UNKNOWN", other)]
    Unknown,
}

impl std::fmt::Display for VisitorAttributeFilterOperator {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            Self::VisitorAttributeFilterOperatorUnspecified => write!(f, "VISITOR_ATTRIBUTE_FILTER_OPERATOR_UNSPECIFIED"),
            Self::VisitorAttributeFilterOperatorStringEquals => write!(f, "VISITOR_ATTRIBUTE_FILTER_OPERATOR_STRING_EQUALS"),
            Self::VisitorAttributeFilterOperatorStringNotEquals => write!(f, "VISITOR_ATTRIBUTE_FILTER_OPERATOR_STRING_NOT_EQUALS"),
            Self::VisitorAttributeFilterOperatorStringContains => write!(f, "VISITOR_ATTRIBUTE_FILTER_OPERATOR_STRING_CONTAINS"),
            Self::VisitorAttributeFilterOperatorStringNotContains => write!(f, "VISITOR_ATTRIBUTE_FILTER_OPERATOR_STRING_NOT_CONTAINS"),
            Self::VisitorAttributeFilterOperatorStringStartsWith => write!(f, "VISITOR_ATTRIBUTE_FILTER_OPERATOR_STRING_STARTS_WITH"),
            Self::VisitorAttributeFilterOperatorStringEndsWith => write!(f, "VISITOR_ATTRIBUTE_FILTER_OPERATOR_STRING_ENDS_WITH"),
            Self::VisitorAttributeFilterOperatorStringIsEmpty => write!(f, "VISITOR_ATTRIBUTE_FILTER_OPERATOR_STRING_IS_EMPTY"),
            Self::VisitorAttributeFilterOperatorStringIsNotEmpty => write!(f, "VISITOR_ATTRIBUTE_FILTER_OPERATOR_STRING_IS_NOT_EMPTY"),
            Self::VisitorAttributeFilterOperatorNumberEquals => write!(f, "VISITOR_ATTRIBUTE_FILTER_OPERATOR_NUMBER_EQUALS"),
            Self::VisitorAttributeFilterOperatorNumberNotEquals => write!(f, "VISITOR_ATTRIBUTE_FILTER_OPERATOR_NUMBER_NOT_EQUALS"),
            Self::VisitorAttributeFilterOperatorNumberGreaterThan => write!(f, "VISITOR_ATTRIBUTE_FILTER_OPERATOR_NUMBER_GREATER_THAN"),
            Self::VisitorAttributeFilterOperatorNumberLessThan => write!(f, "VISITOR_ATTRIBUTE_FILTER_OPERATOR_NUMBER_LESS_THAN"),
            Self::VisitorAttributeFilterOperatorNumberGreaterOrEqual => write!(f, "VISITOR_ATTRIBUTE_FILTER_OPERATOR_NUMBER_GREATER_OR_EQUAL"),
            Self::VisitorAttributeFilterOperatorNumberLessOrEqual => write!(f, "VISITOR_ATTRIBUTE_FILTER_OPERATOR_NUMBER_LESS_OR_EQUAL"),
            Self::VisitorAttributeFilterOperatorDateEquals => write!(f, "VISITOR_ATTRIBUTE_FILTER_OPERATOR_DATE_EQUALS"),
            Self::VisitorAttributeFilterOperatorDateBefore => write!(f, "VISITOR_ATTRIBUTE_FILTER_OPERATOR_DATE_BEFORE"),
            Self::VisitorAttributeFilterOperatorDateAfter => write!(f, "VISITOR_ATTRIBUTE_FILTER_OPERATOR_DATE_AFTER"),
            Self::VisitorAttributeFilterOperatorDateBeforeOrEqual => write!(f, "VISITOR_ATTRIBUTE_FILTER_OPERATOR_DATE_BEFORE_OR_EQUAL"),
            Self::VisitorAttributeFilterOperatorDateAfterOrEqual => write!(f, "VISITOR_ATTRIBUTE_FILTER_OPERATOR_DATE_AFTER_OR_EQUAL"),
            Self::VisitorAttributeFilterOperatorBooleanIsTrue => write!(f, "VISITOR_ATTRIBUTE_FILTER_OPERATOR_BOOLEAN_IS_TRUE"),
            Self::VisitorAttributeFilterOperatorBooleanIsFalse => write!(f, "VISITOR_ATTRIBUTE_FILTER_OPERATOR_BOOLEAN_IS_FALSE"),
            Self::VisitorAttributeFilterOperatorExists => write!(f, "VISITOR_ATTRIBUTE_FILTER_OPERATOR_EXISTS"),
            Self::VisitorAttributeFilterOperatorNotExists => write!(f, "VISITOR_ATTRIBUTE_FILTER_OPERATOR_NOT_EXISTS"),
            Self::Unknown => write!(f, "UNKNOWN"),
        }
    }
}

impl Default for VisitorAttributeFilterOperator {
    fn default() -> VisitorAttributeFilterOperator {
        Self::VisitorAttributeFilterOperatorUnspecified
    }
}

