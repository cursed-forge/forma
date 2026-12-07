# CursedForge fork of Sculta

This repository is a fork of [wrong-nebula/sculta](https://github.com/wrong-nebula/sculta), kept by the CursedForge project.

## Branches

- `main` is a clean copy of the upstream default branch. We do not commit to it.
- `cursedforge/main` holds all our changes. Each change comes from a topic branch `cursedforge/<topic>` through a pull request.

## Our changes

### `cursedforge/print-limits`: import caps for trusted high-poly files

Sculta refuses an imported file over 32 MiB and a mesh or part over 200,000 faces. These caps protect `sculta-server` and the MCP server, which import untrusted uploads. A 3D print model is often 1 to 2 million triangles and 80 MB, so the CLI could not load it.

- New CLI options for `eval`, `lint`, `render`, `draw` and `inspect`:
  - `--max-faces N`: the face cap of imports and of each part (default 200000).
  - `--max-import-mb N`: the size cap of an imported file in MiB (default 32).
- New library calls `sculta_core::import::set_import_limits(max_bytes, max_faces)` and `import_limits()`. The defaults do not change. A host that imports untrusted data keeps them.
- A valid binary STL over the face cap now gets the error `binary STL has N triangles, exceeding max face budget (...)`. Before, it fell through to the ASCII reader and got `STL is neither valid binary nor UTF-8 ASCII`, which hid the real cause.

Example, a print model clean-up (voxel remesh, then decimate to a game budget):

```bash
sculta eval --unit mm --no-strict --max-faces 5000000 --max-import-mb 512 --out door.glb --render door.png door.sculta
```

```
m = load("door.stl")
  | remesh(voxel_size=0.2)
  | decimate(faces=20000)
```

Tests: `crates/sculta-core/tests/import_limits.rs` and `crates/sculta-cli/tests/import_limits_cli.rs`.
