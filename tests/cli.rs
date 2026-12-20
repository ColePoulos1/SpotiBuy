use std::process::Command;

#[test]
fn emits_standalone_svg() {
    for (arg, title) in [("tee", "Tour tee"), ("poster", "Art print")] {
        let result = Command::new(env!("CARGO_BIN_EXE_spotibuy"))
            .arg(arg)
            .output()
            .unwrap();
        assert!(result.status.success());
        let svg = String::from_utf8(result.stdout).unwrap();
        assert!(svg.starts_with("<svg ") && svg.trim_end().ends_with("</svg>"));
        assert!(svg.contains(title));
    }
}

#[test]
fn rejects_bad_arguments_without_emitting_art() {
    for args in [vec![], vec!["vinyl"], vec!["tee", "poster"]] {
        let result = Command::new(env!("CARGO_BIN_EXE_spotibuy"))
            .args(args)
            .output()
            .unwrap();
        assert_eq!(result.status.code(), Some(2));
        assert!(result.stdout.is_empty());
        assert!(String::from_utf8_lossy(&result.stderr).contains("Usage:"));
    }
}
