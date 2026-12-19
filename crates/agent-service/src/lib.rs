//! The headless agent service of MyXterm (MCP-001, ADR-0016): owner lock, endpoint listener with peer checks, the
//! request lifecycle with human approvals, agent SSH connections built from grant pins, and audit writing.
//!
//! It resolves no profiles (the app hands it live profiles from its one resolver) and has no UI: it talks to the app
//! through [`service::Event`]s and [`service::Service::decide`].

#![forbid(unsafe_code)]

pub mod connect;
pub mod exec;
pub mod lock;
#[cfg(any(unix, windows))]
pub mod server;
pub mod service;

pub use service::{
    ApprovalCard, CardKey, CardRelease, Config, DecideError, Event, LiveProfile, PauseReason,
    Profiles, Review, ReviewChanged, Service, ServiceStatus, UserDecision,
};
