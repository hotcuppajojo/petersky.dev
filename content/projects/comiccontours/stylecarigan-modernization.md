## StyleCariGAN Modernization

StyleCariGAN was published as a research implementation with a tightly coupled legacy environment. Integrating it into ComicContours required more than importing a package. I updated the fork to operate inside the project’s Linux application, including path resolution, package imports, checkpoint handling, image-resampling APIs, output directories, and device placement.

Modernization work visible in the source includes:

- replacing removed Pillow resampling APIs with `Image.LANCZOS`,
- converting standalone-script imports into application package imports,
- adapting file paths and output conventions to ComicContours,
- adding partial and device-aware checkpoint loading,
- managing custom CUDA-extension and GPU-memory pressure,
- adding mixed precision, checkpointing, TF32, allocator, and cache-cleanup experiments, and
- integrating inversion and generation outputs with the application’s image workflow.

A July 2026 preservation capture, made after the host was upgraded from Ubuntu 22.04 LTS to 24.04 LTS, recorded the surviving Python environment:

- Python 3.11.9
- PyTorch 2.2.2
- torchvision 0.17.2
- CUDA 12.1 runtime wheels installed through Python packages
- NumPy 1.26.4
- OpenCV 4.9.0.80
- Pillow 10.3.0
- dlib 19.24.4

Those versions document the current surviving environment, not necessarily the exact package set used during the May 2024 demonstration. After the operating-system upgrade, `nvidia-smi` and `nvcc` were not available from the shell even though the upgrade logs record installation of the NVIDIA 535 driver. Reproduction should therefore use a preserved/containerized environment rather than treating the upgraded host as the original runtime.
