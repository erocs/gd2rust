use super::*;

#[test]
fn test_empty_file_no_panic() {
    let _ = infer_str("");
}

#[test]
fn test_empty_function_no_panic() {
    let _ = infer_str("func foo():\n    pass\n");
}

#[test]
fn test_unknown_extends_no_panic() {
    let _ = infer_str("extends TotallyMissingClass\n");
}

#[test]
fn test_unknown_type_annotation_no_panic() {
    let _ = infer_str("var x: ThisTypeDoesNotExist\n");
}

#[test]
fn test_complex_file_no_panic() {
    let _ = infer_str(
        "extends Node2D\n\
         var health: int = 100\n\
         var speed: float = 5.0\n\
         const MAX = 200\n\
         signal died\n\
         func _ready():\n\
         \tpass\n\
         func _process(delta: float):\n\
         \tpass\n",
    );
}

#[test]
fn test_multiple_functions_no_panic() {
    let _ = infer_str(
        "func a() -> int:\n    return 1\n\
         func b() -> float:\n    return 1.0\n\
         func c() -> bool:\n    return true\n",
    );
}

#[test]
fn test_deeply_typed_file_no_panic() {
    let _ = infer_str(
        "var a: Array[int]\n\
         var b: Array[float]\n\
         var c: PackedVector3Array\n\
         var d: Dictionary\n",
    );
}

#[test]
fn test_mutually_recursive_unannotated_no_panic() {
    // Mutually recursive functions with no type annotations — the motivating
    // case for InferenceCycle.  The inferrer must not panic regardless of
    // whether it detects the cycle or silently falls back to Variant.
    let _ = infer_str(
        "func foo():\n    return bar()\n\
         func bar():\n    return foo()\n",
    );
}

#[test]
fn test_mutually_recursive_annotated_no_panic() {
    // Same structure but with return-type annotations — cycle is broken by
    // the annotations, so this must also not panic.
    let _ = infer_str(
        "func foo() -> int:\n    return bar()\n\
         func bar() -> int:\n    return foo()\n",
    );
}
