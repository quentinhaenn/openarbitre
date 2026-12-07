//! Multi-provider AI adapter: the `Ai` port by the system `curl` (ST-30, `.ctdd/stories/ST-30/`).

pub mod adapter;
pub mod consent;
pub mod provider;
pub mod wire;

pub use wire::request;

pub use adapter::Adapter;
