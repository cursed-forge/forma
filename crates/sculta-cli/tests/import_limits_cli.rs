//! `--max-faces` / `--max-import-mb`: a binary STL over the default 200000-face cap fails with the face-cap
//! message, and loads (and passes the per-part budget) when the cap is raised.

use std::process::Command;

fn binary_stl(n: u32) -> Vec<u8> {
    let mut b = vec![0u8; 80];
    b.extend_from_slice(&n.to_le_bytes());
    for i in 0..n {
        let x = (i % 1000) as f32 * 2.0;
        let y = (i / 1000) as f32 * 2.0;
        b.extend_from_slice(&[0u8; 12]);
        for (dx, dy) in [(0.0f32, 0.0f32), (1.0, 0.0), (0.0, 1.0)] {
            for v in [x + dx, y + dy, 0.0f32] {
                b.extend_from_slice(&v.to_le_bytes());
            }
        }
        b.extend_from_slice(&[0u8; 2]);
    }
    b
}

#[test]
fn cli_max_faces_and_max_import_mb() {
    let tmp = std::env::temp_dir().join(format!("sculta_cli_import_limits_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);
    std::fs::create_dir_all(&tmp).unwrap();
    let stl = tmp.join("big.stl");
    std::fs::write(&stl, binary_stl(200_001)).unwrap(); // ~10 MB, one triangle over the default cap
    let script = tmp.join("big.sculta");
    std::fs::write(&script, format!("m = load({:?})\n", stl.to_string_lossy())).unwrap();
    let script = script.to_string_lossy().to_string();
    let bin = env!("CARGO_BIN_EXE_sculta");
    let both = |o: &std::process::Output| {
        format!("{}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr))
    };

    // Default caps: refused, and the message names the face cap.
    let out = Command::new(bin).args(["eval", "--no-strict", &script]).output().unwrap();
    assert!(!out.status.success(), "default cap must refuse 200001 faces");
    let text = both(&out);
    assert!(text.contains("binary STL has 200001 triangles"), "got: {text}");
    assert!(!text.contains("neither valid binary"), "got: {text}");

    // Raised face cap: loads, and the part budget follows the same option.
    let out = Command::new(bin).args(["eval", "--no-strict", "--max-faces", "300000", &script]).output().unwrap();
    assert!(out.status.success(), "raised cap must load: {}", both(&out));

    // Byte cap below the file size: refused with the size message.
    let out = Command::new(bin)
        .args(["eval", "--no-strict", "--max-faces", "300000", "--max-import-mb", "1", &script])
        .output()
        .unwrap();
    assert!(!out.status.success());
    assert!(both(&out).contains("STL exceeds max size (1048576 bytes)"), "got: {}", both(&out));

    // inspect takes the same options.
    let out = Command::new(bin)
        .args(["inspect", "--max-faces", "300000", &stl.to_string_lossy()])
        .output()
        .unwrap();
    assert!(out.status.success(), "inspect with raised cap: {}", both(&out));

    // A bad value is a usage error (exit 2).
    let out = Command::new(bin).args(["eval", "--max-faces", "0", &script]).output().unwrap();
    assert_eq!(out.status.code(), Some(2), "got: {}", both(&out));

    let _ = std::fs::remove_dir_all(&tmp);
}
