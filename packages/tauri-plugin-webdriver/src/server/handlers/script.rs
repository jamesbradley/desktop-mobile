use std::sync::Arc;

use axum::extract::{Path, State};
use axum::Json;
use serde::Deserialize;
use serde_json::Value;
use tauri::Runtime;

use crate::server::response::{WebDriverErrorResponse, WebDriverResponse, WebDriverResult};
use crate::server::AppState;
use crate::webdriver::element::ELEMENT_KEY;

#[derive(Debug, Deserialize)]
pub struct ExecuteScriptRequest {
    pub script: String,
    #[serde(default)]
    pub args: Vec<Value>,
}

/// POST `/session/{session_id}/execute/sync` - Execute synchronous script
pub async fn execute_sync<R: Runtime + 'static>(
    State(state): State<Arc<AppState<R>>>,
    Path(session_id): Path<String>,
    Json(request): Json<ExecuteScriptRequest>,
) -> WebDriverResult {
    let sessions = state.sessions.read().await;
    let session = sessions.get(&session_id)?;
    let current_window = session.current_window.clone();
    let timeouts = session.timeouts.clone();
    let frame_context = session.frame_context.clone();
    drop(sessions);

    let executor = state.get_executor_for_window(&current_window, timeouts, frame_context)?;
    let result = executor
        .execute_script(&request.script, &request.args)
        .await?;
    register_returned_elements(&state, &session_id, &result).await?;
    Ok(WebDriverResponse::success(result))
}

/// POST `/session/{session_id}/execute/async` - Execute asynchronous script
pub async fn execute_async<R: Runtime + 'static>(
    State(state): State<Arc<AppState<R>>>,
    Path(session_id): Path<String>,
    Json(request): Json<ExecuteScriptRequest>,
) -> WebDriverResult {
    let sessions = state.sessions.read().await;
    let session = sessions.get(&session_id)?;
    let current_window = session.current_window.clone();
    let timeouts = session.timeouts.clone();
    let frame_context = session.frame_context.clone();
    drop(sessions);

    let executor = state.get_executor_for_window(&current_window, timeouts, frame_context)?;
    let result = executor
        .execute_async_script(&request.script, &request.args)
        .await?;
    register_returned_elements(&state, &session_id, &result).await?;
    Ok(WebDriverResponse::success(result))
}

/// Register every web element reference in a script result with the session's
/// `ElementStore`.
///
/// The execute wrapper serialises returned DOM nodes into references whose ids
/// it mints in the page (W3C §13.2.1 JSON clone). Element commands resolve ids
/// through the store and answer `no such element` for ids it has not seen, so
/// a reference minted in the page is unusable until the server registers it —
/// the fix is two-sided by design.
async fn register_returned_elements<R: Runtime>(
    state: &Arc<AppState<R>>,
    session_id: &str,
    result: &Value,
) -> Result<(), WebDriverErrorResponse> {
    let mut ids = Vec::new();
    collect_element_ids(result, &mut ids);
    if ids.is_empty() {
        return Ok(());
    }

    let mut sessions = state.sessions.write().await;
    let session = sessions.get_mut(session_id)?;
    for id in &ids {
        session.elements.register(id);
    }
    Ok(())
}

/// Walk a script result and collect the ids of every web element reference.
/// A reference object is a leaf — its only meaningful key is the element
/// identifier, so there is nothing further to walk inside it.
fn collect_element_ids(value: &Value, ids: &mut Vec<String>) {
    match value {
        Value::Array(items) => {
            for item in items {
                collect_element_ids(item, ids);
            }
        }
        Value::Object(map) => {
            if let Some(id) = map.get(ELEMENT_KEY).and_then(Value::as_str) {
                ids.push(id.to_string());
            } else {
                for item in map.values() {
                    collect_element_ids(item, ids);
                }
            }
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn collects_a_top_level_element_reference() {
        let result = serde_json::json!({ ELEMENT_KEY: "abc-123" });
        let mut ids = Vec::new();
        collect_element_ids(&result, &mut ids);
        assert_eq!(ids, vec!["abc-123"]);
    }

    #[test]
    fn collects_references_nested_in_arrays_and_objects() {
        let result = serde_json::json!([
            { ELEMENT_KEY: "first" },
            { "wrapper": { "deep": [{ ELEMENT_KEY: "second" }] } },
            "a string",
            42,
        ]);
        let mut ids = Vec::new();
        collect_element_ids(&result, &mut ids);
        assert_eq!(ids, vec!["first", "second"]);
    }

    #[test]
    fn ignores_values_without_references() {
        let result = serde_json::json!({ "title": "page", "count": 3, "flags": [true, null] });
        let mut ids = Vec::new();
        collect_element_ids(&result, &mut ids);
        assert!(ids.is_empty());
    }

    #[test]
    fn does_not_walk_inside_a_reference_object() {
        // A reference is a leaf: even if extra keys ride along, nothing inside
        // it is another result value.
        let result = serde_json::json!({ ELEMENT_KEY: "outer", "extra": { ELEMENT_KEY: "inner" } });
        let mut ids = Vec::new();
        collect_element_ids(&result, &mut ids);
        assert_eq!(ids, vec!["outer"]);
    }
}
