import { expect, test } from "@playwright/test";

const comicContoursSectionIds = [
  "overview",
  "problem-context",
  "my-role",
  "architecture",
  "landmarking",
  "landmark-style",
  "modernization",
  "testing",
  "website",
  "results",
  "challenges",
  "decisions",
  "ethics",
  "timeline",
  "lessons",
];

test("project listing contains ComicContours once", async ({ page }) => {
  await page.goto("/projects");

  await expect(page.getByRole("heading", { name: "Projects", exact: true })).toBeVisible();
  await expect(page.getByRole("heading", { name: "ComicContours", exact: true })).toHaveCount(1);
});

test("ComicContours renders all public sections in manifest order", async ({ page }) => {
  await page.goto("/projects/comiccontours");

  await expect(page.getByRole("heading", { name: "ComicContours", exact: true })).toBeVisible();
  await expect(page.locator(".project-section")).toHaveCount(15);

  const renderedIds = await page.locator(".project-section").evaluateAll((sections) =>
    sections.map((section) => section.id),
  );
  expect(renderedIds).toEqual(comicContoursSectionIds);

  await expect(page.locator("#overview > .markdown-content > h2")).toHaveCount(1);
  await expect(page.locator("#overview > .markdown-content > h2")).toHaveText("Overview");
  const toc = page.getByRole("navigation", { name: "Case study sections" });
  await expect(toc).toBeVisible();
  expect(await toc.evaluate((element) => getComputedStyle(element).position)).toBe("sticky");

  const metadata = page.getByLabel("Project metadata", { exact: true });
  await expect(metadata).toContainText("Completed");
  await expect(metadata).toContainText("Research Prototype");
  await expect(metadata).toContainText("Spring 2024");

  for (const heading of [
    "Outcomes",
    "Organization",
    "Team",
    "Attribution",
    "Built",
    "Integrated",
    "Modified",
    "Pre-existing",
    "Evidence",
    "Resources",
  ]) {
    await expect(page.getByRole("heading", { name: heading, exact: true })).toBeVisible();
  }
});

test("direct section anchors load through the CSR route", async ({ page }) => {
  await page.goto("/projects/comiccontours#landmark-style");

  await expect(page.locator("#landmark-style")).toBeVisible();
  await expect(page.locator("#landmark-style h2").first()).toHaveText(
    "Landmark-to-Style Integration",
  );
});

test("project navigation remains usable on a mobile viewport", async ({ page }) => {
  await page.setViewportSize({ width: 390, height: 844 });
  await page.goto("/projects/comiccontours");

  const toc = page.getByRole("navigation", { name: "Case study sections" });
  const firstSection = page.locator("#overview");
  await expect(toc).toBeVisible();
  await expect(firstSection).toBeVisible();

  const [tocBox, sectionBox] = await Promise.all([toc.boundingBox(), firstSection.boundingBox()]);
  expect(tocBox).not.toBeNull();
  expect(sectionBox).not.toBeNull();
  expect(tocBox!.y).toBeLessThan(sectionBox!.y);
});

test("unknown routes render the application-level Not Found view", async ({ page }) => {
  await page.goto("/this-route-does-not-exist");

  await expect(page.getByRole("heading", { name: "Not Found", exact: true })).toBeVisible();
});

test("unknown project slugs render Not Found", async ({ page }) => {
  await page.goto("/projects/not-a-real-project");

  await expect(page.getByRole("heading", { name: "Not Found", exact: true })).toBeVisible();
});
