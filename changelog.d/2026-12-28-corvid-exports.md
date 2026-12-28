- SpecSync reads the public surface of Corvid (`.cv`) files: top-level `pub fn`, `pub struct`, `pub enum` and
  `pub effect` names. Fields, methods, variants and effect ops are left out (REQ-exports-013, REQ-types-010,
  REQ-deps-007).
- **Upgrading a Corvid project:** undocumented `pub` names are now warnings, so `check --strict` can start failing,
  and `.cv` files count in coverage.
