## My Role

I joined ComicContours as a senior design team member and became the primary engineer for the project’s web presence, testing infrastructure, landmarking updates, and generative-model integration.

### I built

- The complete project website, including layout, content, GitHub Pages deployment, and custom-domain configuration.
- The complete automated test suite for landmarking, feature math, image utilities, augmentation, masks, overlays, and ML integration.
- The landmark-to-style subsystem: dataset loading, model architecture, training and validation loops, checkpoint loading, style-vector generation, and generator handoff.
- The `.pts` serialization path that converted detected facial landmarks into a reusable training-data contract.
- The Linux-based integration workflow and experimental GPU-memory-management strategies.

### I substantially modified

- The facial-landmark pipeline, including validation, annotation, CSV/NumPy storage, `.pts` output, multiprocessing, and integration boundaries.
- The StyleCariGAN fork so it could run in the available newer environment, including imports, paths, checkpoint behavior, image-resampling APIs, and device handling.
- The repository structure, shared path utilities, documentation, comments, augmentation code, and blending tests.

### I did not build

- The StyleCariGAN architecture, original training approach, or pretrained weights.
- The dlib 68-point predictor.
- My teammates’ primary subsystems: statistical feature analysis/manual augmentation and the desktop UI/account-security workflow.

That boundary matters. The value of my work was not claiming ownership of the underlying GAN; it was engineering the integration layer and surrounding software required to make research code participate in an end-to-end application.
