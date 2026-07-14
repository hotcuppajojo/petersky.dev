## Lessons Learned

### Integration work can be the research contribution

Using an existing model did not make the work trivial. The difficult part was understanding its internal assumptions, designing a representation bridge, modernizing the runtime, and connecting it to a larger application without misrepresenting authorship.

### A model interface is a data contract

The landmark vector, normalization, style dimensionality, checkpoint shape, and generator entry point all needed explicit definitions. Allowing those contracts to drift created avoidable confusion. Today I would encode them in typed configuration, assert every tensor shape, and version checkpoints with their schema.

### Reproducibility must be designed early

A working Linux environment is not the same as a reproducible environment. I would now commit a lockfile or container definition, record exact GPU/CUDA/PyTorch versions, separate downloaded weights from source, and provide one verified command for training and one for inference.

### Tests need tiers

CPU-safe unit tests, data-contract tests, GPU integration tests, and long-running model tests should be isolated. Importing GPU extensions during general test collection made the suite fragile even though the individual application tests were valuable.

### Preserve the evidence, not only the final screenshot

Branches, commits, logs, model metadata, generated outputs, diagrams, and explanations of failed approaches are part of the engineering record. This CKB dossier exists because those details are much harder to reconstruct two years later than they are to capture during development.
