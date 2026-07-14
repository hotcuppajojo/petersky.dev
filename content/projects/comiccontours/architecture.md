## System Architecture

ComicContours contained two connected processing paths.

### Application path

```text
User
  │
  ├── account, consent, upload or webcam capture
  │
  ▼
Desktop application
  │
  ├── dlib 68-point landmark detection
  ├── statistical feature analysis
  ├── OpenCV feature resizing, masks, blending, and overlays
  └── SQLite-backed image/account workflow
  │
  ▼
Generated and stored caricature
```

### Landmark-conditioned GAN path

```text
Portrait image
  │
  ▼
68 facial landmarks
  │
  ├── annotated preview
  ├── NumPy / CSV feature rows
  └── standard .pts geometry file
  │
  ▼
136-value coordinate tensor
  │
  ▼
LandmarksToStyles mapping network
  │
  ▼
Learned style representation
  │
  ▼
StyleCariGAN generation pipeline
  │
  ▼
Caricature output
```

The separation was deliberate. The landmarking module owned geometric extraction and serialization. The `landmarks_to_style` package owned data pairing, learning, validation, checkpointing, and vector generation. The StyleCariGAN fork remained the image generator. This made it possible to iterate on the learned representation without rewriting the desktop application or claiming ownership of the upstream GAN.

Machine-readable Mermaid versions of these diagrams are included in the `diagrams/` directory so they can later be rendered to SVG for the public site.
