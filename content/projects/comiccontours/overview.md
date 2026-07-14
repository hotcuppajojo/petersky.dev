## Overview

ComicContours was a Spring 2024 senior design project at the University of Nevada, Reno. The team built a desktop application that accepted a portrait, detected facial landmarks, analyzed and exaggerated facial features, and produced a caricature that the user could view, save, or download. The working application was demonstrated at **UNR Innovation Day on May 3, 2024**.

My central technical contribution was the bridge between **facial geometry** and **generative image synthesis**. I updated the 68-point landmarking pipeline, created a reusable `.pts` representation for training, designed and trained neural mapping experiments that transformed 136 landmark coordinates into style representations, and developed the handoff into the existing StyleCariGAN generation flow. I also modernized the legacy research code for the Linux/CUDA/PyTorch environment available to us, authored the complete automated test suite, and built and deployed the project website.

The semester produced two related technical tracks:

1. A reliable application path that integrated StyleCariGAN and was demonstrated publicly at Innovation Day.
2. An experimental landmark-conditioned research path that learned style representations from facial geometry and successfully reached the generator during development.

Those tracks should not be collapsed into a claim that our team invented StyleCariGAN. StyleCariGAN was an existing SIGGRAPH 2021 project by Wonjong Jang, Gwangjin Ju, Yucheol Jung, Jiaolong Yang, Xin Tong, and Seungyong Lee. My work focused on modernizing and integrating that research implementation, then building a new geometry-conditioned translation layer around it.
