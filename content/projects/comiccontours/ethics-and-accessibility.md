## Ethics and Accessibility

ComicContours processed identifiable facial images, so consent, storage, and representation were core design concerns.

The application required users to acknowledge consent before submitting an image. Account passwords were hashed, and the team discussed privacy, transparency, output quality, and the risk of using images without the subject’s permission. For a production system, the safer design would also minimize retention, define automatic deletion, encrypt stored images, separate identity from training data, and document whether any image is used for model improvement.

The original project explored demographic group averages as a way to avoid a single “average face” driving every exaggeration. That intention does not remove the risk: using race or sex categories to control facial transformations can reinforce stereotypes, encode mislabeled demographic assumptions, and create disparate behavior. A modern continuation should prefer person-specific geometry, evaluate performance across diverse consented datasets, avoid inferring sensitive attributes when they are not necessary, and involve human review in the definition of acceptable outputs.

The project website and desktop UI also considered accessibility through high contrast, descriptive labels, keyboard navigation, responsive content, and WCAG-oriented design. Accessibility claims should be tied to concrete testing rather than treated as complete merely because guidelines were considered.
