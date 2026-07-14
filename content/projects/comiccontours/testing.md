## Testing Strategy

I authored the project’s complete automated test suite. The latest snapshot contains 14 canonical test modules with 86 test cases, plus two duplicate local copies created by file synchronization.

The suite covered:

- Facial-landmark detection, feature grouping, serialization, malformed input, no-face input, and multiple-face input.
- Euclidean-distance calculations, regional feature averages, global averages, and standard deviations.
- Landmark loading and feature-name/index mappings.
- Eye, nose, and mouth augmentation.
- Mask and inverse-mask generation.
- Resizing, overlays, alpha blending, and image utilities.
- End-to-end augmentation integration.
- Landmark-to-style model construction, dataset loading, checkpoint loading, training/validation entry points, output shape, and NaN/Inf checks.

The Git history records a stabilized point on March 5, 2024 where all tests were passing. Development continued after that point, and the preserved `integrated-gan` snapshot contains experimental ML API drift and a CUDA-dependent import path, so it should be treated as a research-development snapshot rather than a polished release tag.

That distinction is useful rather than embarrassing. It shows why test suites need to evolve with experimental interfaces and why a final release should pin the environment, isolate GPU-only tests, remove package-level import side effects, and run a CPU-safe test tier in continuous integration.
