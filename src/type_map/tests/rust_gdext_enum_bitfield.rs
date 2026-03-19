use super::*;

// ── C. Enum — global (no class qualifier) ────────────────────────────────

#[test]
fn test_enum_global_error() {
    let ty = InferredType::Enum { class: None, name: "Error".into() };
    assert_eq!(RustGdextTypeMap.map_type(&ty), "godot::global::Error");
}

#[test]
fn test_enum_global_side() {
    let ty = InferredType::Enum { class: None, name: "Side".into() };
    assert_eq!(RustGdextTypeMap.map_type(&ty), "godot::global::Side");
}

// ── D. Enum — class-scoped ────────────────────────────────────────────────

#[test]
fn test_enum_class_aes_context_mode() {
    // snake("AESContext") == "aes_context"  (leading all-caps acronym)
    let ty = InferredType::Enum { class: Some("AESContext".into()), name: "Mode".into() };
    assert_eq!(
        RustGdextTypeMap.map_type(&ty),
        "godot::classes::aes_context::Mode"
    );
}

#[test]
fn test_enum_class_physics_server_2d_body_mode() {
    // snake("PhysicsServer2D") == "physics_server_2d"
    let ty = InferredType::Enum {
        class: Some("PhysicsServer2D".into()),
        name: "BodyMode".into(),
    };
    assert_eq!(
        RustGdextTypeMap.map_type(&ty),
        "godot::classes::physics_server_2d::BodyMode"
    );
}

#[test]
fn test_enum_class_node_process_mode() {
    // snake("Node") == "node"
    let ty = InferredType::Enum {
        class: Some("Node".into()),
        name: "ProcessMode".into(),
    };
    assert_eq!(
        RustGdextTypeMap.map_type(&ty),
        "godot::classes::node::ProcessMode"
    );
}

// ── E. Bitfield — global ──────────────────────────────────────────────────

#[test]
fn test_bitfield_global_flow_direction() {
    let ty = InferredType::Bitfield { class: None, name: "FlowDirection".into() };
    assert_eq!(RustGdextTypeMap.map_type(&ty), "godot::global::FlowDirection");
}

// ── F. Bitfield — class-scoped ────────────────────────────────────────────

#[test]
fn test_bitfield_class_physics_server_2d_body_mode() {
    let ty = InferredType::Bitfield {
        class: Some("PhysicsServer2D".into()),
        name: "BodyMode".into(),
    };
    assert_eq!(
        RustGdextTypeMap.map_type(&ty),
        "godot::classes::physics_server_2d::BodyMode"
    );
}

#[test]
fn test_bitfield_class_rendering_server_texture_flags() {
    // snake("RenderingServer") == "rendering_server"
    let ty = InferredType::Bitfield {
        class: Some("RenderingServer".into()),
        name: "TextureFlags".into(),
    };
    assert_eq!(
        RustGdextTypeMap.map_type(&ty),
        "godot::classes::rendering_server::TextureFlags"
    );
}

// ── H. TypedArray(Enum(...)) — recursive map_type through enum path ───────

#[test]
fn test_typed_array_of_global_enum() {
    // TypedArray(Enum { class: None, name: "Error" }) → "Array<godot::global::Error>"
    let ty = InferredType::TypedArray(Box::new(
        InferredType::Enum { class: None, name: "Error".into() },
    ));
    assert_eq!(RustGdextTypeMap.map_type(&ty), "Array<godot::global::Error>");
}
