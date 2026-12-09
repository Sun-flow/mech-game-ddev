//! The shader is only compiled by the graphics device at run time, so check it here too.

#[test]
fn shader_parses_and_validates() {
    let source = include_str!("../src/shapes.wgsl");
    let module = naga::front::wgsl::parse_str(source).expect("WGSL parses");
    naga::valid::Validator::new(
        naga::valid::ValidationFlags::all(),
        naga::valid::Capabilities::empty(),
    )
    .validate(&module)
    .expect("WGSL validates");
}
