## Results and Evidence

### Demonstrated result

ComicContours was demonstrated as a working senior-capstone application at **UNR Innovation Day on May 3, 2024**. The application accepted face images, performed landmark and image-processing workflows, and produced StyleCariGAN caricature outputs that could be viewed through the desktop interface.

### Preserved technical evidence

A July 2026 capture of the Linux project directory records:

- the active `integrated-gan` branch at commit `3a7bc13`,
- five trained landmark-to-style checkpoints,
- 35 named GAN output images associated with application inputs,
- 19,013 images in a bulk GAN-output directory,
- 63 processed landmark images,
- 64 deterministic augmentation outputs,
- full model and image manifests,
- SHA-256 hashes for model artifacts, and
- the current Python/package and Ubuntu-upgrade records.

Two representative private evidence rows have also been preserved as original → landmark overlay → GAN output → deterministic augmentation comparisons. They remain private until image ownership and publication consent are documented.

### What the evidence supports

The source and artifacts support these claims:

- StyleCariGAN was successfully integrated into the ComicContours application.
- The working application produced and retained GAN caricature outputs.
- A landmark-to-style model was implemented and trained, with multiple checkpoints preserved.
- Landmark-derived style representations reached the StyleCariGAN generation path during development.
- The project was publicly demonstrated at Innovation Day.
- The entire testing, web, landmark-integration, and GAN-integration body of work belonged to my contribution boundary.

### What I do not claim

The project did not create the original StyleCariGAN architecture or pretrained weights. It also did not retain a trustworthy quantitative image-quality benchmark, final loss report, or reproducible one-command release. The public case study therefore presents the work as a successful **research prototype and systems-integration project**, not as a production ML system.
