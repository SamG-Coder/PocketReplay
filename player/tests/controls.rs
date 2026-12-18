#[path = "../src/controls.rs"]
mod controls;

#[test]
fn empty_project_has_no_bindings() {
    assert_eq!(
        controls::detect(&instance_format::Project::default()),
        r#"{"keys":[],"mouse":false}"#
    );
}
#[path = "../src/compat.rs"]
mod compat;
#[test]
fn plain_project_needs_no_rewrites() {
    let mut p = instance_format::Project::default();
    let expected = p.clone();
    compat::adapt(&mut p);
    assert!(p == expected);
}

#[path = "../src/images.rs"]
mod images;

#[path = "../src/bodies.rs"]
mod bodies;
#[path = "../src/constraints.rs"]
mod constraints;
