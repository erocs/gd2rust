use super::*;

#[test]
fn test_platform_fields_are_public() {
    let p = Platform {
        os: "windows".into(),
        arch: "x86_64".into(),
        build: "release".into(),
        lib_path: "res://bin/game.dll".into(),
    };
    assert_eq!(p.os, "windows");
    assert_eq!(p.arch, "x86_64");
    assert_eq!(p.build, "release");
    assert_eq!(p.lib_path, "res://bin/game.dll");
}

#[test]
fn test_platform_is_debug() {
    let p = Platform {
        os: "linux".into(),
        arch: "x86_64".into(),
        build: "debug".into(),
        lib_path: "res://bin/game.so".into(),
    };
    let _ = format!("{p:?}");
}

#[test]
fn test_platform_is_clone() {
    let p = Platform {
        os: "linux".into(),
        arch: "x86_64".into(),
        build: "release".into(),
        lib_path: "res://bin/game.so".into(),
    };
    let _cloned = p.clone();
}

#[test]
fn test_platform_is_eq() {
    let a = Platform {
        os: "linux".into(),
        arch: "x86_64".into(),
        build: "release".into(),
        lib_path: "res://bin/game.so".into(),
    };
    let b = a.clone();
    assert_eq!(a, b);
}

#[test]
fn test_platform_ne_different_os() {
    let a = Platform { os: "linux".into(), arch: "x86_64".into(), build: "release".into(), lib_path: "x".into() };
    let b = Platform { os: "windows".into(), arch: "x86_64".into(), build: "release".into(), lib_path: "x".into() };
    assert_ne!(a, b);
}

#[test]
fn test_native_defaults_is_nonempty() {
    let platforms = Platform::native_defaults("my_game");
    assert!(!platforms.is_empty());
}

#[test]
fn test_native_defaults_includes_windows_x86_64() {
    let platforms = Platform::native_defaults("my_game");
    let has_windows = platforms.iter().any(|p| p.os == "windows" && p.arch == "x86_64");
    assert!(has_windows, "expected a windows/x86_64 entry in native_defaults");
}

#[test]
fn test_native_defaults_includes_linux_x86_64() {
    let platforms = Platform::native_defaults("my_game");
    let has_linux = platforms.iter().any(|p| p.os == "linux" && p.arch == "x86_64");
    assert!(has_linux, "expected a linux/x86_64 entry in native_defaults");
}

#[test]
fn test_native_defaults_includes_macos_arm64() {
    let platforms = Platform::native_defaults("my_game");
    let has_mac_arm = platforms.iter().any(|p| p.os == "macos" && p.arch == "arm64");
    assert!(has_mac_arm, "expected a macos/arm64 entry in native_defaults");
}

#[test]
fn test_native_defaults_includes_macos_x86_64() {
    let platforms = Platform::native_defaults("my_game");
    let has_mac_x64 = platforms.iter().any(|p| p.os == "macos" && p.arch == "x86_64");
    assert!(has_mac_x64, "expected a macos/x86_64 entry in native_defaults");
}

#[test]
fn test_native_defaults_lib_paths_contain_project_name() {
    let platforms = Platform::native_defaults("my_game");
    let all_contain_name = platforms.iter().all(|p| p.lib_path.contains("my_game"));
    assert!(all_contain_name, "all lib_paths should contain the project name");
}

#[test]
fn test_native_defaults_lib_paths_start_with_res() {
    let platforms = Platform::native_defaults("my_game");
    let all_res = platforms.iter().all(|p| p.lib_path.starts_with("res://"));
    assert!(all_res, "all lib_paths should be res:// URIs");
}
