## Problem and Constraints

The application began with two different ways of representing a face:

1. **Facial geometry** represented by 68 two-dimensional landmark points and statistical measurements of eyes, eyebrows, nose, lips, and jaw.
2. **StyleCariGAN inputs** represented by learned latent/style values inside a pretrained generative model.

Those representations were not directly compatible. A list of landmark coordinates cannot simply be passed into a StyleGAN-family generator. The integration required a translation layer that learned how geometric differences should influence the representation consumed by the generator.

The work was constrained by a single academic semester, a limited training dataset, large model checkpoints, GPU memory limits, and a research repository tied to much older versions of PyTorch, torchvision, CUDA, Pillow, and custom CUDA extensions. The project also needed to coexist with the team’s desktop UI, account system, image-history workflow, deterministic OpenCV augmentation path, and statistical-analysis code.

The goal was therefore broader than “run a GAN.” It was to create a defensible software boundary between the application’s facial-feature data and an external research generator while keeping the rest of the system testable and understandable.
