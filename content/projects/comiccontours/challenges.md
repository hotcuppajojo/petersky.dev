## Technical Challenges

### Bridging incompatible representations

Landmarks are explicit geometric coordinates; StyleCariGAN consumes learned latent/style values. Finding a useful mapping required experimentation with network depth, output dimensions, tensor shape, losses, and the point in the generator where the representation should enter.

### Legacy research dependencies

The generator expected an old PyTorch/CUDA stack and custom compiled operators. Moving it to the available Linux system exposed dependency, compiler, API, checkpoint, and device-placement issues that had to be resolved together.

### GPU memory pressure

The mapping experiments and generator were memory intensive. I tried mixed precision, gradient checkpointing, allocator configuration, TF32, cache cleanup, smaller batches, explicit tensor deletion, and interruption-safe checkpointing.

### Training-data alignment

The model needed exact correspondence between a landmark file, an original image, and a GAN-generated target. Naming, path handling, preprocessing, normalization, and missing-pair filtering all became part of the model’s correctness.

### Fast-moving experimental interfaces

The project preserved multiple approaches and dimensional contracts. Tests and inference code had to be revised as the model changed. The final archive captures that evolution, including some stale test assumptions and an alternate palette-driven demo path.

### Team integration

The ML path had to coexist with UI, security, database, statistical-analysis, and deterministic augmentation work owned across the team. Modular folders and explicit file contracts reduced the cost of integrating those independently changing subsystems.
