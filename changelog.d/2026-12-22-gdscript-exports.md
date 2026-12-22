- SpecSync reads the public surface of GDScript (`.gd`) files: `class_name`, `signal`, `func`, `static func`,
  named `enum`, `const`, `var`, `static var` and inner `class` names. Names starting with an underscore,
  inner-class members and enum values are left out (REQ-exports-012, REQ-types-009, REQ-deps-006).
- **Upgrading a Godot project:** undocumented GDScript symbols are now warnings, so `check --strict` can start
  failing. Projects that do not set `source_extensions` also start counting `.gd` files in coverage, including
  third-party code under `addons/`; use `exclude_dirs` to leave it out. GDScript files named like tests, or under
  a `test` or `tests` directory, no longer count towards coverage.
