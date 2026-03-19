use super::*;

#[test]
fn test_if_compatible_branches_no_error() {
    let result = infer_str(
        "func foo():\n    var x: int = 0\n    if true:\n        x = 1\n    else:\n        x = 2\n",
    );
    assert!(no_errors(&result));
}

#[test]
fn test_if_incompatible_branches_no_hard_error() {
    // Incompatible branch types widen to Variant — never a hard error
    let result = infer_str(
        "func foo():\n    var x: Variant\n    if true:\n        x = 1\n    else:\n        x = \"hello\"\n",
    );
    assert!(no_errors(&result));
}

#[test]
fn test_match_with_variant_result_no_error() {
    let result = infer_str(
        "func foo(n: int) -> Variant:\n    match n:\n        1:\n            return 1\n        _:\n            return \"other\"\n",
    );
    assert!(no_errors(&result));
}
