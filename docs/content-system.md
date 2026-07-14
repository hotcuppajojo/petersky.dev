# Public project content system

The portfolio consumes a versioned public projection of the Career Knowledge Base. Private CKB records, evidence mappings, résumé material, interview notes, local paths, and unpublished assets are not website inputs.

## Build pipeline

```text
content/projects/*/{project.yaml,sections.yaml,*.md}
                         |
                         v
tools/content-compiler: strict parsing, validation, visibility filtering,
                        Markdown compilation, deterministic normalization
                         |
                         v
$OUT_DIR/{published_projects.rs,project-html/**}
                         |
                         v
Leptos renders static PublishedProject and PublishedSection values
```

`build.rs` is only an invocation adapter. Runtime code contains no YAML deserializer or Markdown compiler, and malformed public content fails the Rust build.

Only section metadata and filesystem metadata are read before visibility is evaluated. Draft and private Markdown bodies are not opened or emitted. Generated projects and sections are sorted deterministically, and all referenced paths must be regular, non-symlinked files inside their project directory.

## Supported contract

The supported public contract is exactly schema version `1.0`, defined under `content-schemas/v1/`. The compiler's strict Rust source models are the authoritative build parser; the checked-in JSON Schemas are the machine-readable public mirror of that contract. A compiler test runs representative valid and invalid documents through both definitions so required fields, strict nesting, versions, and link policies cannot drift silently. Every project has a project record and section manifest. Markdown owns each section's visible H2, which must match the manifest navigation title; stable section IDs provide anchors.

Media is deliberately deferred. Version 1 rejects Markdown images and does not infer publication or placement from files found under `assets/` or `diagrams/`. A future v1.1 contract must link public assets to sections, require accessibility metadata, validate visibility, and generate deployable artifacts before the site renders them.

## Routing and 404 behavior

The deployed site remains a client-rendered Trunk application. Known direct routes load through the static-host fallback, and unknown routes render the application's Not Found component. The HTTP status of a fallback response is controlled by the static host and is not treated as an application invariant.

GitHub Pages receives a generated `404.html` copy of the Trunk shell so direct CSR routes can boot. A future requirement for route-specific HTTP status codes or crawler-ready HTML would require static route generation, host-level routing, or server rendering.

## Publication rules

- Directory name, project ID, slug, and manifest project ID must agree.
- Project and section IDs, section files, and order values must be unique.
- Unknown schema versions, unknown fields, unsafe paths or links, missing referenced files, and recursively discovered unmanifested Markdown fail the build.
- Visibility filtering happens before Markdown bodies are read.
- Generated output contains no timestamps and must be byte-stable for identical inputs.
- Private CKB content never belongs under `content/projects/`.

CI also performs a release-WASM privacy probe using the synthetic project under `tests/fixtures/wasm-privacy/`. The probe requires a public control marker to reach a separate optimized WASM while unreadable private and draft bodies remain absent. The production build then verifies that no probe marker can enter the deployable artifact. `PETERSKY_CONTENT_PROJECTS_ROOT` exists only to select this acceptance fixture; normal builds always compile `content/projects/`.
