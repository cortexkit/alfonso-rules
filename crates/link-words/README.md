# link-words

Whether a link's words name a site other than the web page its address leads to. The crate is pure data and rules: no clock, connection, file or storage, and no panics on link text.

## The Public Suffix List

- List file: [`public_suffix_list.dat`](public_suffix_list.dat) — Mozilla's Public Suffix List, copied unchanged from <https://publicsuffix.org/list/public_suffix_list.dat>.
- Version (in the file's header): `2026-12-23_14-22-00_UTC` (`// COMMIT: fb7b2f6c14cfb03225337305b59adbc9a0fadc1e`).
- Licence (also named in the file's header, beside its version): **Mozilla Public License, version 2.0 (MPL 2.0)** — <https://mozilla.org/MPL/2.0/>. The licence text is in [`LICENSE-MPL-2.0`](LICENSE-MPL-2.0). The rest of this crate is MIT like the workspace.
- The generated table in `src/psl_table.rs` is derived from that MPL 2.0 list file and carries its licence notice in its header.

The `psl` crate has the same list as thousands of Rust functions, which adds about 530 KB to an app's library. The sorted table here (`src/psl_table.rs`) adds about 180 KB.

### Regenerating the table

```sh
cargo run -p link-words --example make_table
cargo fmt -p link-words
```

`tools/psl_table.rs` holds the generator. A unit test regenerates the source in memory from `public_suffix_list.dat` and checks it equals `src/psl_table.rs`, checks the decoded table entries against an independent parse of the list file, and checks lookups against both an independent reading of the list's rules and (as a development-only dependency, pinned to `psl` `=2.1.284`) the `psl` crate.
