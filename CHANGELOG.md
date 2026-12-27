# Changelog

## v5.2.0

[compare changes](https://github.com/kiki-kanri/rs-pathkit/compare/v5.1.0...v5.2.0)

### 🚀 Enhancements

- **lint:** Add -p to limit Rust checks and fixes to given crates ([9c43a76](https://github.com/kiki-kanri/rs-pathkit/commit/9c43a76))

### 🩹 Fixes

- **scripts:** Type Requirement.rustVersion for exactOptionalPropertyTypes ([79fc120](https://github.com/kiki-kanri/rs-pathkit/commit/79fc120))
- **lint:** Skip the LICENSE check when no crate is publishable ([aab9856](https://github.com/kiki-kanri/rs-pathkit/commit/aab9856))

### 💅 Refactors

- Apply lint fixes ([be763fe](https://github.com/kiki-kanri/rs-pathkit/commit/be763fe))

### 🏡 Chore

- **cargo:** Note which features full leaves out ([dc8bbb1](https://github.com/kiki-kanri/rs-pathkit/commit/dc8bbb1))
- Upgrade deps ([83eb090](https://github.com/kiki-kanri/rs-pathkit/commit/83eb090))
- **scripts:** Bump Mordant to oven-sh/bun@e48351a ([ea4a061](https://github.com/kiki-kanri/rs-pathkit/commit/ea4a061))
- Upgrade deps ([3c30d7d](https://github.com/kiki-kanri/rs-pathkit/commit/3c30d7d))
- Update `mordantRev` ([aafcb29](https://github.com/kiki-kanri/rs-pathkit/commit/aafcb29))
- Upgrade deps ([83451ae](https://github.com/kiki-kanri/rs-pathkit/commit/83451ae))

### ❤️ Contributors

- Kiki-kanri

## v5.1.0

[compare changes](https://github.com/kiki-kanri/rs-pathkit/compare/v5.0.0...v5.1.0)

### 🚀 Enhancements

- **lint:** Require each publishable crate to ship the workspace LICENSE ([d1d3e82](https://github.com/kiki-kanri/rs-pathkit/commit/d1d3e82))

### 🩹 Fixes

- Verify publish before pushing release and fail on unreadable publish-age ([f3efd3c](https://github.com/kiki-kanri/rs-pathkit/commit/f3efd3c))
- **release:** Stage a tracked Cargo.lock with the version bump ([c2a6d5e](https://github.com/kiki-kanri/rs-pathkit/commit/c2a6d5e))
- **upgrade-dependencies:** Respect rust-version and keep prerelease requirements ([a3ba3e6](https://github.com/kiki-kanri/rs-pathkit/commit/a3ba3e6))

### 📖 Documentation

- **readme:** Reduce the features section to one line and drop the codecov badge token ([a3a1a61](https://github.com/kiki-kanri/rs-pathkit/commit/a3a1a61))

### 🏡 Chore

- Upgrade deps ([34251b3](https://github.com/kiki-kanri/rs-pathkit/commit/34251b3))
- Update coverage and coverage-generate alias ([7357524](https://github.com/kiki-kanri/rs-pathkit/commit/7357524))
- Upgrade deps ([3f9af54](https://github.com/kiki-kanri/rs-pathkit/commit/3f9af54))
- Upgrade deps ([c0c40d8](https://github.com/kiki-kanri/rs-pathkit/commit/c0c40d8))
- Upgrade deps ([a0517b1](https://github.com/kiki-kanri/rs-pathkit/commit/a0517b1))

### ✅ Tests

- Strengthen fs ops tests and condense docs ([3571d1b](https://github.com/kiki-kanri/rs-pathkit/commit/3571d1b))
- Cover atomic writes to a bare file name and concurrent create_dir_all_with_mode ([5f86ee6](https://github.com/kiki-kanri/rs-pathkit/commit/5f86ee6))

### 🤖 CI

- Upload coverage as Codecov JSON instead of LCOV ([306cc53](https://github.com/kiki-kanri/rs-pathkit/commit/306cc53))

### ❤️ Contributors

- Kiki-kanri

## v5.0.0

[compare changes](https://github.com/kiki-kanri/rs-pathkit/compare/v4.1.0...v5.0.0)

### 🚀 Enhancements

- **scripts:** Add cargo tools installer ([f46d52c](https://github.com/kiki-kanri/rs-pathkit/commit/f46d52c))
- **scripts:** Add Windows MSVC cross-compile tooling ([2a242a7](https://github.com/kiki-kanri/rs-pathkit/commit/2a242a7))
- **scripts:** Add lint script ([5f699a7](https://github.com/kiki-kanri/rs-pathkit/commit/5f699a7))
- **fs:** ⚠️  Honor umask and default ACLs in atomic writes and add exact-mode variants ([f39dc0f](https://github.com/kiki-kanri/rs-pathkit/commit/f39dc0f))
- **fs:** ⚠️  Add safe cleanup of interrupted atomic writes ([e825cce](https://github.com/kiki-kanri/rs-pathkit/commit/e825cce))

### 🩹 Fixes

- **scripts:** Skip the Cargo upgrade in a workspace without packages ([828a2e1](https://github.com/kiki-kanri/rs-pathkit/commit/828a2e1))
- **scripts:** Drop the partial clone's .git before installing Mordant ([dcd885d](https://github.com/kiki-kanri/rs-pathkit/commit/dcd885d))
- **scripts:** Let Dylint's driver build accept the profile rustflags the lint fix sets ([c5bc4e8](https://github.com/kiki-kanri/rs-pathkit/commit/c5bc4e8))

### 💅 Refactors

- Rewrite dependency upgrader in TypeScript ([e2e06bd](https://github.com/kiki-kanri/rs-pathkit/commit/e2e06bd))
- Move the scripts onto the consolidated kit API ([50233c4](https://github.com/kiki-kanri/rs-pathkit/commit/50233c4))

### 📖 Documentation

- **fs:** Consolidate atomic write docs and prune redundant tests ([6394c7c](https://github.com/kiki-kanri/rs-pathkit/commit/6394c7c))

### 📦 Build

- Default release profile to thin LTO with unwind ([8c5f65b](https://github.com/kiki-kanri/rs-pathkit/commit/8c5f65b))
- Install Mordant from the Bun repository ([d0bbe72](https://github.com/kiki-kanri/rs-pathkit/commit/d0bbe72))

### 🏡 Chore

- **vscode:** Run clippy for rust-analyzer checks ([d7b194b](https://github.com/kiki-kanri/rs-pathkit/commit/d7b194b))
- Update editorconfig ([0a91b81](https://github.com/kiki-kanri/rs-pathkit/commit/0a91b81))
- Update fam script ([67a0667](https://github.com/kiki-kanri/rs-pathkit/commit/67a0667))
- **scripts:** Unify the shell script header ([ff3bb11](https://github.com/kiki-kanri/rs-pathkit/commit/ff3bb11))
- Remove bundled scripts and tidy cargo comments ([f584d04](https://github.com/kiki-kanri/rs-pathkit/commit/f584d04))
- Set up scripts-kit tooling ([3b382ee](https://github.com/kiki-kanri/rs-pathkit/commit/3b382ee))
- Address scripts-kit setup review ([c7b66f6](https://github.com/kiki-kanri/rs-pathkit/commit/c7b66f6))
- **release:** Run changelogen and version lookup with the pinned Bun ([a24a8ee](https://github.com/kiki-kanri/rs-pathkit/commit/a24a8ee))
- Upgrade deps ([06497f1](https://github.com/kiki-kanri/rs-pathkit/commit/06497f1))
- Lint code ([e9c3661](https://github.com/kiki-kanri/rs-pathkit/commit/e9c3661))
- Upgrade deps ([855b0b5](https://github.com/kiki-kanri/rs-pathkit/commit/855b0b5))
- Upgrade deps ([95c231e](https://github.com/kiki-kanri/rs-pathkit/commit/95c231e))
- Upgrade deps ([3d34a87](https://github.com/kiki-kanri/rs-pathkit/commit/3d34a87))
- Upgrade deps ([39c1b9c](https://github.com/kiki-kanri/rs-pathkit/commit/39c1b9c))
- **lint:** Deny self-named module files and std hash collections ([a119994](https://github.com/kiki-kanri/rs-pathkit/commit/a119994))
- Upgrade deps ([cc69ff1](https://github.com/kiki-kanri/rs-pathkit/commit/cc69ff1))
- Satisfy lint rules in tests and TempGuard ([038e517](https://github.com/kiki-kanri/rs-pathkit/commit/038e517))

### 🤖 CI

- Lint scripts in the checks job ([de759eb](https://github.com/kiki-kanri/rs-pathkit/commit/de759eb))

#### ⚠️ Breaking Changes

- **fs:** ⚠️  Honor umask and default ACLs in atomic writes and add exact-mode variants ([f39dc0f](https://github.com/kiki-kanri/rs-pathkit/commit/f39dc0f))
- **fs:** ⚠️  Add safe cleanup of interrupted atomic writes ([e825cce](https://github.com/kiki-kanri/rs-pathkit/commit/e825cce))

### ❤️ Contributors

- Kiki-kanri

## v4.1.0

[compare changes](https://github.com/kiki-kanri/rs-pathkit/compare/v4.0.5...v4.1.0)

### 🚀 Enhancements

- Implement SyncFsOps for borrowed standard paths ([b6480cf](https://github.com/kiki-kanri/rs-pathkit/commit/b6480cf))
- Implement AsyncFsOps for borrowed standard paths ([19fd354](https://github.com/kiki-kanri/rs-pathkit/commit/19fd354))

### 🔥 Performance

- Avoid allocating a string for atomic write temporary names ([3e5a592](https://github.com/kiki-kanri/rs-pathkit/commit/3e5a592))
- Skip component traversal for plain Unix paths during normalization ([ae29aea](https://github.com/kiki-kanri/rs-pathkit/commit/ae29aea))

### 💅 Refactors

- **fs:** Share the path bound for sync and async operations ([389137f](https://github.com/kiki-kanri/rs-pathkit/commit/389137f))

### 🏡 Chore

- Lint code ([00b3e33](https://github.com/kiki-kanri/rs-pathkit/commit/00b3e33))

### ✅ Tests

- **fs:** Cover atomic replacement and filesystem error propagation ([e90cf1c](https://github.com/kiki-kanri/rs-pathkit/commit/e90cf1c))

### ❤️ Contributors

- Kiki-kanri

## v4.0.5

[compare changes](https://github.com/kiki-kanri/rs-pathkit/compare/v4.0.4...v4.0.5)

### 🩹 Fixes

- **scripts:** Disable Cargo colors in checks and correct the updater user agent ([4c4dd74](https://github.com/kiki-kanri/rs-pathkit/commit/4c4dd74))

### 🏡 Chore

- **cargo:** Configure one-hour publish age ([a862ef6](https://github.com/kiki-kanri/rs-pathkit/commit/a862ef6))
- Upgrade deps ([3e5543d](https://github.com/kiki-kanri/rs-pathkit/commit/3e5543d))

### ❤️ Contributors

- Kiki-kanri

## v4.0.4

[compare changes](https://github.com/kiki-kanri/rs-pathkit/compare/v4.0.3...v4.0.4)

### 🔥 Performance

- **path:** Reduce allocations in joins and Unix path normalization ([ef15398](https://github.com/kiki-kanri/rs-pathkit/commit/ef15398))

### 🩹 Fixes

- **scripts:** Decide unused-import removal per file in fix.sh ([e0e79c3](https://github.com/kiki-kanri/rs-pathkit/commit/e0e79c3))

### 💅 Refactors

- **scripts:** Simplify unused-import handling in fix.sh ([4ae070c](https://github.com/kiki-kanri/rs-pathkit/commit/4ae070c))
- **fs:** Share atomic publishing and directory traversal logic ([7ab9a98](https://github.com/kiki-kanri/rs-pathkit/commit/7ab9a98))
- **path:** Clarify lexical normalization and consolidate path tests ([5561af5](https://github.com/kiki-kanri/rs-pathkit/commit/5561af5))

### 📖 Documentation

- **fs:** Clarify atomic publication and async cancellation ([320bf7a](https://github.com/kiki-kanri/rs-pathkit/commit/320bf7a))

### 🏡 Chore

- Refocus lints on correctness and enforce them in CI ([87fa40b](https://github.com/kiki-kanri/rs-pathkit/commit/87fa40b))
- Resolve dylint and clippy findings ([634ce4f](https://github.com/kiki-kanri/rs-pathkit/commit/634ce4f))
- Drop noisy result lints and rework fix.sh target handling ([cd438db](https://github.com/kiki-kanri/rs-pathkit/commit/cd438db))
- Remove expect attributes for dropped result lints ([5a9d4ee](https://github.com/kiki-kanri/rs-pathkit/commit/5a9d4ee))
- Update `upgrade-dependencies.sh` ([472b6d3](https://github.com/kiki-kanri/rs-pathkit/commit/472b6d3))
- Retain symbols and line tables for benchmarks ([d04d928](https://github.com/kiki-kanri/rs-pathkit/commit/d04d928))
- **lints:** Forbid unsafe code in the library ([ad29773](https://github.com/kiki-kanri/rs-pathkit/commit/ad29773))

### ✅ Tests

- Simplify filesystem assertions and trim dev dependencies ([70bed63](https://github.com/kiki-kanri/rs-pathkit/commit/70bed63))
- **fs:** Strengthen coverage of atomic writes and filesystem edge cases ([aeb37fd](https://github.com/kiki-kanri/rs-pathkit/commit/aeb37fd))

### 🤖 CI

- Include ignored tests in coverage runs ([3212d70](https://github.com/kiki-kanri/rs-pathkit/commit/3212d70))

### ❤️ Contributors

- Kiki-kanri

## v4.0.3

[compare changes](https://github.com/kiki-kanri/rs-pathkit/compare/v4.0.2...v4.0.3)

### 🏡 Chore

- Tighten lints, wrap comments and check feature combinations ([2ed98b5](https://github.com/kiki-kanri/rs-pathkit/commit/2ed98b5))
- Merge Windows fix script into fix.sh and tidy package includes ([136308c](https://github.com/kiki-kanri/rs-pathkit/commit/136308c))
- Refine crates.io categories and keywords ([82ab7f4](https://github.com/kiki-kanri/rs-pathkit/commit/82ab7f4))

### 🎨 Styles

- Wrap doc comment list items at 120 columns ([fc86643](https://github.com/kiki-kanri/rs-pathkit/commit/fc86643))

### ❤️ Contributors

- Kiki-kanri

## v4.0.2

[compare changes](https://github.com/kiki-kanri/rs-pathkit/compare/v4.0.1...v4.0.2)

### 💅 Refactors

- Trim docs and tests to non-obvious contracts and drop redundant copies ([31ddd5e](https://github.com/kiki-kanri/rs-pathkit/commit/31ddd5e))

### ✅ Tests

- **path:** Scope the `OsString` import to the Unix-only test ([a3a932b](https://github.com/kiki-kanri/rs-pathkit/commit/a3a932b))

### ❤️ Contributors

- Kiki-kanri

## v4.0.1

[compare changes](https://github.com/kiki-kanri/rs-pathkit/compare/v4.0.0...v4.0.1)

### 💅 Refactors

- **path:** Drop `#[inline]` from generic functions ([41c71eb](https://github.com/kiki-kanri/rs-pathkit/commit/41c71eb))

### 📖 Documentation

- Add README template ([8043c55](https://github.com/kiki-kanri/rs-pathkit/commit/8043c55))
- Fold platform limits into the README summary ([68179ad](https://github.com/kiki-kanri/rs-pathkit/commit/68179ad))
- Tighten rustdoc contracts ([28c9d18](https://github.com/kiki-kanri/rs-pathkit/commit/28c9d18))
- **readme:** Describe the `async-fs-ops` feature as the whole module and note the Tokio runtime requirement ([5dd9575](https://github.com/kiki-kanri/rs-pathkit/commit/5dd9575))
- Drop the crate-level features list duplicated by the README ([2a86213](https://github.com/kiki-kanri/rs-pathkit/commit/2a86213))

### ✅ Tests

- Consolidate and prune fs-ops and path tests ([6913692](https://github.com/kiki-kanri/rs-pathkit/commit/6913692))

### ❤️ Contributors

- Kiki-kanri

## v4.0.0

[compare changes](https://github.com/kiki-kanri/rs-pathkit/compare/v3.1.0...v4.0.0)

### 🚀 Enhancements

- **fs-ops:** Add AtomicWriter, read_dir_if_exists, and write_json_atomic ([8742601](https://github.com/kiki-kanri/rs-pathkit/commit/8742601))

### 🩹 Fixes

- **scripts:** Preserve cross-target imports during fixes ([c1964ed](https://github.com/kiki-kanri/rs-pathkit/commit/c1964ed))
- **scripts:** Install Windows MSVC target before fix-windows runs ([d9e4c5d](https://github.com/kiki-kanri/rs-pathkit/commit/d9e4c5d))
- **scripts:** Respect the min publish age when upgrading dependencies ([df0d370](https://github.com/kiki-kanri/rs-pathkit/commit/df0d370))

### 💅 Refactors

- Standardize module-qualified imports ([0b1a3ff](https://github.com/kiki-kanri/rs-pathkit/commit/0b1a3ff))
- Replace filetime with std::fs::set_times ([9cb0925](https://github.com/kiki-kanri/rs-pathkit/commit/9cb0925))
- ⚠️  Remove the sea-orm integration ([81d12b0](https://github.com/kiki-kanri/rs-pathkit/commit/81d12b0))
- ⚠️  Consolidate the Path type and expose fs ops through modules ([b48de4e](https://github.com/kiki-kanri/rs-pathkit/commit/b48de4e))
- **fs-ops:** ⚠️  Reshape the sync and async filesystem APIs ([237b4f0](https://github.com/kiki-kanri/rs-pathkit/commit/237b4f0))
- ⚠️  Apply inherited permissions at commit and name JSON writers by format ([6b8733c](https://github.com/kiki-kanri/rs-pathkit/commit/6b8733c))

### 📦 Build

- **windows:** Install LLVM 23 from apt.llvm.org for xwin builds ([a7b0502](https://github.com/kiki-kanri/rs-pathkit/commit/a7b0502))
- **cargo:** Exclude dependency sources from coverage reports ([cc0ecfe](https://github.com/kiki-kanri/rs-pathkit/commit/cc0ecfe))
- **cargo:** Keep only the full feature alias ([7343b2a](https://github.com/kiki-kanri/rs-pathkit/commit/7343b2a))
- **cargo:** Raise rust-version to 1.99 ([afc3fe9](https://github.com/kiki-kanri/rs-pathkit/commit/afc3fe9))
- **cargo:** Anchor package include patterns to the crate root ([d4e5885](https://github.com/kiki-kanri/rs-pathkit/commit/d4e5885))

### 🏡 Chore

- Allow unwrap and expect in tests via clippy config ([6102338](https://github.com/kiki-kanri/rs-pathkit/commit/6102338))
- Update toolchain version ([f8cc420](https://github.com/kiki-kanri/rs-pathkit/commit/f8cc420))
- Downgrade toolchain version ([9668a07](https://github.com/kiki-kanri/rs-pathkit/commit/9668a07))
- Update public scripts and add RULES file ([a28bebf](https://github.com/kiki-kanri/rs-pathkit/commit/a28bebf))
- Update ignore files ([6f3faa4](https://github.com/kiki-kanri/rs-pathkit/commit/6f3faa4))
- **cargo:** Configure one-day publish age ([447f71d](https://github.com/kiki-kanri/rs-pathkit/commit/447f71d))
- **rust:** Move to nightly-2026-11-14 and update Mordant ([6c9339a](https://github.com/kiki-kanri/rs-pathkit/commit/6c9339a))
- Upgrade deps ([a977ac8](https://github.com/kiki-kanri/rs-pathkit/commit/a977ac8))
- Update vscode configs ([31264ce](https://github.com/kiki-kanri/rs-pathkit/commit/31264ce))

### 🤖 CI

- Rewrite test and coverage workflow ([fb811a3](https://github.com/kiki-kanri/rs-pathkit/commit/fb811a3))
- Add MSRV check job and macOS to the test matrix ([17610f9](https://github.com/kiki-kanri/rs-pathkit/commit/17610f9))

#### ⚠️ Breaking Changes

- ⚠️  Remove the sea-orm integration ([81d12b0](https://github.com/kiki-kanri/rs-pathkit/commit/81d12b0))
- ⚠️  Consolidate the Path type and expose fs ops through modules ([b48de4e](https://github.com/kiki-kanri/rs-pathkit/commit/b48de4e))
- **fs-ops:** ⚠️  Reshape the sync and async filesystem APIs ([237b4f0](https://github.com/kiki-kanri/rs-pathkit/commit/237b4f0))
- ⚠️  Apply inherited permissions at commit and name JSON writers by format ([6b8733c](https://github.com/kiki-kanri/rs-pathkit/commit/6b8733c))

### ❤️ Contributors

- Kiki-kanri

## v3.1.0

[compare changes](https://github.com/kiki-kanri/rs-pathkit/compare/v3.0.0...v3.1.0)

### 🚀 Enhancements

- Support borrowed PathBuf conversion and simplify trait implementations ([d5845e5](https://github.com/kiki-kanri/rs-pathkit/commit/d5845e5))

### ❤️ Contributors

- Kiki-kanri

## v3.0.0

[compare changes](https://github.com/kiki-kanri/rs-pathkit/compare/v2.0.0...v3.0.0)

### 🚀 Enhancements

- Add Dylint setup and unified code-fix scripts ([e340201](https://github.com/kiki-kanri/rs-pathkit/commit/e340201))
- **scripts:** Add Windows MSVC cross-target fix tooling ([95f8aaf](https://github.com/kiki-kanri/rs-pathkit/commit/95f8aaf))
- **fs:** ⚠️  Add async symlink metadata inspection ([eba6733](https://github.com/kiki-kanri/rs-pathkit/commit/eba6733))
- **fs:** ⚠️  Add async canonicalization and rename sync API ([843b8b7](https://github.com/kiki-kanri/rs-pathkit/commit/843b8b7))
- **fs:** ⚠️  Add async link and touch operations ([4529396](https://github.com/kiki-kanri/rs-pathkit/commit/4529396))
- **fs:** ⚠️  Add atomic writes and file persistence ([62af034](https://github.com/kiki-kanri/rs-pathkit/commit/62af034))

### 🔥 Performance

- **path:** Reuse owned buffers in conversions and joins ([67ca962](https://github.com/kiki-kanri/rs-pathkit/commit/67ca962))

### 🩹 Fixes

- Include toolchain libraries in fix script search path ([8b3e0d8](https://github.com/kiki-kanri/rs-pathkit/commit/8b3e0d8))
- Include toolchain libraries in Windows MSVC environment ([f53a2c1](https://github.com/kiki-kanri/rs-pathkit/commit/f53a2c1))
- **fs:** Expose read_link_sync on supported platforms ([3003e13](https://github.com/kiki-kanri/rs-pathkit/commit/3003e13))
- **fs:** Remove directory symlinks correctly when emptying directories ([547980a](https://github.com/kiki-kanri/rs-pathkit/commit/547980a))
- **fs:** Clean up atomic write temporary files on panic ([b749504](https://github.com/kiki-kanri/rs-pathkit/commit/b749504))

### 💅 Refactors

- **path:** ⚠️  Remove implicit string conversions ([60c5aa7](https://github.com/kiki-kanri/rs-pathkit/commit/60c5aa7))
- **fs:** ⚠️  Expose typed I/O and JSON errors ([f0b64a4](https://github.com/kiki-kanri/rs-pathkit/commit/f0b64a4))
- **fs:** Simplify async chown function reference ([d9763ad](https://github.com/kiki-kanri/rs-pathkit/commit/d9763ad))
- **fs:** Consolidate async filesystem imports ([842047c](https://github.com/kiki-kanri/rs-pathkit/commit/842047c))

### 🏡 Chore

- **lints:** Enforce cloning and test module conventions ([8d1aae7](https://github.com/kiki-kanri/rs-pathkit/commit/8d1aae7))
- **dylint:** Track rules from the main branch ([f21c004](https://github.com/kiki-kanri/rs-pathkit/commit/f21c004))
- Update mordant rules ([86817bf](https://github.com/kiki-kanri/rs-pathkit/commit/86817bf))
- Upgrade deps ([78d68d2](https://github.com/kiki-kanri/rs-pathkit/commit/78d68d2))
- Lint code ([914a7e2](https://github.com/kiki-kanri/rs-pathkit/commit/914a7e2))
- Update config and toolchain version ([8e778dd](https://github.com/kiki-kanri/rs-pathkit/commit/8e778dd))
- Update toolchain version ([919df37](https://github.com/kiki-kanri/rs-pathkit/commit/919df37))
- Upgrade deps ([f03114c](https://github.com/kiki-kanri/rs-pathkit/commit/f03114c))

#### ⚠️ Breaking Changes

- **fs:** ⚠️  Add async symlink metadata inspection ([eba6733](https://github.com/kiki-kanri/rs-pathkit/commit/eba6733))
- **fs:** ⚠️  Add async canonicalization and rename sync API ([843b8b7](https://github.com/kiki-kanri/rs-pathkit/commit/843b8b7))
- **fs:** ⚠️  Add async link and touch operations ([4529396](https://github.com/kiki-kanri/rs-pathkit/commit/4529396))
- **fs:** ⚠️  Add atomic writes and file persistence ([62af034](https://github.com/kiki-kanri/rs-pathkit/commit/62af034))
- **path:** ⚠️  Remove implicit string conversions ([60c5aa7](https://github.com/kiki-kanri/rs-pathkit/commit/60c5aa7))
- **fs:** ⚠️  Expose typed I/O and JSON errors ([f0b64a4](https://github.com/kiki-kanri/rs-pathkit/commit/f0b64a4))

### ❤️ Contributors

- Kiki-kanri

## v2.0.0

[compare changes](https://github.com/kiki-kanri/rs-pathkit/compare/v1.6.0...v2.0.0)

### 🚀 Enhancements

- **sea-orm:** ⚠️  Upgrade integration to 2.0.4 ([870431a](https://github.com/kiki-kanri/rs-pathkit/commit/870431a))

### 💅 Refactors

- **fs:** ⚠️  Rename move_to to rename_to ([97c7956](https://github.com/kiki-kanri/rs-pathkit/commit/97c7956))
- **fs:** ⚠️  Remove replace_file operations ([acce5ad](https://github.com/kiki-kanri/rs-pathkit/commit/acce5ad))

### 📖 Documentation

- **readme:** Document SeaORM version requirement ([e92a872](https://github.com/kiki-kanri/rs-pathkit/commit/e92a872))

#### ⚠️ Breaking Changes

- **sea-orm:** ⚠️  Upgrade integration to 2.0.4 ([870431a](https://github.com/kiki-kanri/rs-pathkit/commit/870431a))
- **fs:** ⚠️  Rename move_to to rename_to ([97c7956](https://github.com/kiki-kanri/rs-pathkit/commit/97c7956))
- **fs:** ⚠️  Remove replace_file operations ([acce5ad](https://github.com/kiki-kanri/rs-pathkit/commit/acce5ad))

### ❤️ Contributors

- Kiki-kanri

## v1.6.0

[compare changes](https://github.com/kiki-kanri/rs-pathkit/compare/v1.5.0...v1.6.0)

### 🚀 Enhancements

- **fs:** Add cross-platform file replacement ([8ef352f](https://github.com/kiki-kanri/rs-pathkit/commit/8ef352f))

### 🏡 Chore

- Update `modify-files-permissions.sh` ([5fcc07d](https://github.com/kiki-kanri/rs-pathkit/commit/5fcc07d))
- Upgrade deps ([d56ba0f](https://github.com/kiki-kanri/rs-pathkit/commit/d56ba0f))

### ❤️ Contributors

- Kiki-kanri

## v1.5.0

[compare changes](https://github.com/kiki-kanri/rs-pathkit/compare/v1.4.3...v1.5.0)

### 🚀 Enhancements

- Support ordering for Path ([7521fd9](https://github.com/kiki-kanri/rs-pathkit/commit/7521fd9))

### 🩹 Fixes

- Prevent touch truncation and blocking directory checks ([9295af3](https://github.com/kiki-kanri/rs-pathkit/commit/9295af3))

### 📖 Documentation

- Align Rustdoc with API documentation standards ([5c95fb3](https://github.com/kiki-kanri/rs-pathkit/commit/5c95fb3))
- Link SeaORM references to resolve Rustdoc lint warnings ([4f66a46](https://github.com/kiki-kanri/rs-pathkit/commit/4f66a46))

### 📦 Build

- **lint:** Migrate from Dylint to native Mordant ([e883385](https://github.com/kiki-kanri/rs-pathkit/commit/e883385))

### 🏡 Chore

- Update dylint mordant repo rev and bump toolchain channel to `nightly-2026-10-01` ([f74a335](https://github.com/kiki-kanri/rs-pathkit/commit/f74a335))
- Update ignore files ([315edf8](https://github.com/kiki-kanri/rs-pathkit/commit/315edf8))
- Upgrade deps ([e7d4b96](https://github.com/kiki-kanri/rs-pathkit/commit/e7d4b96))

### ❤️ Contributors

- Kiki-kanri

## v1.4.3

[compare changes](https://github.com/kiki-kanri/rs-pathkit/compare/v1.4.2...v1.4.3)

### 🩹 Fixes

- Resolve clippy warnings ([0b89a40](https://github.com/kiki-kanri/rs-pathkit/commit/0b89a40))

### 🏡 Chore

- Sync public scripts libs from upstream ([4d75fea](https://github.com/kiki-kanri/rs-pathkit/commit/4d75fea))
- **lint:** Refine crate lint policy ([bb4980c](https://github.com/kiki-kanri/rs-pathkit/commit/bb4980c))
- Ignore local AI tooling artifacts ([4b42b7c](https://github.com/kiki-kanri/rs-pathkit/commit/4b42b7c))
- Bump toolchain channel to `nightly-2026-08-01` ([30d3df8](https://github.com/kiki-kanri/rs-pathkit/commit/30d3df8))
- Update `modify-files-permissions.sh` ([1ccf4ae](https://github.com/kiki-kanri/rs-pathkit/commit/1ccf4ae))
- Update `modify-files-permissions.sh` ([a004939](https://github.com/kiki-kanri/rs-pathkit/commit/a004939))
- Update `modify-files-permissions.sh` ([8aa9aa5](https://github.com/kiki-kanri/rs-pathkit/commit/8aa9aa5))
- Update `modify-files-permissions.sh` ([347b3e4](https://github.com/kiki-kanri/rs-pathkit/commit/347b3e4))
- Update `modify-files-permissions.sh` ([f7da945](https://github.com/kiki-kanri/rs-pathkit/commit/f7da945))
- Update `.gitignore` ([1a910c9](https://github.com/kiki-kanri/rs-pathkit/commit/1a910c9))
- Add dylint config and cargo alias ([1c18e2c](https://github.com/kiki-kanri/rs-pathkit/commit/1c18e2c))
- Bump toolchain channel to `nightly-2026-09-01` ([505d781](https://github.com/kiki-kanri/rs-pathkit/commit/505d781))
- Add `clone_on_ref_ptr` lint rule ([595d64d](https://github.com/kiki-kanri/rs-pathkit/commit/595d64d))
- Update `.gitignore` ([6e4ccf7](https://github.com/kiki-kanri/rs-pathkit/commit/6e4ccf7))
- Upgrade deps ([b4feeac](https://github.com/kiki-kanri/rs-pathkit/commit/b4feeac))
- Lint code ([19cd7d7](https://github.com/kiki-kanri/rs-pathkit/commit/19cd7d7))

### ❤️ Contributors

- Kiki-kanri

## v1.4.2

[compare changes](https://github.com/kiki-kanri/rs-pathkit/compare/v1.4.1...v1.4.2)

### 🩹 Fixes

- **scripts:** Preserve wrapper script context ([bd61b95](https://github.com/kiki-kanri/rs-pathkit/commit/bd61b95))

### 🏡 Chore

- Update example `Cargo.toml` ([0b12d63](https://github.com/kiki-kanri/rs-pathkit/commit/0b12d63))
- Bump toolchain channel to `nightly-2026-07-01` ([5b78b02](https://github.com/kiki-kanri/rs-pathkit/commit/5b78b02))
- Bump toolchain channel to `nightly-2026-07-15` ([9af4542](https://github.com/kiki-kanri/rs-pathkit/commit/9af4542))
- Sync public script libs ([59c2783](https://github.com/kiki-kanri/rs-pathkit/commit/59c2783))
- Adopt Rust 2024 and update dependencies ([acdf656](https://github.com/kiki-kanri/rs-pathkit/commit/acdf656))

### ❤️ Contributors

- Kiki-kanri

## v1.4.1

[compare changes](https://github.com/kiki-kanri/rs-pathkit/compare/v1.4.0...v1.4.1)

### 📖 Documentation

- Refresh crate overview ([6fcd182](https://github.com/kiki-kanri/rs-pathkit/commit/6fcd182))

### ❤️ Contributors

- Kiki-kanri

## v1.4.0

[compare changes](https://github.com/kiki-kanri/rs-pathkit/compare/v1.3.0...v1.4.0)

### 🚀 Enhancements

- Add path move operations ([004830d](https://github.com/kiki-kanri/rs-pathkit/commit/004830d))
- Add file open operations ([a0ea503](https://github.com/kiki-kanri/rs-pathkit/commit/a0ea503))

### 🩹 Fixes

- Resolve clippy warnings ([b4917f3](https://github.com/kiki-kanri/rs-pathkit/commit/b4917f3))

### 🏡 Chore

- Update fmt rules and set lint rules and update rust toolchain nightly date to 26-06-15 ([89d68c4](https://github.com/kiki-kanri/rs-pathkit/commit/89d68c4))
- Update lint rules ([3cc9417](https://github.com/kiki-kanri/rs-pathkit/commit/3cc9417))
- Update lint rules ([16550a8](https://github.com/kiki-kanri/rs-pathkit/commit/16550a8))
- Fmt files ([85ca81f](https://github.com/kiki-kanri/rs-pathkit/commit/85ca81f))
- Add `--message-format=short --quiet` args into lint and lint-fix command ([2f89d10](https://github.com/kiki-kanri/rs-pathkit/commit/2f89d10))
- Update cargo alias commands ([e0cf8fe](https://github.com/kiki-kanri/rs-pathkit/commit/e0cf8fe))
- Update release script ([e63ca60](https://github.com/kiki-kanri/rs-pathkit/commit/e63ca60))

### ✅ Tests

- Move filesystem behavior tests to integration suite ([c00ff87](https://github.com/kiki-kanri/rs-pathkit/commit/c00ff87))
- Use path macro in unit tests ([81fe4be](https://github.com/kiki-kanri/rs-pathkit/commit/81fe4be))
- Improve unit coverage ([8c0f75a](https://github.com/kiki-kanri/rs-pathkit/commit/8c0f75a))

### ❤️ Contributors

- Kiki-kanri

## v1.3.0

[compare changes](https://github.com/kiki-kanri/rs-pathkit/compare/v1.2.0...v1.3.0)

### 🚀 Enhancements

- **macros:** Add path formatting macro ([75a4642](https://github.com/kiki-kanri/rs-pathkit/commit/75a4642))
- **core:** Expand path fluent conversions ([fd757ee](https://github.com/kiki-kanri/rs-pathkit/commit/fd757ee))
- **fs:** Add pathkit directory entry wrappers ([e9812c4](https://github.com/kiki-kanri/rs-pathkit/commit/e9812c4))

### 🔥 Performance

- **core:** Inline lightweight path helpers ([a60fe53](https://github.com/kiki-kanri/rs-pathkit/commit/a60fe53))

### 🩹 Fixes

- **scripts:** Preserve entrypoint log prefixes ([b48c56c](https://github.com/kiki-kanri/rs-pathkit/commit/b48c56c))

### 🏡 Chore

- Update release script ([ea640cc](https://github.com/kiki-kanri/rs-pathkit/commit/ea640cc))
- Update cargo config ([330e4ed](https://github.com/kiki-kanri/rs-pathkit/commit/330e4ed))
- Set build rustflags and release profile configs ([35839b5](https://github.com/kiki-kanri/rs-pathkit/commit/35839b5))
- Add fmt script and update release script ([a956ad0](https://github.com/kiki-kanri/rs-pathkit/commit/a956ad0))
- Add `rust-toolchain.toml` to use nightly version and update vscode settings ([6b261ba](https://github.com/kiki-kanri/rs-pathkit/commit/6b261ba))
- Configure profile-specific `rustflags` in `cargo.toml` for dev and release ([0624e2f](https://github.com/kiki-kanri/rs-pathkit/commit/0624e2f))
- Remove fmt script and update cargo alias ([2a9ad8c](https://github.com/kiki-kanri/rs-pathkit/commit/2a9ad8c))
- Update `.cargo/config.toml`, add multi-platform example rustflags ([6d0c420](https://github.com/kiki-kanri/rs-pathkit/commit/6d0c420))
- Add `.gitattributes` ([a7d2a67](https://github.com/kiki-kanri/rs-pathkit/commit/a7d2a67))
- Update cargo config, add build release scripts and bump toolchain channel to 260515 ([510c6cf](https://github.com/kiki-kanri/rs-pathkit/commit/510c6cf))
- Update scripts and configs ([fc8d7bb](https://github.com/kiki-kanri/rs-pathkit/commit/fc8d7bb))
- Update release build scripts ([a2812b6](https://github.com/kiki-kanri/rs-pathkit/commit/a2812b6))
- Update rust toolchain nightly date to 26-06-01 ([7858ac2](https://github.com/kiki-kanri/rs-pathkit/commit/7858ac2))
- Add `.omx/` to `.gitignore` ([3f01e6d](https://github.com/kiki-kanri/rs-pathkit/commit/3f01e6d))
- Add `upgrade-dependencies.sh` script ([7ab5176](https://github.com/kiki-kanri/rs-pathkit/commit/7ab5176))
- Update `upgrade-dependencies.sh` script ([d7d3e79](https://github.com/kiki-kanri/rs-pathkit/commit/d7d3e79))
- Update `upgrade-dependencies.sh` script ([f1a2a24](https://github.com/kiki-kanri/rs-pathkit/commit/f1a2a24))
- Update scripts ([85d43bd](https://github.com/kiki-kanri/rs-pathkit/commit/85d43bd))
- Upgrade deps ([44ff58a](https://github.com/kiki-kanri/rs-pathkit/commit/44ff58a))
- Remove old `AGENTS.md` ([e78d423](https://github.com/kiki-kanri/rs-pathkit/commit/e78d423))

### ✅ Tests

- **fs:** Cover directory entry helpers ([935070d](https://github.com/kiki-kanri/rs-pathkit/commit/935070d))

### 🤖 CI

- Rename `release-test-codecov.yaml` to `continuous-verification.yaml` ([d262250](https://github.com/kiki-kanri/rs-pathkit/commit/d262250))
- Update `codecov/codecov-action` version to v6 ([9c3e6aa](https://github.com/kiki-kanri/rs-pathkit/commit/9c3e6aa))
- Update `continuous-verification` workflow ([752c1fd](https://github.com/kiki-kanri/rs-pathkit/commit/752c1fd))

### ❤️ Contributors

- Kiki-kanri

## v1.2.0

[compare changes](https://github.com/kiki-kanri/rs-pathkit/compare/v1.1.0...v1.2.0)

### 🚀 Enhancements

- Add methods ([45af3c0](https://github.com/kiki-kanri/rs-pathkit/commit/45af3c0))

### 🏡 Chore

- Make `read_link_sync` only unix can use ([60c5f63](https://github.com/kiki-kanri/rs-pathkit/commit/60c5f63))
- Lint code ([d2916d9](https://github.com/kiki-kanri/rs-pathkit/commit/d2916d9))

### ❤️ Contributors

- Kiki-kanri

## v1.1.0

[compare changes](https://github.com/kiki-kanri/rs-pathkit/compare/v1.0.0...v1.1.0)

### 🚀 Enhancements

- Add `copy_file` method to async fs ops and change all as ref PathBuf args to as ref Path ([6460484](https://github.com/kiki-kanri/rs-pathkit/commit/6460484))

### 📖 Documentation

- Update and add AGENTS.md ([1bb225c](https://github.com/kiki-kanri/rs-pathkit/commit/1bb225c))

### 🏡 Chore

- Update deps ([7816d9f](https://github.com/kiki-kanri/rs-pathkit/commit/7816d9f))

### ❤️ Contributors

- Kiki-kanri

## v1.0.0

[compare changes](https://github.com/kiki-kanri/rs-pathkit/compare/v0.9.7...v1.0.0)

### 🚀 Enhancements

- Add more methods for sync_fs_ops ([ce1dc34](https://github.com/kiki-kanri/rs-pathkit/commit/ce1dc34))
- Add sea-orm related impl ([a8edab6](https://github.com/kiki-kanri/rs-pathkit/commit/a8edab6))
- Add more div and traits ([054beb7](https://github.com/kiki-kanri/rs-pathkit/commit/054beb7))

### 📖 Documentation

- Update README ([a7d9fed](https://github.com/kiki-kanri/rs-pathkit/commit/a7d9fed))

### 🏡 Chore

- Update cargo alias ([3577a55](https://github.com/kiki-kanri/rs-pathkit/commit/3577a55))
- Update vscode settings ([4db069d](https://github.com/kiki-kanri/rs-pathkit/commit/4db069d))
- Sort `SyncFsOps` methods ([c5c1a90](https://github.com/kiki-kanri/rs-pathkit/commit/c5c1a90))
- Fmt code ([94090f2](https://github.com/kiki-kanri/rs-pathkit/commit/94090f2))
- Lint code ([7185786](https://github.com/kiki-kanri/rs-pathkit/commit/7185786))

### ✅ Tests

- Update units ([99831b4](https://github.com/kiki-kanri/rs-pathkit/commit/99831b4))

### 🤖 CI

- Add test workflow template file ([305020b](https://github.com/kiki-kanri/rs-pathkit/commit/305020b))

### ❤️ Contributors

- Kiki-kanri

## v0.9.7

[compare changes](https://github.com/kiki-kanri/rs-pathkit/compare/v0.9.6...v0.9.7)

### ✅ Tests

- Resolve windows issues ([91c1057](https://github.com/kiki-kanri/rs-pathkit/commit/91c1057))

### ❤️ Contributors

- Kiki-kanri

## v0.9.6

[compare changes](https://github.com/kiki-kanri/rs-pathkit/compare/v0.9.5...v0.9.6)

### 📖 Documentation

- Update README and add docs ([ce2fa00](https://github.com/kiki-kanri/rs-pathkit/commit/ce2fa00))

### ✅ Tests

- Fix windows errors ([073f9c3](https://github.com/kiki-kanri/rs-pathkit/commit/073f9c3))
- Resolve errors ([2617a30](https://github.com/kiki-kanri/rs-pathkit/commit/2617a30))

### 🤖 CI

- Update workflow file ([fa548d7](https://github.com/kiki-kanri/rs-pathkit/commit/fa548d7))
- Update workflow file ([458c174](https://github.com/kiki-kanri/rs-pathkit/commit/458c174))

### ❤️ Contributors

- Kiki-kanri

## v0.9.5

[compare changes](https://github.com/kiki-kanri/rs-pathkit/compare/v0.9.4...v0.9.5)

### 🏡 Chore

- Lint code ([79da0d8](https://github.com/kiki-kanri/rs-pathkit/commit/79da0d8))

### ✅ Tests

- Update and add all units ([40c6716](https://github.com/kiki-kanri/rs-pathkit/commit/40c6716))
- Fix chown requires root privileges issues ([48a8c66](https://github.com/kiki-kanri/rs-pathkit/commit/48a8c66))

### 🤖 CI

- Update workflow file ([bd80ede](https://github.com/kiki-kanri/rs-pathkit/commit/bd80ede))

### ❤️ Contributors

- Kiki-kanri

## v0.9.4

[compare changes](https://github.com/kiki-kanri/rs-pathkit/compare/v0.9.3...v0.9.4)

### 🚀 Enhancements

- Add `remove_file` method ([cbd941c](https://github.com/kiki-kanri/rs-pathkit/commit/cbd941c))

### 🏡 Chore

- Update cargo alias ([1ac4ec5](https://github.com/kiki-kanri/rs-pathkit/commit/1ac4ec5))
- Update release script ([3055211](https://github.com/kiki-kanri/rs-pathkit/commit/3055211))

### 🤖 CI

- Update workflow file ([02859f8](https://github.com/kiki-kanri/rs-pathkit/commit/02859f8))

### ❤️ Contributors

- Kiki-kanri

## v0.9.3

[compare changes](https://github.com/kiki-kanri/rs-pathkit/compare/v0.9.2...v0.9.3)

### 🚀 Enhancements

- Add `Deserialize` and `Serialize` derive to `Path` struct ([b9d0083](https://github.com/kiki-kanri/rs-pathkit/commit/b9d0083))

### 🏡 Chore

- Update deps ([6760325](https://github.com/kiki-kanri/rs-pathkit/commit/6760325))

### ❤️ Contributors

- Kiki-kanri

## v0.9.2

[compare changes](https://github.com/kiki-kanri/rs-pathkit/compare/v0.9.1...v0.9.2)

### 🏡 Chore

- Change repo url ([e04feb8](https://github.com/kiki-kanri/rs-pathkit/commit/e04feb8))
- Update Cargo.toml ([50b1056](https://github.com/kiki-kanri/rs-pathkit/commit/50b1056))

### ❤️ Contributors

- Kiki-kanri

## v0.9.1

[compare changes](https://github.com/kiki-kanri/rs-pathkit/compare/v0.9.0...v0.9.1)

### 🏡 Chore

- Upgrade dependencies ([512b552](https://github.com/kiki-kanri/rs-pathkit/commit/512b552))
- Unify feature definitions by using `dep:` prefix for all dependencies ([e22a416](https://github.com/kiki-kanri/rs-pathkit/commit/e22a416))

### ❤️ Contributors

- Kiki-kanri

## v0.9.0

[compare changes](https://github.com/kiki-kanri/rs-pathkit/compare/v0.8.2...v0.9.0)

### 💅 Refactors

- Inline some generic type constraints instead of defining them in `where` clauses ([37643ad](https://github.com/kiki-kanri/rs-pathkit/commit/37643ad))
- ⚠️  Make `AsyncFsOps` enabled via feature flag ([122928d](https://github.com/kiki-kanri/rs-pathkit/commit/122928d))

#### ⚠️ Breaking Changes

- ⚠️  Make `AsyncFsOps` enabled via feature flag ([122928d](https://github.com/kiki-kanri/rs-pathkit/commit/122928d))

### ❤️ Contributors

- Kiki-kanri

## v0.8.2

[compare changes](https://github.com/kiki-kanri/rs-pathkit/compare/v0.8.1...v0.8.2)

### 🩹 Fixes

- Prevent `spawn_blocking` from being imported on non-Unix platforms ([c2349e5](https://github.com/kiki-kanri/rs-pathkit/commit/c2349e5))

### 🏡 Chore

- Minimize `tokio` features in dev-dependencies ([6140780](https://github.com/kiki-kanri/rs-pathkit/commit/6140780))

### 🤖 CI

- Add test on release and upload codecov workflow ([1c677b9](https://github.com/kiki-kanri/rs-pathkit/commit/1c677b9))

### ❤️ Contributors

- Kiki-kanri

## v0.8.1

[compare changes](https://github.com/kiki-kanri/rs-pathkit/compare/v0.8.0...v0.8.1)

### 🚀 Enhancements

- Change `Path` struct to tuple, and add more derive and traits, add `to_path_buf` method ([f03a498](https://github.com/kiki-kanri/rs-pathkit/commit/f03a498))
- Add `with_extension` method and remove redundant methods identical to underlying implementation, use deref for direct calls ([4d1eff7](https://github.com/kiki-kanri/rs-pathkit/commit/4d1eff7))

### 🔥 Performance

- Minimize `tokio` features ([c90f8e4](https://github.com/kiki-kanri/rs-pathkit/commit/c90f8e4))

### 🩹 Fixes

- Resolve ownership consumption issue in div operation ([fccd844](https://github.com/kiki-kanri/rs-pathkit/commit/fccd844))

### 💅 Refactors

- Replace some `Path` impls with `derive` ([02ed791](https://github.com/kiki-kanri/rs-pathkit/commit/02ed791))

### 🏡 Chore

- Upgrade dependencies ([60a214d](https://github.com/kiki-kanri/rs-pathkit/commit/60a214d))
- Upgrade dependencies ([0876246](https://github.com/kiki-kanri/rs-pathkit/commit/0876246))
- Update `.gitignore` and `modify-files-permissions.sh` ([ad5c35f](https://github.com/kiki-kanri/rs-pathkit/commit/ad5c35f))
- Update scripts ([64d1874](https://github.com/kiki-kanri/rs-pathkit/commit/64d1874))
- Update vscode setting ([679cf39](https://github.com/kiki-kanri/rs-pathkit/commit/679cf39))
- Add cargo alias config ([23ef3d6](https://github.com/kiki-kanri/rs-pathkit/commit/23ef3d6))
- Upgrade dependencies ([36c663b](https://github.com/kiki-kanri/rs-pathkit/commit/36c663b))
- Remove makefile ([8412ad6](https://github.com/kiki-kanri/rs-pathkit/commit/8412ad6))
- Add `.editorconfig` ([75290f7](https://github.com/kiki-kanri/rs-pathkit/commit/75290f7))
- Update release script ([8c85f4f](https://github.com/kiki-kanri/rs-pathkit/commit/8c85f4f))
- Update scripts ([0982503](https://github.com/kiki-kanri/rs-pathkit/commit/0982503))
- Lint code ([1574193](https://github.com/kiki-kanri/rs-pathkit/commit/1574193))
- Replace exclude with include from Cargo.toml ([c7e536a](https://github.com/kiki-kanri/rs-pathkit/commit/c7e536a))
- Lint code ([8bffd72](https://github.com/kiki-kanri/rs-pathkit/commit/8bffd72))

### 🎨 Styles

- Add rustfmt config and format all code ([2c74d28](https://github.com/kiki-kanri/rs-pathkit/commit/2c74d28))

### ❤️ Contributors

- Kiki-kanri

## v0.8.0

[compare changes](https://github.com/kiki-kanri/rs-pathkit/compare/v0.7.1...v0.8.0)

### 🚀 Enhancements

- Extend div operator overloading to support more concatenation types ([7129469](https://github.com/kiki-kanri/rs-pathkit/commit/7129469))

### 🩹 Fixes

- **Cargo.toml:** Correctly configure exclude field for files not to be uploaded ([9eaad83](https://github.com/kiki-kanri/rs-pathkit/commit/9eaad83))

### ❤️ Contributors

- kiki-kanri

## v0.7.1

[compare changes](https://github.com/kiki-kanri/rs-pathkit/compare/v0.7.0...v0.7.1)

### 💅 Refactors

- Change `read_json` generic parameter T type to `for<'de> Deserialize<'de>` ([d6d0af7](https://github.com/kiki-kanri/rs-pathkit/commit/d6d0af7))

### 🏡 Chore

- Add ignore for cargo publish ([52e1e6f](https://github.com/kiki-kanri/rs-pathkit/commit/52e1e6f))

### ❤️ Contributors

- kiki-kanri

## v0.7.0

[compare changes](https://github.com/kiki-kanri/rs-pathkit/compare/v0.6.0...v0.7.0)

### 🚀 Enhancements

- Add `read_json` and `write_json` methods to `FsOps` ([85f7504](https://github.com/kiki-kanri/rs-pathkit/commit/85f7504))

### 🩹 Fixes

- Ensure methods end with `_sync` in `SyncFsOps` ([cd34b00](https://github.com/kiki-kanri/rs-pathkit/commit/cd34b00))

### ✅ Tests

- Add initial `chmod` unit tests and dependencies ([ad0a617](https://github.com/kiki-kanri/rs-pathkit/commit/ad0a617))

### ❤️ Contributors

- kiki-kanri

## v0.6.0

[compare changes](https://github.com/kiki-kanri/rs-pathkit/compare/v0.5.0...v0.6.0)

### 🚀 Enhancements

- Add `read_to_string` method to `FsOps` ([1fff3d4](https://github.com/kiki-kanri/rs-pathkit/commit/1fff3d4))
- Add `read` and `read_dir` methods to `FsOps` ([58988cf](https://github.com/kiki-kanri/rs-pathkit/commit/58988cf))
- Add `write` method to `FsOps` ([d1cdf8c](https://github.com/kiki-kanri/rs-pathkit/commit/d1cdf8c))

### 🏡 Chore

- Upgrade dependencies ([cbaa8eb](https://github.com/kiki-kanri/rs-pathkit/commit/cbaa8eb))

### ✅ Tests

- Add unit tests for `core.rs` ([f4fb9d8](https://github.com/kiki-kanri/rs-pathkit/commit/f4fb9d8))
- Add unit tests for `traits.rs` ([f060ede](https://github.com/kiki-kanri/rs-pathkit/commit/f060ede))
- Change test functions name in `core.rs` ([78efe5b](https://github.com/kiki-kanri/rs-pathkit/commit/78efe5b))
- Add unit tests for `div.rs` ([e85f96c](https://github.com/kiki-kanri/rs-pathkit/commit/e85f96c))
- Add `Makefile.toml` and test-related commands ([facdaf7](https://github.com/kiki-kanri/rs-pathkit/commit/facdaf7))

### ❤️ Contributors

- kiki-kanri

## v0.5.0

[compare changes](https://github.com/kiki-kanri/rs-pathkit/compare/v0.4.0...v0.5.0)

### 🚀 Enhancements

- Add `SyncFsOps` trait and impl ([84055c0](https://github.com/kiki-kanri/rs-pathkit/commit/84055c0))
- Add `metadata` method to `FsOps` ([d5ee9a7](https://github.com/kiki-kanri/rs-pathkit/commit/d5ee9a7))
- Add `empty_dir` and `get_file_size` methods to `FsOps` ([1a615d2](https://github.com/kiki-kanri/rs-pathkit/commit/1a615d2))
- Add `remove_dir_all` method to `FsOps` ([ba87e22](https://github.com/kiki-kanri/rs-pathkit/commit/ba87e22))

### 💅 Refactors

- ⚠️ Rename methods in `FsOps` ([60395aa](https://github.com/kiki-kanri/rs-pathkit/commit/60395aa))

#### ⚠️ Breaking Changes

- ⚠️ Rename methods in `FsOps` ([60395aa](https://github.com/kiki-kanri/rs-pathkit/commit/60395aa))

### ❤️ Contributors

- kiki-kanri

## v0.4.0

[compare changes](https://github.com/kiki-kanri/rs-pathkit/compare/v0.3.0...v0.4.0)

### 🚀 Enhancements

- Add `chmod` and `set_permissions` methods to `AsyncFsOps` ([4842f83](https://github.com/kiki-kanri/rs-pathkit/commit/4842f83))
- Add `chown` methods to `AsyncFsOps` ([e2b651f](https://github.com/kiki-kanri/rs-pathkit/commit/e2b651f))
- Add `rmdir` and `truncate` methods to `AsyncFsOps` ([9f279e7](https://github.com/kiki-kanri/rs-pathkit/commit/9f279e7))
- Add methods to `AsyncFsOps` implementation for checking path types (file, fifo, dir, etc.) ([2d2344e](https://github.com/kiki-kanri/rs-pathkit/commit/2d2344e))

### 🩹 Fixes

- Correct incorrect '.release.toml' file name ([e57cd7b](https://github.com/kiki-kanri/rs-pathkit/commit/e57cd7b))

### 💅 Refactors

- Modify `chmod` operation to exclude compilation on non-Unix systems ([bb34ad9](https://github.com/kiki-kanri/rs-pathkit/commit/bb34ad9))
- ⚠️ Remove `mkdirs` method from `AsyncFsOps` ([30f8a89](https://github.com/kiki-kanri/rs-pathkit/commit/30f8a89))

### 🏡 Chore

- Add nodejs config to `.gitignore` ([dc01dfb](https://github.com/kiki-kanri/rs-pathkit/commit/dc01dfb))
- Add tool to generate changelog and modify `.release.toml` ([66fe864](https://github.com/kiki-kanri/rs-pathkit/commit/66fe864))
- Add `CHANGELOG.md` ([c84ac9a](https://github.com/kiki-kanri/rs-pathkit/commit/c84ac9a))
- Modify `description` field in `Cargo.toml` ([f08a3f0](https://github.com/kiki-kanri/rs-pathkit/commit/f08a3f0))
- Add `modify-files-permissions.sh` script ([57a5a51](https://github.com/kiki-kanri/rs-pathkit/commit/57a5a51))
- Remove `release.toml` ([225d53d](https://github.com/kiki-kanri/rs-pathkit/commit/225d53d))
- Automate release process with script ([f2c4b19](https://github.com/kiki-kanri/rs-pathkit/commit/f2c4b19))
- Update release script to disallow any uncommitted files ([7da0de1](https://github.com/kiki-kanri/rs-pathkit/commit/7da0de1))

#### ⚠️ Breaking Changes

- ⚠️ Remove `mkdirs` method from `AsyncFsOps` ([30f8a89](https://github.com/kiki-kanri/rs-pathkit/commit/30f8a89))

### ❤️ Contributors

- kiki-kanri

## v0.3.0

[compare changes](https://github.com/kiki-kanri/rs-pathkit/compare/v0.2.0...v0.3.0)

### 🚀 Enhancements

- Add `canonicalize` method to path impl ([f002203](https://github.com/kiki-kanri/rs-pathkit/commit/f002203))
- Add absolutize-related methods to path impl ([ccf4428](https://github.com/kiki-kanri/rs-pathkit/commit/ccf4428))
- Add some methods to path impl ([fafe1e7](https://github.com/kiki-kanri/rs-pathkit/commit/fafe1e7))
- Add initial implementation of 'AsyncFsOps' structure for extending 'Path' functionality ([a91eb8b](https://github.com/kiki-kanri/rs-pathkit/commit/a91eb8b))

### 🩹 Fixes

- Correct incorrect import paths in `lib.rs` ([1d0edcd](https://github.com/kiki-kanri/rs-pathkit/commit/1d0edcd))
- Resolve issues in `async_fs_ops.rs` ([4915e70](https://github.com/kiki-kanri/rs-pathkit/commit/4915e70))

### 💅 Refactors

- Remove `return` statements ([c1a7035](https://github.com/kiki-kanri/rs-pathkit/commit/c1a7035))
- Simplify parts of the code ([c3a3cdb](https://github.com/kiki-kanri/rs-pathkit/commit/c3a3cdb))
- Remove 'path' folder and move files to the root directory ([f6c4d7d](https://github.com/kiki-kanri/rs-pathkit/commit/f6c4d7d))
- Explicitly use 'return' for function return values ([dfbf607](https://github.com/kiki-kanri/rs-pathkit/commit/dfbf607))

### 📖 Documentation

- Edit readme ([4e064df](https://github.com/kiki-kanri/rs-pathkit/commit/4e064df))

### 🏡 Chore

- Add required dependencies ([7c5a82d](https://github.com/kiki-kanri/rs-pathkit/commit/7c5a82d))

### ❤️ Contributors

- kiki-kanri

## v0.2.0

[compare changes](https://github.com/kiki-kanri/rs-pathkit/compare/v0.1.0...v0.2.0)

### 🚀 Enhancements

- Implement `AsRef`, `Clone`, `Display`, `Eq`, and `PartialEq` traits for path struct ([7e7d7c6](https://github.com/kiki-kanri/rs-pathkit/commit/7e7d7c6))
- Add join method and implement div operator overloading for path ([2b45288](https://github.com/kiki-kanri/rs-pathkit/commit/2b45288))
- Add `parent` method to path impl ([1f19c95](https://github.com/kiki-kanri/rs-pathkit/commit/1f19c95))

### 💅 Refactors

- Split path struct and impl into separate files ([ba7ec6f](https://github.com/kiki-kanri/rs-pathkit/commit/ba7ec6f))
- Modify `lib.rs` to keep path file private and expose only Path struct ([d8bdf79](https://github.com/kiki-kanri/rs-pathkit/commit/d8bdf79))

### ❤️ Contributors

- kiki-kanri

## v0.1.0

[compare changes](https://github.com/kiki-kanri/rs-pathkit/compare/fcf92e4...v0.1.0)

### 🚀 Enhancements

- Add base `Path` struct ([22d3e3b](https://github.com/kiki-kanri/rs-pathkit/commit/22d3e3b))

### 🩹 Fixes

- Remove incorrect items from categories list in Cargo.toml ([150b72d](https://github.com/kiki-kanri/rs-pathkit/commit/150b72d))

### 🏡 Chore

- Add .gitignore ([1534395](https://github.com/kiki-kanri/rs-pathkit/commit/1534395))
- Add vscode setting ([63e1800](https://github.com/kiki-kanri/rs-pathkit/commit/63e1800))
- Add Cargo.toml and package info ([3b2fc17](https://github.com/kiki-kanri/rs-pathkit/commit/3b2fc17))
- Add empty README ([3629f48](https://github.com/kiki-kanri/rs-pathkit/commit/3629f48))
- Rename package to pathkit ([4d66bab](https://github.com/kiki-kanri/rs-pathkit/commit/4d66bab))
- Add `.release.toml` ([102da03](https://github.com/kiki-kanri/rs-pathkit/commit/102da03))

### ❤️ Contributors

- kiki-kanri
