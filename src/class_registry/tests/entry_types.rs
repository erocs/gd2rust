use super::*;
use std::collections::HashMap;

#[test]
fn test_class_source_builtin_is_clone() {
    let src = ClassSource::Builtin;
    assert_eq!(src, src.clone());
}

#[test]
fn test_class_source_user_defined_stores_path() {
    let path = PathBuf::from("player.gd");
    let src = ClassSource::UserDefined { file: path.clone() };
    if let ClassSource::UserDefined { file } = &src {
        assert_eq!(file, &path);
    } else {
        panic!("wrong variant");
    }
}

#[test]
fn test_class_source_extension_stores_path() {
    let path = PathBuf::from("plugin.json");
    let src = ClassSource::Extension { file: path.clone() };
    if let ClassSource::Extension { file } = &src {
        assert_eq!(file, &path);
    } else {
        panic!("wrong variant");
    }
}

#[test]
fn test_class_source_partial_eq_builtin() {
    assert_eq!(ClassSource::Builtin, ClassSource::Builtin);
}

#[test]
fn test_class_source_partial_eq_different_variants() {
    assert_ne!(
        ClassSource::Builtin,
        ClassSource::UserDefined { file: PathBuf::from("x.gd") },
    );
}

#[test]
fn test_class_source_debug_is_non_empty() {
    let s = format!("{:?}", ClassSource::Builtin);
    assert!(!s.is_empty());
}

#[test]
fn test_param_entry_stores_name_and_type() {
    let p = ParamEntry { name: "speed".into(), ty: InferredType::Float, meta: None };
    assert_eq!(p.name, "speed");
    assert_eq!(p.ty, InferredType::Float);
}

#[test]
fn test_param_entry_is_clone() {
    let p = ParamEntry { name: "x".into(), ty: InferredType::Int, meta: None };
    assert_eq!(p, p.clone());
}

#[test]
fn test_param_entry_partial_eq() {
    let a = ParamEntry { name: "x".into(), ty: InferredType::Int, meta: None };
    let b = ParamEntry { name: "x".into(), ty: InferredType::Int, meta: None };
    let c = ParamEntry { name: "y".into(), ty: InferredType::Int, meta: None };
    assert_eq!(a, b);
    assert_ne!(a, c);
}

#[test]
fn test_method_entry_fields() {
    let m = MethodEntry {
        name: "take_damage".into(),
        params: vec![ParamEntry { name: "amount".into(), ty: InferredType::Int, meta: None }],
        return_type: InferredType::Void,
        is_const: false,
        is_vararg: false,
        is_virtual: false,
        is_required: false,
        is_static: false,
    };
    assert_eq!(m.name, "take_damage");
    assert_eq!(m.params.len(), 1);
    assert_eq!(m.return_type, InferredType::Void);
    assert!(!m.is_virtual);
    assert!(!m.is_required);
    assert!(!m.is_static);
}

#[test]
fn test_method_entry_virtual_and_required_flags() {
    let m = MethodEntry {
        name: "_process".into(),
        params: vec![ParamEntry { name: "delta".into(), ty: InferredType::Float, meta: None }],
        return_type: InferredType::Void,
        is_const: false,
        is_vararg: false,
        is_virtual: true,
        is_required: true,
        is_static: false,
    };
    assert!(m.is_virtual);
    assert!(m.is_required);
}

#[test]
fn test_method_entry_static_flag() {
    let m = MethodEntry {
        name: "create".into(),
        params: vec![],
        return_type: InferredType::Void,
        is_const: false,
        is_vararg: false,
        is_virtual: false,
        is_required: false,
        is_static: true,
    };
    assert!(m.is_static);
}

#[test]
fn test_method_entry_is_clone() {
    let m = MethodEntry {
        name: "foo".into(),
        params: vec![],
        return_type: InferredType::Int,
        is_const: false,
        is_vararg: false,
        is_virtual: false,
        is_required: false,
        is_static: false,
    };
    assert_eq!(m, m.clone());
}

#[test]
fn test_property_entry_fields() {
    let p = PropertyEntry { name: "speed".into(), ty: InferredType::Float, getter_method: String::new(), setter_method: None, is_readonly: false };
    assert_eq!(p.name, "speed");
    assert_eq!(p.ty, InferredType::Float);
    assert!(!p.is_readonly);
}

#[test]
fn test_property_entry_readonly_flag() {
    let p = PropertyEntry { name: "position".into(), ty: InferredType::Vector2, getter_method: "get_position".into(), setter_method: None, is_readonly: true };
    assert!(p.is_readonly);
}

#[test]
fn test_property_entry_is_clone() {
    let p = PropertyEntry { name: "x".into(), ty: InferredType::Float, getter_method: String::new(), setter_method: None, is_readonly: false };
    assert_eq!(p, p.clone());
}

#[test]
fn test_signal_entry_fields() {
    let s = SignalEntry {
        name: "health_changed".into(),
        params: vec![
            ParamEntry { name: "old_hp".into(), ty: InferredType::Int, meta: None },
            ParamEntry { name: "new_hp".into(), ty: InferredType::Int, meta: None },
        ],
    };
    assert_eq!(s.name, "health_changed");
    assert_eq!(s.params.len(), 2);
}

#[test]
fn test_signal_entry_no_params() {
    let s = SignalEntry { name: "died".into(), params: vec![] };
    assert!(s.params.is_empty());
}

#[test]
fn test_signal_entry_is_clone() {
    let s = SignalEntry { name: "died".into(), params: vec![] };
    assert_eq!(s, s.clone());
}

#[test]
fn test_class_entry_fields() {
    let e = ClassEntry {
        name: "Player".into(),
        parent: Some("CharacterBody2D".into()),
        methods: vec![],
        properties: vec![],
        signals: vec![],
        source: ClassSource::UserDefined { file: PathBuf::from("player.gd") },
        is_singleton: false,
        enum_constants: HashMap::new(),
    };
    assert_eq!(e.name, "Player");
    assert_eq!(e.parent, Some("CharacterBody2D".into()));
    assert!(!e.is_singleton);
}

#[test]
fn test_class_entry_object_has_no_parent() {
    let e = ClassEntry {
        name: "Object".into(),
        parent: None,
        methods: vec![],
        properties: vec![],
        signals: vec![],
        source: ClassSource::Builtin,
        is_singleton: false,
        enum_constants: HashMap::new(),
    };
    assert!(e.parent.is_none());
}

#[test]
fn test_class_entry_singleton_flag() {
    let e = ClassEntry {
        name: "Input".into(),
        parent: Some("Object".into()),
        methods: vec![],
        properties: vec![],
        signals: vec![],
        source: ClassSource::Builtin,
        is_singleton: true,
        enum_constants: HashMap::new(),
    };
    assert!(e.is_singleton);
}

#[test]
fn test_class_entry_is_clone() {
    let e = ClassEntry {
        name: "Node".into(),
        parent: Some("Object".into()),
        methods: vec![],
        properties: vec![],
        signals: vec![],
        source: ClassSource::Builtin,
        is_singleton: false,
        enum_constants: HashMap::new(),
    };
    assert_eq!(e, e.clone());
}

#[test]
fn test_class_entry_debug_is_non_empty() {
    let e = ClassEntry {
        name: "Node".into(),
        parent: None,
        methods: vec![],
        properties: vec![],
        signals: vec![],
        source: ClassSource::Builtin,
        is_singleton: false,
        enum_constants: HashMap::new(),
    };
    assert!(!format!("{:?}", e).is_empty());
}
