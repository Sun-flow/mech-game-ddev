//! The shape of the `Transport` interface (SPECS.md section 5.2). These
//! tests pass by compiling; they call no placeholder.

use net::{MemoryTransport, NetworkTransport, Transport};

fn is_a_transport<T: Transport>() {}

/// R5.2: everything else talks to the interface, so both transports stand
/// behind it.
#[test]
fn both_transports_implement_the_interface() {
    is_a_transport::<MemoryTransport>();
    is_a_transport::<NetworkTransport>();
}

/// `game` holds whichever transport is in use behind one type, so the
/// interface must work as a trait object.
#[test]
fn the_interface_works_as_a_trait_object() {
    fn takes_any(_transport: Option<&mut dyn Transport>) {}
    takes_any(None);
}
