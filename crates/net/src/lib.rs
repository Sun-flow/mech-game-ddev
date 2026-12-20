//! The `Transport` interface and its two transports (SPECS.md sections 5.2
//! and 7.1).
//!
//! Only this crate names the network library and the async runtime (R5.2).
//! Everything else talks to the [`Transport`] interface, so tests replace the
//! network with the in-memory transport (DV2) and a different transport can
//! be added later. `session` uses the types of [`transport`] only and never
//! calls a transport itself: `game` polls it and passes its events in
//! (section 5.4).
//!
//! # Modules and the packages that own them
//!
//! | Module | Holds | Package |
//! | --- | --- | --- |
//! | [`transport`] | The `Transport` trait and its types: the interface | 1 |
//! | [`memory`] | The in-memory transport with the delay model for tests (section 7.8) | 9 |
//! | [`network`] | The network transport on the pinned library (section 7.1) | 10 |
//! | [`shared`] | What both transports do the same way: the length limit of a message, the connection an event is about, the words of a close reason in a diagnostics line | 9 and 10 |
//!
//! Package 1 wrote every public type and signature; packages 9 and 10 each
//! fill in the bodies of their own module and change nothing outside it. An
//! interface changes only in a pull request of its own (section 15.6).

#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub(crate) mod memory;
pub(crate) mod network;
pub(crate) mod shared;
pub(crate) mod transport;

pub use memory::DelayModel;
pub use memory::MemoryNetwork;
pub use memory::MemoryTransport;
pub use network::NetworkConfig;
pub use network::NetworkTransport;
pub use shared::close_reason_fields;
pub use transport::CloseReason;
pub use transport::ConnectError;
pub use transport::ConnectionId;
pub use transport::HostError;
pub use transport::SendError;
pub use transport::Transport;
pub use transport::TransportEvent;
