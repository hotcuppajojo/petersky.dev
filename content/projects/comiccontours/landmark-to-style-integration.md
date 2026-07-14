## Landmark-to-Style Integration

### The representation problem

Facial landmarks and StyleCariGAN speak different technical languages. The landmarking system produces explicit two-dimensional geometry: 68 facial points, each with an `(x, y)` coordinate. StyleCariGAN expects learned style controls inside a generative network. Passing one directly to the other is not a reshape operation; it requires a learned translation between representations.

I built that translation layer.

```text
portrait
  → 68-point landmark detection
  → 136 flattened coordinate values
  → learned landmark-to-style mapping
  → style representation
  → StyleCariGAN handoff
  → generated caricature
```

### Data boundary

I extended the landmarking pipeline to write standard `.pts` files alongside annotated images, CSV data, and NumPy arrays. That file contract separated detector execution from model training and let the ML subsystem pair:

- landmark geometry,
- the corresponding source portrait, and
- a GAN-generated caricature target.

The preserved dataset loader recursively discovers `.pts` files, checks for paired images, normalizes the image data, and creates train/validation splits.

### Iterative model work

The source preserves multiple approaches because this was a substantial trial-and-error undertaking rather than a single clean implementation:

1. **Direct representation regression.** An early implementation attempted to predict generator-side style information directly from landmark coordinates with mean-squared error.
2. **Residual mapping network.** A later package used a fully connected residual architecture with batch normalization, ReLU, dropout, checkpoint loading, training, validation, and inference utilities.
3. **Paired-image supervision experiments.** The later training path paired original and GAN-generated images and explored feature/perceptual supervision.
4. **Generator handoff.** The generation package loads the landmark mapper, produces style vectors, and contains the integration path that passes those representations into StyleCariGAN.

### Engineering constraints

The difficult work was not limited to model code. I had to reconcile changing tensor contracts, legacy generator interfaces, checkpoint schemas, and GPU limits. The repository records experiments with:

- mixed-precision training,
- gradient checkpointing,
- TF32,
- CUDA allocator configuration,
- cache cleanup and device-aware loading,
- interruption-safe checkpoint saves,
- partial checkpoint loading, and
- separate 128-dimensional experimental mapping output and 512-dimensional generator-facing style contracts.

The current Linux drive retains **five landmark-to-style checkpoints**, including epoch-specific saves. Each is approximately 3.2 GB, which is consistent with the unusually deep experimental residual configuration preserved in the snapshot.

### Demonstration boundary

The project’s StyleCariGAN application path was working and was demonstrated at Innovation Day. The surviving post-event UI snapshot routes the desktop application through a predefined StyleCariGAN style-palette path for reliability. The learned landmark-to-style handoff is preserved as a parallel research subsystem and is confirmed as a successful development result, but the available evidence does not prove that the public Innovation Day run itself used the learned mapper.

That distinction is useful, not damaging: it separates a dependable public demonstration from the higher-risk representation-learning research that I undertook around it.
