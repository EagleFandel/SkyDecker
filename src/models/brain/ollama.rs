//! Ollama's native /api/chat stream uses NDJSON and object-valued arguments.
//! Older servers omit tool IDs. Give control a local ID and reply by tool name.
use serde_json::{Value, json};
use uuid::Uuid;

use super::{
    ModelError,
    chat::{Call, Reply},
    transport::invalid_response,
};
use crate::models::Metrics;

fn per_second(count: u64, duration_ns: u64) -> f64 {
    if duration_ns == 0 {
        0.
    } else {
        count as f64 / (duration_ns as f64 / 1e9)
    }
}

fn count(value: &Value) -> u64 {
    value.as_u64().unwrap_or(0)
}

/// Ollama reports real decode and prompt timings only on its final chunk.
fn absorb_metrics(reply: &mut Reply, record: &Value) {
    if record.get("eval_count").is_none() && record.get("eval_duration").is_none() {
        return;
    }
    let completion_tokens = count(&record["eval_count"]);
    let eval_duration = count(&record["eval_duration"]);
    let prompt_tokens = count(&record["prompt_eval_count"]);
    let prompt_eval_duration = count(&record["prompt_eval_duration"]);
    reply.metrics = Some(Metrics {
        tokens_per_sec: per_second(completion_tokens, eval_duration),
        completion_tokens: completion_tokens.min(u64::from(u32::MAX)) as u32,
        prompt_tokens: prompt_tokens.min(u64::from(u32::MAX)) as u32,
        prompt_tokens_per_sec: per_second(prompt_tokens, prompt_eval_duration),
        total_ms: count(&record["total_duration"]) / 1_000_000,
        load_ms: count(&record["load_duration"]) / 1_000_000,
        live: false,
    });
}

pub(super) fn absorb(reply: &mut Reply, record: &Value) -> Result<bool, ModelError> {
    let message = &record["message"];
    if let Some(text) = message["content"].as_str() {
        reply.text.push_str(text);
    }
    if let Some(thinking) = message["thinking"].as_str() {
        reply.reasoning.get_or_insert_default().push_str(thinking);
    }
    if let Some(calls) = message["tool_calls"].as_array() {
        for call in calls {
            let function = &call["function"];
            let id = call["id"]
                .as_str()
                .map(str::to_owned)
                .unwrap_or_else(|| Uuid::new_v4().to_string());
            let name = function["name"]
                .as_str()
                .ok_or_else(invalid_response)?
                .to_owned();
            let arguments = function["arguments"].to_string();
            let index = reply.calls.len() as u64;
            reply.calls.insert(
                index,
                Call {
                    id,
                    name,
                    arguments,
                    extra_content: None,
                },
            );
        }
    }
    if record["done_reason"] == "length" {
        return Err(ModelError::Protocol("Incomplete Ollama response".into()));
    }
    let done = record["done"].as_bool().ok_or_else(invalid_response)?;
    if done {
        absorb_metrics(reply, record);
    }
    Ok(done)
}

pub(super) fn assistant(reply: &Reply) -> Result<Value, ModelError> {
    let mut message = json!({"role":"assistant","content":reply.text});
    if let Some(thinking) = &reply.reasoning {
        message["thinking"] = json!(thinking);
    }
    if !reply.calls.is_empty() {
        let mut calls = Vec::new();
        for call in reply.calls.values() {
            calls.push(json!({"function":{"name":call.name,"arguments":call.args()?}}));
        }
        message["tool_calls"] = Value::Array(calls);
    }
    Ok(message)
}
