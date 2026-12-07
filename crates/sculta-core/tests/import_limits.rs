//! Import caps: defaults, `set_import_limits`, and the binary STL error over the face cap.
//! Everything is in ONE test function: the caps are process-wide, and tests in a file run in parallel threads.

use sculta_core::import::{
    import_limits, read_stl_bytes, set_import_limits, DEFAULT_MAX_IMPORT_BYTES, DEFAULT_MAX_IMPORT_FACES,
};

/// Binary STL of `n` small separate triangles (not closed; only the import is under test).
fn binary_stl(n: u32) -> Vec<u8> {
    let mut b = vec![0u8; 80];
    b.extend_from_slice(&n.to_le_bytes());
    for i in 0..n {
        let x = (i % 1000) as f32 * 2.0;
        let y = (i / 1000) as f32 * 2.0;
        b.extend_from_slice(&[0u8; 12]); // normal
        for (dx, dy) in [(0.0f32, 0.0f32), (1.0, 0.0), (0.0, 1.0)] {
            for v in [x + dx, y + dy, 0.0f32] {
                b.extend_from_slice(&v.to_le_bytes());
            }
        }
        b.extend_from_slice(&[0u8; 2]); // attribute byte count
    }
    b
}

#[test]
fn import_caps_are_settable_and_a_large_binary_stl_names_the_face_cap() {
    assert_eq!(import_limits(), (DEFAULT_MAX_IMPORT_BYTES, DEFAULT_MAX_IMPORT_FACES), "defaults unchanged");

    let stl = binary_stl(12);
    assert_eq!(read_stl_bytes(&stl).expect("12 triangles load at the defaults").faces.len(), 12);

    // Over the face cap: the error must name the cap, not claim the file is not a binary STL.
    set_import_limits(0, 10);
    assert_eq!(import_limits(), (DEFAULT_MAX_IMPORT_BYTES, 10), "0 keeps the byte cap");
    let err = read_stl_bytes(&stl).expect_err("12 > 10 faces must fail");
    assert!(err.contains("binary STL has 12 triangles"), "got: {err}");
    assert!(err.contains("max face budget (10)"), "got: {err}");
    assert!(!err.contains("neither valid binary"), "got: {err}");

    // Raised cap: the same bytes load.
    set_import_limits(0, 100);
    assert_eq!(read_stl_bytes(&stl).expect("12 <= 100 faces").faces.len(), 12);

    // Byte cap.
    set_import_limits(100, 0);
    let err = read_stl_bytes(&stl).expect_err("684 bytes > 100");
    assert!(err.contains("STL exceeds max size (100 bytes)"), "got: {err}");

    // A damaged file (header count larger than the data) is still refused.
    set_import_limits(DEFAULT_MAX_IMPORT_BYTES, DEFAULT_MAX_IMPORT_FACES);
    let mut cut = binary_stl(12);
    cut[80..84].copy_from_slice(&40u32.to_le_bytes());
    assert!(read_stl_bytes(&cut).is_err(), "a cut-short binary STL must not load");

    assert_eq!(import_limits(), (DEFAULT_MAX_IMPORT_BYTES, DEFAULT_MAX_IMPORT_FACES));
}
