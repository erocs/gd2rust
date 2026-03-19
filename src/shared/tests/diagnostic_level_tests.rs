use super::*;

#[test]
fn test_diagnostic_level_variants_distinct() {
    assert_ne!(DiagnosticLevel::Error, DiagnosticLevel::Warning);
    assert_ne!(DiagnosticLevel::Error, DiagnosticLevel::Note);
    assert_ne!(DiagnosticLevel::Warning, DiagnosticLevel::Note);
}

#[test]
fn test_diagnostic_level_clone_eq() {
    assert_eq!(DiagnosticLevel::Error.clone(), DiagnosticLevel::Error);
    assert_eq!(DiagnosticLevel::Warning.clone(), DiagnosticLevel::Warning);
    assert_eq!(DiagnosticLevel::Note.clone(), DiagnosticLevel::Note);
}

#[test]
fn test_diagnostic_level_debug() {
    let _ = format!("{:?}", DiagnosticLevel::Error);
    let _ = format!("{:?}", DiagnosticLevel::Warning);
    let _ = format!("{:?}", DiagnosticLevel::Note);
}
