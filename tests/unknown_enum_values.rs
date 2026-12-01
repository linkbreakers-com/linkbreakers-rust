use linkbreakers::models::{self, workflow_step::EventAction};

#[test]
fn a_step_type_added_after_the_release_does_not_break_listing_the_workflow() {
    let response: models::ListWorkflowStepsResponse = serde_json::from_str(
        r#"{"workflowSteps":[{"id":"a","eventAction":"EVENT_ACTION_CLIENT_REDIRECT"},{"id":"b","eventAction":"EVENT_ACTION_SOMETHING_NEW"}]}"#,
    )
    .expect("a response holding an enum value this SDK does not know still parses");

    let steps = response.workflow_steps.expect("workflowSteps");
    assert_eq!(steps.len(), 2);
    assert_eq!(steps[0].event_action, Some(EventAction::EventActionClientRedirect));
    assert_eq!(steps[1].id.as_deref(), Some("b"));
    assert_eq!(steps[1].event_action, Some(EventAction::Unknown));
}

#[test]
fn an_enum_schema_maps_a_value_added_after_the_release_to_unknown() {
    let code: models::SocketErrorCode =
        serde_json::from_str(r#""SOCKET_ERROR_CODE_SOMETHING_NEW""#).expect("parses");
    assert_eq!(code, models::SocketErrorCode::Unknown);

    let known: models::SocketErrorCode =
        serde_json::from_str(r#""SOCKET_ERROR_CODE_FORBIDDEN""#).expect("parses");
    assert_eq!(known, models::SocketErrorCode::SocketErrorCodeForbidden);
    assert_eq!(known.to_string(), "SOCKET_ERROR_CODE_FORBIDDEN");
}
