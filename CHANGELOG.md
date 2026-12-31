## [0.7.0] - 2026-12-31

### Build

- **deps:** Drop unused serde and serde_json from codegen



### ⚡ Features


- Add security schemes (closes #19) ([#19](https://github.com/mlilback/asyncapi-rust/issues/19))


### 🐛 Bug Fixes


- Point unknown tag and security references at the name


### 📚 Documentation


- Release with cargo publish --workspace and keep changelog fixes

- Correct the schemars version in the crate install snippet




## [0.6.0] - 2026-12-18

### Build

- Raise the minimum supported Rust version to 1.88

- **deps:** Move to syn 3 and require serde_json >= 1.0.157



### ⚡ Features


- Reject generic types in message lists with a clear error (closes #23) ([#23](https://github.com/mlilback/asyncapi-rust/issues/23))

- Add reply info to operations (closes #20) ([#20](https://github.com/mlilback/asyncapi-rust/issues/20), [#17](https://github.com/mlilback/asyncapi-rust/issues/17))

- Add support for tags (closes #16) ([#16](https://github.com/mlilback/asyncapi-rust/issues/16))

- Title and summary on channels and operations ([#28](https://github.com/mlilback/asyncapi-rust/pull/28))

- Add specification extensions (closes #13) ([#13](https://github.com/mlilback/asyncapi-rust/issues/13))


### 🐛 Bug Fixes


- Keep the tag discriminant on newtype enum variants (closes #18) ([#18](https://github.com/mlilback/asyncapi-rust/issues/18))

- Emit channel and operation descriptions (closes #24) ([#24](https://github.com/mlilback/asyncapi-rust/issues/24))

- Apply container rename_all to tagged-enum variant discriminants ([#25](https://github.com/mlilback/asyncapi-rust/issues/25), [#26](https://github.com/mlilback/asyncapi-rust/pull/26))


### 📚 Documentation


- Add 0.5.x → 0.6.0 migration guide and request/reply section




### New Contributors

* @StayBlue made their first contribution with the #25 fix, cherry-picked from #26
* @The1TrueJoe made their first contribution in #28

## [0.5.0] - 2026-07-24

### ⚡ Features


- Add AsyncAPI MQTT bindings for server, operation, and message (#12) ([#12](https://github.com/mlilback/asyncapi-rust/issues/12), [#11](https://github.com/mlilback/asyncapi-rust/issues/11), [#14](https://github.com/mlilback/asyncapi-rust/issues/14), [#15](https://github.com/mlilback/asyncapi-rust/issues/15))


### 🐛 Bug Fixes


- Surface malformed asyncapi/mqtt attribute errors as compile errors ([#14](https://github.com/mlilback/asyncapi-rust/issues/14))




### New Contributors

* @pureions made their first contribution in #12


## [0.4.0] - 2026-06-19

### 🐛 Bug Fixes


- Replace HashMap with IndexMap for deterministic spec output (closes #9) ([#9](https://github.com/mlilback/asyncapi-rust/issues/9))


### 📚 Documentation


- Add 0.3.x → 0.4.0 migration guide and update version references




## [0.3.0] - 2026-06-19

### ⚙️ Miscellaneous


- Merge release/0.3.0 into main


### 📚 Documentation


- Update README for 0.3.0 and regenerate CHANGELOG


### 🧪 Testing


- Expand coverage to ~98% and add CI coverage reporting




## [0.3.0-beta.3] - 2026-06-19

### 🐛 Bug Fixes


- Use variant ident as message name; add message_name override; detect collisions (closes #8) (reported by @mlilback, [#8](https://github.com/mlilback/asyncapi-rust/issues/8))




## [0.3.0-beta.2] - 2026-06-19

### 🐛 Bug Fixes


- Hoist shared $defs into components.schemas; rewrite payload $refs (closes #7) ([#7](https://github.com/mlilback/asyncapi-rust/issues/7), [#6](https://github.com/mlilback/asyncapi-rust/issues/6))




## [0.3.0-beta.1] - 2026-06-19

### Style


- Apply rustfmt formatting to server_variables.rs


### ⚙️ Miscellaneous


- Fix rustfmt formatting issues

- Add reporter/contributor credit tokens to cliff changelog template


### ⚡ Features


- Add pre-commit hooks and enhanced release script


### 🐛 Bug Fixes


- Resolve clippy warnings in examples

- Bring Parameter object into AsyncAPI 3.0 compliance (closes #5) (reported by @pureions, [#5](https://github.com/mlilback/asyncapi-rust/issues/5))

- Handle open-ended JSON Schemas (e.g. serde_json::Value) without panic (closes #4) (reported by @csells, [#4](https://github.com/mlilback/asyncapi-rust/issues/4))

- Emit per-variant payload schema for tagged enums; embed $defs (closes #6, closes #2) ([#6](https://github.com/mlilback/asyncapi-rust/issues/6), [#2](https://github.com/mlilback/asyncapi-rust/issues/2), [#2](https://github.com/mlilback/asyncapi-rust/issues/2))


### 📚 Documentation


- Remove early development notice from README

- Update channel parameter docs to reflect AsyncAPI 3.0 Parameter fields




## [0.2.0] - 2025-11-07

### ⚙️ Miscellaneous


- Fix rustfmt formatting issues

- Add git-cliff for changelog generation


### ⚡ Features


- Add server variables and channel parameters support


### 🐛 Bug Fixes


- Support module paths in #[asyncapi_messages(...)]

- Support schemars 1.1 schema type arrays for optional fields


### 📚 Documentation


- Generate retroactive CHANGELOG.md for v0.1.0 and v0.1.1

- Add server_variables.rs example




## [0.1.1] - 2025-11-06

### ⚙️ Miscellaneous


- Add README to crates.io metadata (v0.1.1)




## [0.1.0] - 2025-11-06

### ⚙️ Miscellaneous


- Add .dev-notes.md to gitignore

- Gitignore personal development scripts


### ⚡ Features


- Add workspace structure and CI/CD pipeline

- Implement ToAsyncApiMessage derive macro

- Add JSON Schema generation with schemars integration

- Implement #[asyncapi(...)] helper attributes

- Add triggers_binary attribute for binary message support

- Implement #[derive(AsyncApi)] for spec generation

- Enhance AsyncApi derive with servers, channels, and operations

- Add message integration with #[asyncapi_messages(...)]


### 📚 Documentation


- Add working examples and update README

- Add spec file generation and rustdoc integration guide

- Add real-world framework integration examples

- Comprehensive rustdoc enhancements across all crates

- Update README with message integration feature




### New Contributors

* @mlilback made their first contribution



