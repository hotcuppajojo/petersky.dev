## Landmarking Pipeline

The landmarking subsystem used dlib’s 68-point facial predictor and OpenCV image handling to turn a portrait into structured geometry.

For each detected face, the pipeline:

1. Validated the file path and supported image format.
2. Converted the image to grayscale for face detection.
3. Detected one or more faces and evaluated all 68 landmark points.
4. Grouped points into named facial regions such as eyes, eyebrows, nose, lips, and jaw.
5. Encoded every point as `[image_id, feature_id, landmark_index, x, y]`.
6. Drew an annotated landmark preview.
7. Saved the combined data as both NumPy and human-readable CSV files.
8. Wrote a standard `.pts` file containing the coordinate sequence required by the ML dataset loader.
9. Verified that CSV serialization matched the in-memory NumPy data.

I updated this code throughout the semester and added the `.pts` output specifically to create a clean contract between the computer-vision subsystem and the landmark-to-style training pipeline. The final implementation also processed image batches with a multiprocessing pool and included logging and error handling for missing files, unsupported formats, unreadable images, no-face cases, and invalid feature identifiers.

The important design outcome was that facial geometry stopped being an implementation detail inside the augmentation code. It became a reusable artifact that could be inspected, tested, paired with images, and consumed by a separate model-development workflow.
