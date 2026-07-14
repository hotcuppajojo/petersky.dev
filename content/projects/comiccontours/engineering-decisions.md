## Engineering Decisions

### Reuse a research generator instead of training a GAN from scratch

A single-semester team project did not have the data, compute, or time to reproduce a state-of-the-art caricature generator. Reusing StyleCariGAN let us focus on the application and on a new geometry-conditioned control path. The tradeoff was inheriting a fragile legacy environment and an unfamiliar internal representation.

### Keep the translation model separate

The landmark mapping network lived in its own package rather than being embedded invisibly inside landmark detection or the generator. This made data loading, training, validation, checkpointing, and inference independently testable and easier to replace.

### Use `.pts` as a stable geometry boundary

Writing standard point files created a portable interface between landmark extraction and ML training. It also made samples inspectable and compatible with the 300W-style dataset organization used during experimentation.

### Preserve both deterministic and generative paths

OpenCV-based augmentation supplied an understandable fallback and a source of feature-level experiments while the GAN integration remained high-risk. The project could continue delivering functionality even when the research path was unstable.

### Move the integration to Linux

The custom CUDA extensions and research dependencies were materially easier to manage in Linux than in the original Windows environment. The move reduced one category of friction but also reinforced the need for a pinned environment specification.

### Optimize only after observing the bottleneck

Mixed precision, checkpointing, TF32, allocator settings, and explicit cache management were added in response to observed memory and runtime failures. Some experiments became overly complex, which is a useful lesson: optimization needs measurement and a smaller baseline model before depth or memory work escalates.
