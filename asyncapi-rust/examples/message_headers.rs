//! Message headers and correlation IDs
//!
//! Demonstrates `headers = Type`, which describes a message's application
//! headers with a Rust type, and `correlation_id(...)`, which says where to find
//! the ID that matches an answer to its question.
//!
//! Run with: `cargo run --example message_headers`

use asyncapi_rust::{AsyncApi, ToAsyncApiMessage, schemars::JsonSchema};
use serde::{Deserialize, Serialize};

/// How urgently a question needs an answer
#[derive(Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Priority {
    Low,
    High,
}

/// Headers sent with every question
#[derive(Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct QuestionHeaders {
    /// Set by the client, echoed in the answer
    pub correlation_id: String,
    /// Defaults to low
    pub priority: Option<Priority>,
}

/// A question, correlated through its headers
#[derive(Serialize, Deserialize, JsonSchema, ToAsyncApiMessage)]
#[asyncapi(
    summary = "Ask a question",
    headers = QuestionHeaders,
    correlation_id(
        location = "$message.header#/correlationId",
        description = "Matches an answer to its question"
    )
)]
pub struct Question {
    pub text: String,
}

/// An answer, correlated through a payload field
#[derive(Serialize, Deserialize, JsonSchema, ToAsyncApiMessage)]
#[serde(tag = "type")]
pub enum Answer {
    #[asyncapi(
        summary = "The answer",
        correlation_id(location = "$message.payload#/question_id")
    )]
    Answered { question_id: String, text: String },
}

#[derive(AsyncApi)]
#[asyncapi(title = "Question API", version = "1.0.0")]
#[asyncapi_channel(name = "questions", address = "/questions")]
#[asyncapi_channel(name = "answers", address = "/answers")]
#[asyncapi_operation(
    name = "ask",
    action = "send",
    channel = "questions",
    messages = [Question],
    reply(channel = "answers", messages = [Answer])
)]
pub struct QuestionApi;

fn main() {
    let spec = QuestionApi::asyncapi_spec();
    println!("{}", serde_json::to_string_pretty(&spec).unwrap());
}
