# country-names

The names of countries in the six languages of the apps, by their two letters. An app on a computer uses them for the guess about where a new computer is, such as “near Boston, United States”. Phones ask their system instead.

## Where the names are from

- They are the plain names of Unicode's CLDR, unchanged, and not its short or variant forms: **CLDR 49.1.0**, the npm package [`cldr-localenames-full`](https://www.npmjs.com/package/cldr-localenames-full) 49.1.0, files `main/<language>/territories.json`. For Simplified Chinese that is `zh-Hans`.
- There is a name for each of the 249 officially assigned two-letter codes of ISO 3166-1, and for `XK`, Kosovo.
- Licence: **Unicode License v3 (`Unicode-3.0`)**. Its text is in [`LICENSE-UNICODE`](LICENSE-UNICODE), and it holds for the files in `src/names/`. The rest of this crate is MIT like the workspace.

## Take a newer version

Download the package, unpack it, and give the script its folder. The script itself downloads nothing. It stops if a name is missing or CLDR has a code that it doesn't know.

```sh
python3 crates/country-names/scripts/make_names.py <folder>/package
cargo fmt --all --check
cargo test -p country-names
```

Look at each changed name, write the new version above, and copy the package's `LICENSE` to `LICENSE-UNICODE`.
