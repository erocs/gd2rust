use super::*;

fn env_with_local(name: &str, ty: InferredType) -> TypeEnv {
    let mut b = TypeEnvBuilder::new();
    b.insert_local(name.to_string(), ty);
    b.build()
}

// ── lookup miss ──────────────────────────────────────────────────────────

#[test]
fn test_type_env_lookup_miss_on_empty_env() {
    let env = TypeEnvBuilder::new().build();
    assert!(env.lookup("nonexistent").is_none());
}

#[test]
fn test_type_env_lookup_miss_name_not_present() {
    let env = env_with_local("x", InferredType::Int);
    assert!(env.lookup("y").is_none());
}

// ── lookup hit ───────────────────────────────────────────────────────────

#[test]
fn test_type_env_lookup_hit_returns_correct_type() {
    let env = env_with_local("hp", InferredType::Int);
    assert_eq!(env.lookup("hp"), Some(&InferredType::Int));
}

#[test]
fn test_type_env_lookup_hit_class_type() {
    let env = env_with_local("node", InferredType::Class("Node2D".into()));
    assert_eq!(env.lookup("node"), Some(&InferredType::Class("Node2D".into())));
}
