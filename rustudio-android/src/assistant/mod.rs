//! Mobile Studio's provider-independent AI integration modules.
//!
//! The Gemini schema adapter is intentionally isolated from the UI and
//! transport layer so it can be unit-tested without a live API key.

pub mod gemini_schema;
