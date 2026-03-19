use super::*;

#[test]
fn test_extension_class_itself_is_registered() {
    // The *Extension class must still appear in the registry — only its
    // C-pointer methods are removed, not the class itself.
    let r = ClassRegistry::build(RegistryConfig::builtin_only()).unwrap();
    assert!(r.is_known("TextServerExtension"), "TextServerExtension should be in registry");
}

#[test]
fn test_extension_class_methods_exclude_c_pointer_methods() {
    // TextServerExtension has 241 methods in the raw JSON, of which 2 have C-pointer args
    // (_font_set_data_ptr and _shaped_text_get_carets).
    // After filtering those 2 out, the registry entry must have exactly 239 methods.
    let r = ClassRegistry::build(RegistryConfig::builtin_only()).unwrap();
    let entry = r.get("TextServerExtension").expect("TextServerExtension should be in registry");
    assert_eq!(
        entry.methods.len(),
        239,
        "TextServerExtension should have 239 methods after removing 2 C-pointer methods; \
         got {}",
        entry.methods.len()
    );
}

#[test]
fn test_extension_class_c_pointer_method_not_present() {
    // _font_set_data_ptr takes a `const uint8_t*` argument and must be excluded.
    let r = ClassRegistry::build(RegistryConfig::builtin_only()).unwrap();
    assert!(
        r.resolve_method("TextServerExtension", "_font_set_data_ptr").is_none(),
        "_font_set_data_ptr has a C-pointer arg and must not appear in the registry"
    );
}
