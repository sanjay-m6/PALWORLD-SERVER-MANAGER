# Directory Validation & Naming (Phase 6)

Module: `crates/services/src/directory_validation.rs`.

## Guarantees
- Strictly read-only: never calls `create_dir_all`, never writes probe files, never deletes existing content, never requests UAC elevation, and never recursively scans unrelated directories.
- Uses `Path`/`PathBuf` internally (strips accidental surrounding quotes from pasted paths).
- Uses `sysinfo::Disks::new_with_refreshed_list()` purely to show free volume space on the matching mount point.
- Marks `permission_uncertain: true` honestly because write access cannot be guaranteed without creating files.

## Display Name vs Filesystem Name
- Display names accept spaces, Unicode, and Tamil scripts (`MAX_SERVER_NAME_LEN = 80`), rejecting only blank strings, embedded NUL, and control characters.
- `sanitize_directory_name` computes a separate folder suggestion: strips invalid filename characters, collapses whitespace to `_`, trims trailing dots/spaces, caps at `64` chars, falls back to `"PalworldServer"`, and appends `_Server` for Windows reserved device names (`CON`, `PRN`, `AUX`, `NUL`, `COM1`–`COM9`, `LPT1`–`LPT9`).

## Normalization & Overlap Rules
- `normalize_install_path` canonicalizes existing paths (stripping Windows `\\?\` verbatim prefixes) or canonicalizes the nearest existing ancestor and re-attaches missing suffixes.
- `paths_overlap` and `paths_equal` compare normalized path components (case-insensitive on Windows) rather than raw strings, preventing false positives such as `C:\Servers\Alpha` vs `C:\Servers\Alpha2`.

## Directory Statuses (`DirectoryStatus`)
- Ready for `CreateLocal`: `AbsentReady`, `EmptyReady`.
- Blocking / redirected: `ExistingInstallation` (offers **Switch to Import**), `NonEmptyUnrelated`, `IsFile`, `EmptyPath`, `FilesystemRoot`, `MissingParent`, `OverlapsRegistered`, `PermissionDenied`.
