# petersky.dev

JoJo Petersky's Leptos portfolio and public project knowledge base.

## Development

The repository uses the pinned Rust toolchain and Trunk version checked into the project. Trunk is the canonical SCSS compiler for both development and deployment.

```bash
trunk serve
```

The development site is available at `http://127.0.0.1:8080` by default.

Run the verification suites with:

```bash
cargo fmt --all -- --check
cargo test --workspace --all-features
trunk build --release
npm ci --prefix end2end
npm --prefix end2end test
```

The root npm Sass scripts remain available only as an optional standalone local watcher; their ignored `style/main.css` output is not part of the Trunk build or deployment pipeline.

## Project content

Public project records live under `content/projects/`. Each project uses strict schema version `1.0` metadata, a section manifest, and public Markdown bodies. The build-time content compiler validates and converts these sources into static Rust values and precompiled HTML; the browser performs no YAML deserialization or Markdown compilation.

See [docs/content-system.md](docs/content-system.md) for the content contract, privacy boundary, media deferral, and CSR routing behavior.

Private Career Knowledge Base records, evidence mappings, résumé material, interview notes, and unpublished media are intentionally excluded from this repository's public content input.

## Deployment

GitHub Actions builds the client-rendered Trunk application and publishes `target/site/pkg` to GitHub Pages. A generated `404.html` shell provides the static-host fallback required for direct client-side routes. Unknown paths render the application's Not Found view; HTTP response status remains host-controlled.

## License

See [LICENSE](LICENSE).
