use super::*;

#[test]
fn test_type_expr_named_int() {
    let f = first_func("func f(x: int):\n    pass\n");
    let hint = f.params[0].type_hint.as_ref().unwrap();
    assert_eq!(hint.name(), "int");
}

#[test]
fn test_type_expr_named_class() {
    let f = first_func("func f(n: Node2D):\n    pass\n");
    let hint = f.params[0].type_hint.as_ref().unwrap();
    assert_eq!(hint.name(), "Node2D");
}

#[test]
fn test_type_expr_parameterized_array_int() {
    let cv = first_class_var("var items: Array[int]\n");
    let hint = cv.type_hint.as_ref().unwrap();
    assert!(matches!(hint, TypeExpr::Parameterized(ref name, ref params)
        if name.value == "Array" && params.len() == 1
    ));
    if let TypeExpr::Parameterized(_, params) = hint {
        assert!(matches!(&params[0], TypeExpr::Named(ref s) if s.value == "int"));
    }
}

#[test]
fn test_type_expr_named_span_is_set() {
    let f = first_func("func f(x: int):\n    pass\n");
    let hint = f.params[0].type_hint.as_ref().unwrap();
    // span should have the test file
    assert_eq!(hint.span().file, test_file());
}

#[test]
fn test_type_expr_nested_parameterized_array_of_array() {
    // Array[Array[int]] should produce Parameterized("Array", [Parameterized("Array", [Named("int")])])
    let cv = first_class_var("var grid: Array[Array[int]]\n");
    let hint = cv.type_hint.as_ref().unwrap();
    match hint {
        TypeExpr::Parameterized(outer_name, outer_params) => {
            assert_eq!(outer_name.value, "Array");
            assert_eq!(outer_params.len(), 1);
            match &outer_params[0] {
                TypeExpr::Parameterized(inner_name, inner_params) => {
                    assert_eq!(inner_name.value, "Array");
                    assert_eq!(inner_params.len(), 1);
                    assert!(
                        matches!(&inner_params[0], TypeExpr::Named(ref s) if s.value == "int"),
                        "innermost type should be Named(int)",
                    );
                }
                _ => panic!("expected inner Parameterized type"),
            }
        }
        _ => panic!("expected outer Parameterized type"),
    }
}
