use super::*;

#[test]
fn test_int_maps_to_i64() {
    let tm = RustGdextTypeMap;
    assert_eq!(tm.map_type(&InferredType::Int), "i64");
}

#[test]
fn test_float_maps_to_f64() {
    let tm = RustGdextTypeMap;
    assert_eq!(tm.map_type(&InferredType::Float), "f64");
}

#[test]
fn test_bool_maps_to_bool() {
    let tm = RustGdextTypeMap;
    assert_eq!(tm.map_type(&InferredType::Bool), "bool");
}

#[test]
fn test_gdstring_maps_to_gstring() {
    let tm = RustGdextTypeMap;
    assert_eq!(tm.map_type(&InferredType::GdString), "GString");
}

#[test]
fn test_stringname_maps_to_stringname() {
    let tm = RustGdextTypeMap;
    assert_eq!(tm.map_type(&InferredType::StringName), "StringName");
}

#[test]
fn test_nodepath_maps_to_nodepath() {
    let tm = RustGdextTypeMap;
    assert_eq!(tm.map_type(&InferredType::NodePath), "NodePath");
}
