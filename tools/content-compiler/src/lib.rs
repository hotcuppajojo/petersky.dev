use std::{
    collections::{BTreeMap, BTreeSet, HashSet},
    error::Error,
    fmt::{self, Write as _},
    fs,
    path::{Component, Path, PathBuf},
};

use pulldown_cmark::{html, Event, Options, Parser, Tag};
use serde::Deserialize;

const SUPPORTED_SCHEMA_VERSION: &str = "1.0";

#[derive(Debug)]
pub struct CompileError {
    message: String,
}

impl CompileError {
    fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }

    fn path(path: &Path, message: impl fmt::Display) -> Self {
        Self::new(format!("{}: {message}", path.display()))
    }

    fn section(project_id: &str, section_id: &str, message: impl fmt::Display) -> Self {
        Self::new(format!(
            "project {project_id:?}, section {section_id:?}: {message}"
        ))
    }
}

impl fmt::Display for CompileError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.message)
    }
}

impl Error for CompileError {}

type Result<T> = std::result::Result<T, CompileError>;

#[derive(Debug)]
pub struct CompilationReport {
    pub inputs: Vec<PathBuf>,
    pub warnings: Vec<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ProjectSourceV1 {
    schema_version: String,
    id: String,
    slug: String,
    title: String,
    subtitle: String,
    project_type: ProjectTypeSource,
    status: ProjectStatusSource,
    maturity: ProjectMaturitySource,
    featured: bool,
    visibility: VisibilitySource,
    summary: String,
    role: String,
    timeline: TimelineSourceV1,
    organization: Option<OrganizationSourceV1>,
    team: Option<TeamSourceV1>,
    problem: String,
    contribution: String,
    outcomes: Vec<String>,
    ownership: OwnershipSourceV1,
    attribution: AttributionSourceV1,
    technologies: Vec<String>,
    skills: Vec<String>,
    research: Vec<String>,
    metrics: Option<BTreeMap<String, MetricValueSource>>,
    links: Vec<LinkSourceV1>,
    sections_manifest: String,
    tags: Vec<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct TimelineSourceV1 {
    start: String,
    end: NullableString,
    display: String,
}

#[derive(Debug, Deserialize)]
#[serde(transparent)]
struct NullableString(Option<String>);

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct OrganizationSourceV1 {
    name: Option<String>,
    department: Option<String>,
    program: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct TeamSourceV1 {
    #[serde(rename = "type")]
    team_type: String,
    name: String,
    members: Vec<TeamMemberSourceV1>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct TeamMemberSourceV1 {
    id: String,
    name: String,
    role: String,
    contribution_summary: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct OwnershipSourceV1 {
    built: Vec<String>,
    integrated: Vec<String>,
    modified: Vec<String>,
    pre_existing: Vec<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct AttributionSourceV1 {
    based_on: String,
    authors: Vec<String>,
    contribution_boundary: String,
    license_note: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct LinkSourceV1 {
    label: String,
    url: String,
}

#[derive(Debug, Deserialize)]
#[serde(untagged)]
enum MetricValueSource {
    Boolean(bool),
    Integer(i64),
    Unsigned(u64),
    Float(f64),
    Text(String),
}

#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(rename_all = "snake_case")]
enum ProjectTypeSource {
    ResearchSoftware,
    EngineeringSoftware,
    MachineLearning,
    OpenSource,
    Academic,
    Personal,
}

#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(rename_all = "snake_case")]
enum ProjectStatusSource {
    Active,
    Completed,
    Archived,
}

#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(rename_all = "snake_case")]
enum ProjectMaturitySource {
    Concept,
    Prototype,
    ResearchPrototype,
    Production,
    Maintained,
    Archived,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq)]
#[serde(rename_all = "snake_case")]
enum VisibilitySource {
    Public,
    Draft,
    Private,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct SectionsManifestV1 {
    schema_version: String,
    project_id: String,
    sections: Vec<SectionSourceV1>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct SectionSourceV1 {
    id: String,
    title: String,
    file: String,
    visibility: VisibilitySource,
    order: u64,
    featured: bool,
    summary: String,
}

#[derive(Debug)]
struct CompiledProject {
    source: ProjectSourceV1,
    sections: Vec<CompiledSection>,
}

#[derive(Debug)]
struct CompiledSection {
    source: SectionSourceV1,
    html_relative_path: String,
}

pub fn compile_projects(
    projects_root: impl AsRef<Path>,
    schemas_root: impl AsRef<Path>,
    out_dir: impl AsRef<Path>,
) -> std::result::Result<CompilationReport, CompileError> {
    let projects_root = projects_root.as_ref();
    let schemas_root = schemas_root.as_ref();
    let out_dir = out_dir.as_ref();

    let mut inputs = BTreeSet::new();
    let warnings = Vec::new();
    validate_schema_sources(schemas_root, &mut inputs)?;

    inputs.insert(projects_root.to_path_buf());
    let project_dirs = discover_project_dirs(projects_root)?;
    let html_root = out_dir.join("project-html");
    if html_root.exists() {
        fs::remove_dir_all(&html_root).map_err(|error| CompileError::path(&html_root, error))?;
    }
    fs::create_dir_all(&html_root).map_err(|error| CompileError::path(&html_root, error))?;

    let mut compiled_projects = Vec::new();
    let mut project_ids = HashSet::new();
    let mut project_slugs = HashSet::new();

    for project_dir in project_dirs {
        inputs.insert(project_dir.clone());
        let project_yaml_path = project_dir.join("project.yaml");
        ensure_regular_confined_file(&project_dir, &project_yaml_path)?;
        inputs.insert(project_yaml_path.clone());
        let project: ProjectSourceV1 = read_yaml(&project_yaml_path)?;
        validate_project(&project, &project_dir, &project_yaml_path)?;

        if !project_ids.insert(project.id.clone()) {
            return Err(CompileError::path(
                &project_yaml_path,
                format!("duplicate project id {:?}", project.id),
            ));
        }
        if !project_slugs.insert(project.slug.clone()) {
            return Err(CompileError::path(
                &project_yaml_path,
                format!("duplicate project slug {:?}", project.slug),
            ));
        }

        let manifest_path = safe_child_path(
            &project_dir,
            &project.sections_manifest,
            "sections manifest",
            Some("yaml"),
        )?;
        ensure_regular_confined_file(&project_dir, &manifest_path)?;
        inputs.insert(manifest_path.clone());
        let mut manifest: SectionsManifestV1 = read_yaml(&manifest_path)?;
        validate_manifest(&project, &manifest, &project_dir, &manifest_path)?;
        manifest.sections.sort_by_key(|section| section.order);

        reject_unmanifested_markdown(&project_dir, &manifest)?;

        let mut sections = Vec::new();
        if project.visibility == VisibilitySource::Public {
            for section in manifest.sections {
                if section.visibility != VisibilitySource::Public {
                    continue;
                }

                let markdown_path =
                    safe_child_path(&project_dir, &section.file, "section Markdown", Some("md"))?;
                ensure_regular_confined_file(&project_dir, &markdown_path)
                    .map_err(|error| CompileError::section(&project.id, &section.id, error))?;
                inputs.insert(markdown_path.clone());
                let markdown = fs::read_to_string(&markdown_path).map_err(|error| {
                    CompileError::section(
                        &project.id,
                        &section.id,
                        format!("failed to read {}: {error}", markdown_path.display()),
                    )
                })?;
                validate_markdown_heading(&project.id, &section, &markdown, &markdown_path)?;
                let html = compile_markdown(&project.id, &section.id, &markdown)?;
                let project_html_dir = html_root.join(&project.id);
                fs::create_dir_all(&project_html_dir)
                    .map_err(|error| CompileError::path(&project_html_dir, error))?;
                let html_path = project_html_dir.join(format!("{}.html", section.id));
                fs::write(&html_path, html)
                    .map_err(|error| CompileError::path(&html_path, error))?;
                sections.push(CompiledSection {
                    html_relative_path: format!("/project-html/{}/{}.html", project.id, section.id),
                    source: section,
                });
            }

            if sections.is_empty() {
                return Err(CompileError::path(
                    &manifest_path,
                    "a public project must contain at least one public section",
                ));
            }

            compiled_projects.push(CompiledProject {
                source: project,
                sections,
            });
        }
    }

    let generated = generate_rust(&compiled_projects)?;
    let generated_path = out_dir.join("published_projects.rs");
    fs::write(&generated_path, generated)
        .map_err(|error| CompileError::path(&generated_path, error))?;

    Ok(CompilationReport {
        inputs: inputs.into_iter().collect(),
        warnings,
    })
}

fn validate_schema_sources(schemas_root: &Path, inputs: &mut BTreeSet<PathBuf>) -> Result<()> {
    for (filename, expected_id) in [
        (
            "project.schema.yaml",
            "https://petersky.dev/schemas/v1/project.schema.yaml",
        ),
        (
            "sections.schema.yaml",
            "https://petersky.dev/schemas/v1/sections.schema.yaml",
        ),
    ] {
        let path = schemas_root.join(filename);
        ensure_regular_confined_file(schemas_root, &path)?;
        let source = fs::read_to_string(&path).map_err(|error| {
            CompileError::path(&path, format!("failed to read public schema: {error}"))
        })?;
        let schema: serde_yaml::Value = serde_yaml::from_str(&source)
            .map_err(|error| CompileError::path(&path, format!("invalid schema YAML: {error}")))?;
        let draft = schema
            .get("$schema")
            .and_then(serde_yaml::Value::as_str)
            .unwrap_or_default();
        if draft != "https://json-schema.org/draft/2020-12/schema" {
            return Err(CompileError::path(
                &path,
                "public schemas must declare JSON Schema draft 2020-12",
            ));
        }
        if schema.get("$id").and_then(serde_yaml::Value::as_str) != Some(expected_id) {
            return Err(CompileError::path(
                &path,
                format!("public schema must declare $id {expected_id:?}"),
            ));
        }
        if schema
            .get("additionalProperties")
            .and_then(serde_yaml::Value::as_bool)
            != Some(false)
        {
            return Err(CompileError::path(
                &path,
                "public schema must reject unknown top-level fields",
            ));
        }
        if schema
            .get("properties")
            .and_then(|properties| properties.get("schema_version"))
            .and_then(|version| version.get("const"))
            .and_then(serde_yaml::Value::as_str)
            != Some(SUPPORTED_SCHEMA_VERSION)
        {
            return Err(CompileError::path(
                &path,
                format!("public schema must pin schema_version to {SUPPORTED_SCHEMA_VERSION:?}"),
            ));
        }
        inputs.insert(path);
    }
    Ok(())
}

fn discover_project_dirs(projects_root: &Path) -> Result<Vec<PathBuf>> {
    let entries =
        fs::read_dir(projects_root).map_err(|error| CompileError::path(projects_root, error))?;
    let mut dirs = Vec::new();
    for entry in entries {
        let entry = entry.map_err(|error| CompileError::path(projects_root, error))?;
        let path = entry.path();
        let metadata =
            fs::symlink_metadata(&path).map_err(|error| CompileError::path(&path, error))?;
        if metadata.file_type().is_symlink() {
            return Err(CompileError::path(
                &path,
                "symlinked project directories are not allowed",
            ));
        }
        if metadata.is_dir() {
            dirs.push(path);
        }
    }
    dirs.sort_by(|left, right| left.file_name().cmp(&right.file_name()));
    Ok(dirs)
}

fn read_yaml<T>(path: &Path) -> Result<T>
where
    T: for<'de> Deserialize<'de>,
{
    let source = fs::read_to_string(path)
        .map_err(|error| CompileError::path(path, format!("failed to read YAML: {error}")))?;
    serde_yaml::from_str(&source)
        .map_err(|error| CompileError::path(path, format!("invalid v1 content: {error}")))
}

fn validate_project(project: &ProjectSourceV1, project_dir: &Path, path: &Path) -> Result<()> {
    validate_version(&project.schema_version, path)?;
    validate_identifier(&project.id, "project id", path)?;
    validate_identifier(&project.slug, "project slug", path)?;

    let directory_name = project_dir
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or_else(|| CompileError::path(project_dir, "project directory is not valid UTF-8"))?;
    if directory_name != project.id || project.id != project.slug {
        return Err(CompileError::path(
            path,
            format!(
                "directory name {directory_name:?}, project id {:?}, and slug {:?} must agree",
                project.id, project.slug
            ),
        ));
    }

    require_min_length(&project.title, 1, "title", path)?;
    require_min_length(&project.summary, 20, "summary", path)?;
    require_min_length(&project.role, 5, "role", path)?;
    require_nonempty(&project.subtitle, "subtitle", path)?;
    require_nonempty(&project.problem, "problem", path)?;
    require_nonempty(&project.contribution, "contribution", path)?;
    require_nonempty(&project.timeline.start, "timeline.start", path)?;
    require_nonempty(&project.timeline.display, "timeline.display", path)?;
    if let Some(end) = project.timeline.end.0.as_deref() {
        require_nonempty(end, "timeline.end", path)?;
    }
    if project.outcomes.is_empty() {
        return Err(CompileError::path(
            path,
            "outcomes must contain at least one item",
        ));
    }
    validate_unique_strings(&project.outcomes, "outcomes", path)?;
    validate_unique_strings(&project.ownership.built, "ownership.built", path)?;
    validate_unique_strings(&project.ownership.integrated, "ownership.integrated", path)?;
    validate_unique_strings(&project.ownership.modified, "ownership.modified", path)?;
    validate_unique_strings(
        &project.ownership.pre_existing,
        "ownership.pre_existing",
        path,
    )?;
    validate_unique_strings(&project.attribution.authors, "attribution.authors", path)?;
    validate_unique_strings(&project.technologies, "technologies", path)?;
    validate_unique_strings(&project.skills, "skills", path)?;
    validate_unique_strings(&project.research, "research", path)?;
    validate_unique_strings(&project.tags, "tags", path)?;

    if let Some(metrics) = &project.metrics {
        for (key, value) in metrics {
            require_nonempty(key, "metric key", path)?;
            if matches!(value, MetricValueSource::Float(value) if !value.is_finite()) {
                return Err(CompileError::path(
                    path,
                    format!("metric {key:?} must be a finite number"),
                ));
            }
        }
    }

    require_nonempty(&project.attribution.based_on, "attribution.based_on", path)?;
    require_nonempty(
        &project.attribution.contribution_boundary,
        "attribution.contribution_boundary",
        path,
    )?;
    require_nonempty(
        &project.attribution.license_note,
        "attribution.license_note",
        path,
    )?;

    if let Some(organization) = &project.organization {
        if organization.name.is_none()
            && organization.department.is_none()
            && organization.program.is_none()
        {
            return Err(CompileError::path(
                path,
                "organization must contain at least one field",
            ));
        }
        for (field, value) in [
            ("organization.name", organization.name.as_deref()),
            (
                "organization.department",
                organization.department.as_deref(),
            ),
            ("organization.program", organization.program.as_deref()),
        ] {
            if value.is_some_and(|value| value.trim().is_empty()) {
                return Err(CompileError::path(path, format!("{field} cannot be empty")));
            }
        }
    }

    if let Some(team) = &project.team {
        require_nonempty(&team.team_type, "team.type", path)?;
        require_nonempty(&team.name, "team.name", path)?;
        if team.members.is_empty() {
            return Err(CompileError::path(
                path,
                "team.members must contain at least one member",
            ));
        }
        let mut member_ids = HashSet::new();
        for member in &team.members {
            validate_identifier(&member.id, "team member id", path)?;
            if !member_ids.insert(member.id.as_str()) {
                return Err(CompileError::path(
                    path,
                    format!("duplicate team member id {:?}", member.id),
                ));
            }
            require_nonempty(&member.name, "team member name", path)?;
            require_nonempty(&member.role, "team member role", path)?;
            require_nonempty(
                &member.contribution_summary,
                "team member contribution_summary",
                path,
            )?;
        }
    }

    for link in &project.links {
        require_nonempty(&link.label, "link label", path)?;
        validate_http_url(&link.url).map_err(|error| {
            CompileError::path(
                path,
                format!("invalid project link {:?}: {error}", link.url),
            )
        })?;
    }

    safe_basename(
        &project.sections_manifest,
        "sections_manifest",
        Some("yaml"),
    )
    .map_err(|error| CompileError::path(path, error))?;
    Ok(())
}

fn validate_manifest(
    project: &ProjectSourceV1,
    manifest: &SectionsManifestV1,
    project_dir: &Path,
    path: &Path,
) -> Result<()> {
    validate_version(&manifest.schema_version, path)?;
    if manifest.project_id != project.id {
        return Err(CompileError::path(
            path,
            format!(
                "manifest project_id {:?} does not match project id {:?}",
                manifest.project_id, project.id
            ),
        ));
    }
    if manifest.sections.is_empty() {
        return Err(CompileError::path(
            path,
            "sections must contain at least one entry",
        ));
    }

    let mut ids = HashSet::new();
    let mut files = HashSet::new();
    let mut orders = HashSet::new();
    for section in &manifest.sections {
        validate_identifier(&section.id, "section id", path)?;
        require_nonempty(&section.title, "section title", path)?;
        require_nonempty(&section.summary, "section summary", path)?;
        safe_basename(&section.file, "section file", Some("md"))
            .map_err(|error| CompileError::path(path, error))?;
        if !ids.insert(section.id.as_str()) {
            return Err(CompileError::path(
                path,
                format!("duplicate section id {:?}", section.id),
            ));
        }
        if !files.insert(section.file.as_str()) {
            return Err(CompileError::path(
                path,
                format!("duplicate section file {:?}", section.file),
            ));
        }
        if !orders.insert(section.order) {
            return Err(CompileError::path(
                path,
                format!("duplicate section order {}", section.order),
            ));
        }

        let candidate = project_dir.join(&section.file);
        ensure_regular_confined_file(project_dir, &candidate)
            .map_err(|error| CompileError::section(&project.id, &section.id, error))?;
    }
    Ok(())
}

fn validate_version(version: &str, path: &Path) -> Result<()> {
    if version != SUPPORTED_SCHEMA_VERSION {
        return Err(CompileError::path(
            path,
            format!(
                "unsupported schema_version {version:?}; supported versions: {SUPPORTED_SCHEMA_VERSION:?}"
            ),
        ));
    }
    Ok(())
}

fn validate_identifier(value: &str, field: &str, path: &Path) -> Result<()> {
    let valid = !value.is_empty()
        && value
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
        && value
            .as_bytes()
            .first()
            .is_some_and(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit());
    if !valid {
        return Err(CompileError::path(
            path,
            format!("{field} {value:?} must match ^[a-z0-9][a-z0-9-]*$"),
        ));
    }
    Ok(())
}

fn require_min_length(value: &str, minimum: usize, field: &str, path: &Path) -> Result<()> {
    if value.trim().chars().count() < minimum {
        return Err(CompileError::path(
            path,
            format!("{field} must contain at least {minimum} characters"),
        ));
    }
    Ok(())
}

fn require_nonempty(value: &str, field: &str, path: &Path) -> Result<()> {
    if value.trim().is_empty() {
        return Err(CompileError::path(path, format!("{field} cannot be empty")));
    }
    Ok(())
}

fn validate_unique_strings(values: &[String], field: &str, path: &Path) -> Result<()> {
    let mut unique = HashSet::new();
    for value in values {
        if value.trim().is_empty() {
            return Err(CompileError::path(
                path,
                format!("{field} cannot contain an empty value"),
            ));
        }
        if !unique.insert(value.as_str()) {
            return Err(CompileError::path(
                path,
                format!("{field} contains duplicate value {value:?}"),
            ));
        }
    }
    Ok(())
}

fn validate_http_url(value: &str) -> Result<()> {
    let parsed = url::Url::parse(value)
        .map_err(|error| CompileError::new(format!("must be an absolute HTTP(S) URL: {error}")))?;
    if !matches!(parsed.scheme(), "http" | "https") || parsed.host_str().is_none() {
        return Err(CompileError::new(
            "only absolute http:// and https:// URLs with a host are allowed",
        ));
    }
    Ok(())
}

fn validate_markdown_link(value: &str) -> Result<()> {
    if let Some(fragment) = value.strip_prefix('#') {
        if !fragment.is_empty()
            && fragment.bytes().all(|byte| {
                byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b':' | b'.')
            })
        {
            return Ok(());
        }
        return Err(CompileError::new(
            "fragment links must contain a safe, non-empty anchor",
        ));
    }

    validate_http_url(value)
}

fn safe_basename(value: &str, field: &str, expected_extension: Option<&str>) -> Result<()> {
    let path = Path::new(value);
    let mut components = path.components();
    let one_normal_component =
        matches!(components.next(), Some(Component::Normal(_))) && components.next().is_none();
    if !one_normal_component {
        return Err(CompileError::new(format!(
            "{field} {value:?} must be a same-directory basename"
        )));
    }
    if let Some(extension) = expected_extension {
        if path.extension().and_then(|value| value.to_str()) != Some(extension) {
            return Err(CompileError::new(format!(
                "{field} {value:?} must end in .{extension}"
            )));
        }
    }
    Ok(())
}

fn safe_child_path(
    parent: &Path,
    value: &str,
    field: &str,
    expected_extension: Option<&str>,
) -> Result<PathBuf> {
    safe_basename(value, field, expected_extension)
        .map_err(|error| CompileError::path(parent, error))?;
    Ok(parent.join(value))
}

fn ensure_regular_confined_file(project_dir: &Path, path: &Path) -> Result<()> {
    let metadata = fs::symlink_metadata(path).map_err(|error| {
        if error.kind() == std::io::ErrorKind::NotFound {
            CompileError::path(path, "referenced content file does not exist")
        } else {
            CompileError::path(path, error)
        }
    })?;
    if metadata.file_type().is_symlink() {
        return Err(CompileError::path(
            path,
            "symlinked content files are not allowed",
        ));
    }
    if !metadata.is_file() {
        return Err(CompileError::path(
            path,
            "content path is not a regular file",
        ));
    }
    let canonical_project =
        fs::canonicalize(project_dir).map_err(|error| CompileError::path(project_dir, error))?;
    let canonical_path = fs::canonicalize(path).map_err(|error| CompileError::path(path, error))?;
    if !canonical_path.starts_with(&canonical_project) {
        return Err(CompileError::path(
            path,
            "content path escapes its project directory",
        ));
    }
    Ok(())
}

fn reject_unmanifested_markdown(project_dir: &Path, manifest: &SectionsManifestV1) -> Result<()> {
    let manifested = manifest
        .sections
        .iter()
        .map(|section| project_dir.join(&section.file))
        .collect::<HashSet<_>>();
    let mut directories = vec![project_dir.to_path_buf()];
    while let Some(directory) = directories.pop() {
        let entries =
            fs::read_dir(&directory).map_err(|error| CompileError::path(&directory, error))?;
        let mut paths = entries
            .map(|entry| {
                entry
                    .map(|entry| entry.path())
                    .map_err(|error| CompileError::path(&directory, error))
            })
            .collect::<Result<Vec<_>>>()?;
        paths.sort();

        for path in paths.into_iter().rev() {
            let metadata =
                fs::symlink_metadata(&path).map_err(|error| CompileError::path(&path, error))?;
            if metadata.file_type().is_symlink() {
                return Err(CompileError::path(
                    &path,
                    "symlinks are not allowed in project content directories",
                ));
            }
            if metadata.is_dir() {
                directories.push(path);
                continue;
            }
            if path.extension().and_then(|value| value.to_str()) == Some("md")
                && !manifested.contains(&path)
            {
                return Err(CompileError::path(
                    &path,
                    "unmanifested Markdown is not permitted in a public project directory",
                ));
            }
        }
    }
    Ok(())
}

fn validate_markdown_heading(
    project_id: &str,
    section: &SectionSourceV1,
    markdown: &str,
    path: &Path,
) -> Result<()> {
    let first_line = markdown
        .lines()
        .map(str::trim)
        .find(|line| !line.is_empty())
        .ok_or_else(|| {
            CompileError::section(
                project_id,
                &section.id,
                format!("Markdown is empty: {}", path.display()),
            )
        })?;
    let Some(heading) = first_line.strip_prefix("## ") else {
        return Err(CompileError::section(
            project_id,
            &section.id,
            format!(
                "Markdown must begin with an H2 heading owned by the document: {}",
                path.display()
            ),
        ));
    };
    let heading = heading.trim_end_matches('#').trim();
    if heading != section.title {
        return Err(CompileError::section(
            project_id,
            &section.id,
            format!(
                "Markdown H2 {heading:?} does not match manifest title {:?}: {}",
                section.title,
                path.display()
            ),
        ));
    }
    Ok(())
}

fn compile_markdown(project_id: &str, section_id: &str, markdown: &str) -> Result<String> {
    let mut options = Options::empty();
    options.insert(Options::ENABLE_TABLES);
    options.insert(Options::ENABLE_STRIKETHROUGH);
    let events = Parser::new_ext(markdown, options).collect::<Vec<_>>();
    for event in &events {
        match event {
            Event::Html(_) | Event::InlineHtml(_) => {
                return Err(CompileError::section(
                    project_id,
                    section_id,
                    "raw HTML is not allowed in public Markdown",
                ));
            }
            Event::Start(Tag::Image { .. }) => {
                return Err(CompileError::section(
                    project_id,
                    section_id,
                    "Markdown images are deferred until the v1.1 asset manifest",
                ));
            }
            Event::Start(Tag::Link { dest_url, .. }) => {
                validate_markdown_link(dest_url).map_err(|error| {
                    CompileError::section(
                        project_id,
                        section_id,
                        format!("unsafe Markdown link {dest_url:?}: {error}"),
                    )
                })?;
            }
            _ => {}
        }
    }
    let mut rendered = String::new();
    html::push_html(&mut rendered, events.into_iter());
    Ok(rendered)
}

fn generate_rust(projects: &[CompiledProject]) -> Result<String> {
    let mut output = String::from(
        "// @generated by content-compiler. Do not edit.\n\n\
         pub static PROJECTS: &[PublishedProject] = &[\n",
    );
    for project in projects {
        emit_project(&mut output, project)?;
    }
    output.push_str("];\n");
    Ok(output)
}

fn emit_project(output: &mut String, project: &CompiledProject) -> Result<()> {
    let source = &project.source;
    writeln!(output, "    PublishedProject {{").map_err(format_error)?;
    emit_str_field(output, 2, "id", &source.id)?;
    emit_str_field(output, 2, "slug", &source.slug)?;
    emit_str_field(output, 2, "title", &source.title)?;
    emit_str_field(output, 2, "subtitle", &source.subtitle)?;
    writeln!(
        output,
        "        project_type: ProjectType::{},",
        source.project_type.rust_variant()
    )
    .map_err(format_error)?;
    writeln!(
        output,
        "        status: ProjectStatus::{},",
        source.status.rust_variant()
    )
    .map_err(format_error)?;
    writeln!(
        output,
        "        maturity: ProjectMaturity::{},",
        source.maturity.rust_variant()
    )
    .map_err(format_error)?;
    writeln!(output, "        featured: {},", source.featured).map_err(format_error)?;
    emit_str_field(output, 2, "summary", &source.summary)?;
    emit_str_field(output, 2, "role", &source.role)?;
    writeln!(output, "        timeline: PublishedTimeline {{").map_err(format_error)?;
    emit_str_field(output, 3, "start", &source.timeline.start)?;
    emit_option_str_field(output, 3, "end", source.timeline.end.0.as_deref())?;
    emit_str_field(output, 3, "display", &source.timeline.display)?;
    writeln!(output, "        }},").map_err(format_error)?;
    emit_organization(output, source.organization.as_ref())?;
    emit_team(output, source.team.as_ref())?;
    emit_str_field(output, 2, "problem", &source.problem)?;
    emit_str_field(output, 2, "contribution", &source.contribution)?;
    emit_str_slice_field(output, 2, "outcomes", &source.outcomes)?;
    writeln!(output, "        ownership: PublishedOwnership {{").map_err(format_error)?;
    emit_str_slice_field(output, 3, "built", &source.ownership.built)?;
    emit_str_slice_field(output, 3, "integrated", &source.ownership.integrated)?;
    emit_str_slice_field(output, 3, "modified", &source.ownership.modified)?;
    emit_str_slice_field(output, 3, "pre_existing", &source.ownership.pre_existing)?;
    writeln!(output, "        }},").map_err(format_error)?;
    writeln!(output, "        attribution: PublishedAttribution {{").map_err(format_error)?;
    emit_str_field(output, 3, "based_on", &source.attribution.based_on)?;
    emit_str_slice_field(output, 3, "authors", &source.attribution.authors)?;
    emit_str_field(
        output,
        3,
        "contribution_boundary",
        &source.attribution.contribution_boundary,
    )?;
    emit_str_field(output, 3, "license_note", &source.attribution.license_note)?;
    writeln!(output, "        }},").map_err(format_error)?;
    emit_str_slice_field(output, 2, "technologies", &source.technologies)?;
    emit_str_slice_field(output, 2, "skills", &source.skills)?;
    emit_str_slice_field(output, 2, "research", &source.research)?;
    emit_str_slice_field(output, 2, "tags", &source.tags)?;
    emit_metrics(output, source.metrics.as_ref())?;
    emit_links(output, &source.links)?;
    emit_sections(output, &project.sections)?;
    writeln!(output, "    }},").map_err(format_error)?;
    Ok(())
}

fn emit_organization(
    output: &mut String,
    organization: Option<&OrganizationSourceV1>,
) -> Result<()> {
    match organization {
        Some(organization) => {
            writeln!(
                output,
                "        organization: Some(PublishedOrganization {{"
            )
            .map_err(format_error)?;
            emit_option_str_field(output, 3, "name", organization.name.as_deref())?;
            emit_option_str_field(output, 3, "department", organization.department.as_deref())?;
            emit_option_str_field(output, 3, "program", organization.program.as_deref())?;
            writeln!(output, "        }}),").map_err(format_error)?;
        }
        None => writeln!(output, "        organization: None,").map_err(format_error)?,
    }
    Ok(())
}

fn emit_team(output: &mut String, team: Option<&TeamSourceV1>) -> Result<()> {
    match team {
        Some(team) => {
            writeln!(output, "        team: Some(PublishedTeam {{").map_err(format_error)?;
            emit_str_field(output, 3, "team_type", &team.team_type)?;
            emit_str_field(output, 3, "name", &team.name)?;
            writeln!(output, "            members: &[").map_err(format_error)?;
            for member in &team.members {
                writeln!(output, "                PublishedTeamMember {{").map_err(format_error)?;
                emit_str_field(output, 5, "id", &member.id)?;
                emit_str_field(output, 5, "name", &member.name)?;
                emit_str_field(output, 5, "role", &member.role)?;
                emit_str_field(
                    output,
                    5,
                    "contribution_summary",
                    &member.contribution_summary,
                )?;
                writeln!(output, "                }},").map_err(format_error)?;
            }
            writeln!(output, "            ],").map_err(format_error)?;
            writeln!(output, "        }}),").map_err(format_error)?;
        }
        None => writeln!(output, "        team: None,").map_err(format_error)?,
    }
    Ok(())
}

fn emit_metrics(
    output: &mut String,
    metrics: Option<&BTreeMap<String, MetricValueSource>>,
) -> Result<()> {
    writeln!(output, "        metrics: &[").map_err(format_error)?;
    if let Some(metrics) = metrics {
        for (key, value) in metrics {
            writeln!(output, "            PublishedMetric {{").map_err(format_error)?;
            emit_str_field(output, 4, "key", key)?;
            emit_str_field(output, 4, "label", &humanize_key(key))?;
            emit_str_field(output, 4, "value", &value.display())?;
            writeln!(output, "            }},").map_err(format_error)?;
        }
    }
    writeln!(output, "        ],").map_err(format_error)?;
    Ok(())
}

fn emit_links(output: &mut String, links: &[LinkSourceV1]) -> Result<()> {
    writeln!(output, "        links: &[").map_err(format_error)?;
    for link in links {
        writeln!(output, "            PublishedLink {{").map_err(format_error)?;
        emit_str_field(output, 4, "label", &link.label)?;
        emit_str_field(output, 4, "url", &link.url)?;
        writeln!(output, "            }},").map_err(format_error)?;
    }
    writeln!(output, "        ],").map_err(format_error)?;
    Ok(())
}

fn emit_sections(output: &mut String, sections: &[CompiledSection]) -> Result<()> {
    writeln!(output, "        sections: &[").map_err(format_error)?;
    for section in sections {
        writeln!(output, "            PublishedSection {{").map_err(format_error)?;
        emit_str_field(output, 4, "id", &section.source.id)?;
        emit_str_field(output, 4, "title", &section.source.title)?;
        emit_str_field(output, 4, "summary", &section.source.summary)?;
        writeln!(
            output,
            "                featured: {},",
            section.source.featured
        )
        .map_err(format_error)?;
        writeln!(
            output,
            "                html: include_str!(concat!(env!(\"OUT_DIR\"), {:?})),",
            section.html_relative_path
        )
        .map_err(format_error)?;
        writeln!(output, "            }},").map_err(format_error)?;
    }
    writeln!(output, "        ],").map_err(format_error)?;
    Ok(())
}

fn emit_str_field(output: &mut String, indent: usize, field: &str, value: &str) -> Result<()> {
    writeln!(output, "{}{}: {:?},", "    ".repeat(indent), field, value).map_err(format_error)
}

fn emit_option_str_field(
    output: &mut String,
    indent: usize,
    field: &str,
    value: Option<&str>,
) -> Result<()> {
    match value {
        Some(value) => writeln!(
            output,
            "{}{}: Some({:?}),",
            "    ".repeat(indent),
            field,
            value
        )
        .map_err(format_error),
        None => writeln!(output, "{}{}: None,", "    ".repeat(indent), field).map_err(format_error),
    }
}

fn emit_str_slice_field(
    output: &mut String,
    indent: usize,
    field: &str,
    values: &[String],
) -> Result<()> {
    writeln!(output, "{}{}: &[", "    ".repeat(indent), field).map_err(format_error)?;
    for value in values {
        writeln!(output, "{}{:?},", "    ".repeat(indent + 1), value).map_err(format_error)?;
    }
    writeln!(output, "{}],", "    ".repeat(indent)).map_err(format_error)?;
    Ok(())
}

fn format_error(error: fmt::Error) -> CompileError {
    CompileError::new(format!("failed to generate static Rust: {error}"))
}

fn humanize_key(key: &str) -> String {
    key.split('_')
        .filter(|part| !part.is_empty())
        .map(|part| {
            if let Some(acronym) = match part {
                "api" => Some("API"),
                "cuda" => Some("CUDA"),
                "gan" => Some("GAN"),
                "id" => Some("ID"),
                "ml" => Some("ML"),
                "ui" => Some("UI"),
                "xr" => Some("XR"),
                _ => None,
            } {
                return acronym.to_string();
            }
            let mut characters = part.chars();
            match characters.next() {
                Some(first) => first.to_uppercase().collect::<String>() + characters.as_str(),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

impl MetricValueSource {
    fn display(&self) -> String {
        match self {
            Self::Boolean(value) => value.to_string(),
            Self::Integer(value) => value.to_string(),
            Self::Unsigned(value) => value.to_string(),
            Self::Float(value) => value.to_string(),
            Self::Text(value) => value.clone(),
        }
    }
}

impl ProjectTypeSource {
    fn rust_variant(self) -> &'static str {
        match self {
            Self::ResearchSoftware => "ResearchSoftware",
            Self::EngineeringSoftware => "EngineeringSoftware",
            Self::MachineLearning => "MachineLearning",
            Self::OpenSource => "OpenSource",
            Self::Academic => "Academic",
            Self::Personal => "Personal",
        }
    }
}

impl ProjectStatusSource {
    fn rust_variant(self) -> &'static str {
        match self {
            Self::Active => "Active",
            Self::Completed => "Completed",
            Self::Archived => "Archived",
        }
    }
}

impl ProjectMaturitySource {
    fn rust_variant(self) -> &'static str {
        match self {
            Self::Concept => "Concept",
            Self::Prototype => "Prototype",
            Self::ResearchPrototype => "ResearchPrototype",
            Self::Production => "Production",
            Self::Maintained => "Maintained",
            Self::Archived => "Archived",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    static NEXT_FIXTURE: AtomicU64 = AtomicU64::new(0);
    const PRIVATE_SENTINEL: &str = "PRIVATE_SECTION_SENTINEL_9A3C";
    const DRAFT_SENTINEL: &str = "DRAFT_SECTION_SENTINEL_E81F";

    struct Fixture {
        root: PathBuf,
        projects: PathBuf,
        schemas: PathBuf,
        out: PathBuf,
        project_dir: PathBuf,
    }

    impl Fixture {
        fn new(project_yaml: &str, manifest_yaml: &str) -> Self {
            let sequence = NEXT_FIXTURE.fetch_add(1, Ordering::Relaxed);
            let root = std::env::temp_dir().join(format!(
                "content-compiler-test-{}-{sequence}",
                std::process::id()
            ));
            if root.exists() {
                fs::remove_dir_all(&root).expect("remove stale fixture");
            }
            let projects = root.join("projects");
            let schemas = root.join("schemas");
            let out = root.join("out");
            let project_dir = projects.join("sample-project");
            fs::create_dir_all(&project_dir).expect("create project fixture");
            fs::create_dir_all(&schemas).expect("create schema fixture");
            fs::create_dir_all(&out).expect("create output fixture");
            for (schema, id) in [
                (
                    "project.schema.yaml",
                    "https://petersky.dev/schemas/v1/project.schema.yaml",
                ),
                (
                    "sections.schema.yaml",
                    "https://petersky.dev/schemas/v1/sections.schema.yaml",
                ),
            ] {
                fs::write(
                    schemas.join(schema),
                    format!(
                        "$schema: https://json-schema.org/draft/2020-12/schema\n$id: {id}\ntype: object\nadditionalProperties: false\nproperties:\n  schema_version:\n    const: '1.0'\n"
                    ),
                )
                .expect("write schema fixture");
            }
            fs::write(project_dir.join("project.yaml"), project_yaml)
                .expect("write project fixture");
            fs::write(project_dir.join("sections.yaml"), manifest_yaml)
                .expect("write manifest fixture");
            fs::write(
                project_dir.join("public.md"),
                "## Public Section\n\nPublic body.\n",
            )
            .expect("write public section");
            fs::write(
                project_dir.join("private.md"),
                format!("## Private Section\n\n{PRIVATE_SENTINEL}\n"),
            )
            .expect("write private section");
            fs::write(
                project_dir.join("draft.md"),
                format!("## Draft Section\n\n{DRAFT_SENTINEL}\n"),
            )
            .expect("write draft section");
            Self {
                root,
                projects,
                schemas,
                out,
                project_dir,
            }
        }

        fn compile(&self) -> std::result::Result<CompilationReport, CompileError> {
            compile_projects(&self.projects, &self.schemas, &self.out)
        }
    }

    impl Drop for Fixture {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.root);
        }
    }

    fn valid_project_yaml(version: &str, trailing: &str) -> String {
        format!(
            r#"schema_version: "{version}"
id: sample-project
slug: sample-project
title: Sample Project
subtitle: A sample project used by compiler tests.
project_type: personal
status: completed
maturity: prototype
featured: true
visibility: public
summary: A sufficiently detailed public project summary for compiler validation.
role: Project owner and test author.
timeline:
  start: "2026-01"
  end: "2026-02"
  display: January–February 2026
problem: The compiler needs a valid fixture that exercises its public content contract.
contribution: Built a deterministic fixture and validation test around the content compiler.
outcomes:
  - Verified deterministic public content compilation.
ownership:
  built: [Compiler fixture]
  integrated: []
  modified: []
  pre_existing: []
attribution:
  based_on: Internal test requirements.
  authors: []
  contribution_boundary: The fixture claims only the behavior exercised by this test.
  license_note: No external artifacts are distributed.
technologies: [Rust]
skills: [Testing]
research: []
links: []
sections_manifest: sections.yaml
tags: [compiler-test]
{trailing}"#
        )
    }

    fn valid_manifest_yaml() -> &'static str {
        r#"schema_version: "1.0"
project_id: sample-project
sections:
  - id: public
    title: Public Section
    file: public.md
    visibility: public
    order: 10
    featured: true
    summary: The public test section.
  - id: private
    title: Private Section
    file: private.md
    visibility: private
    order: 20
    featured: false
    summary: The private test section.
  - id: draft
    title: Draft Section
    file: draft.md
    visibility: draft
    order: 30
    featured: false
    summary: The draft test section.
"#
    }

    fn schema_validation_error(schema_filename: &str, instance_yaml: &str) -> Option<String> {
        let schema_path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../content-schemas/v1")
            .join(schema_filename);
        let schema_source = fs::read_to_string(&schema_path).unwrap_or_else(|error| {
            panic!(
                "failed to read checked-in schema {}: {error}",
                schema_path.display()
            )
        });
        let schema: serde_json::Value =
            serde_yaml::from_str(&schema_source).unwrap_or_else(|error| {
                panic!(
                    "failed to parse checked-in schema {}: {error}",
                    schema_path.display()
                )
            });
        let instance: serde_json::Value = serde_yaml::from_str(instance_yaml)
            .unwrap_or_else(|error| panic!("failed to parse contract fixture YAML: {error}"));
        let validator = jsonschema::draft202012::options()
            .should_validate_formats(true)
            .build(&schema)
            .unwrap_or_else(|error| {
                panic!(
                    "failed to compile checked-in schema {}: {error}",
                    schema_path.display()
                )
            });
        let errors = validator
            .iter_errors(&instance)
            .map(|error| error.to_string())
            .collect::<Vec<_>>();
        (!errors.is_empty()).then(|| errors.join("; "))
    }

    fn assert_contract_case(
        name: &str,
        project_yaml: &str,
        manifest_yaml: &str,
        expected_project_valid: bool,
        expected_manifest_valid: bool,
    ) {
        let fixture = Fixture::new(project_yaml, manifest_yaml);
        let compiler_result = fixture.compile();
        let expected_compiler_valid = expected_project_valid && expected_manifest_valid;
        assert_eq!(
            compiler_result.is_ok(),
            expected_compiler_valid,
            "{name}: authoritative Rust compiler validity drifted; result: {compiler_result:?}"
        );

        let project_schema_error = schema_validation_error("project.schema.yaml", project_yaml);
        assert_eq!(
            project_schema_error.is_none(),
            expected_project_valid,
            "{name}: project JSON Schema validity drifted; error: {project_schema_error:?}"
        );

        let manifest_schema_error = schema_validation_error("sections.schema.yaml", manifest_yaml);
        assert_eq!(
            manifest_schema_error.is_none(),
            expected_manifest_valid,
            "{name}: sections JSON Schema validity drifted; error: {manifest_schema_error:?}"
        );
    }

    #[test]
    fn checked_in_schemas_match_representative_rust_contract_cases() {
        let valid_project = valid_project_yaml("1.0", "");
        let valid_manifest = valid_manifest_yaml();
        assert_contract_case(
            "valid v1 documents",
            &valid_project,
            valid_manifest,
            true,
            true,
        );

        let unknown_nested_field = valid_project.replace(
            "  display: January–February 2026",
            "  display: January–February 2026\n  timezone: UTC",
        );
        assert_contract_case(
            "unknown nested project field",
            &unknown_nested_field,
            valid_manifest,
            false,
            true,
        );

        let unsupported_version =
            valid_project.replace("schema_version: \"1.0\"", "schema_version: \"1.2\"");
        assert_contract_case(
            "unsupported project schema version",
            &unsupported_version,
            valid_manifest,
            false,
            true,
        );

        let unsafe_link = valid_project.replace(
            "links: []",
            "links:\n  - label: Unsafe\n    url: javascript:alert\n",
        );
        assert_contract_case(
            "unsafe project link scheme",
            &unsafe_link,
            valid_manifest,
            false,
            true,
        );

        let missing_project_field =
            valid_project.replace("role: Project owner and test author.\n", "");
        assert_contract_case(
            "missing required project field",
            &missing_project_field,
            valid_manifest,
            false,
            true,
        );

        let missing_section_field =
            valid_manifest.replacen("    summary: The public test section.\n", "", 1);
        assert_contract_case(
            "missing required section field",
            &valid_project,
            &missing_section_field,
            true,
            false,
        );
    }

    #[test]
    fn compiles_only_public_bodies_and_is_deterministic() {
        let fixture = Fixture::new(&valid_project_yaml("1.0", ""), valid_manifest_yaml());
        let report = fixture.compile().expect("valid fixture should compile");
        assert!(report
            .inputs
            .contains(&fixture.project_dir.join("public.md")));
        assert!(!report
            .inputs
            .contains(&fixture.project_dir.join("private.md")));
        assert!(!report
            .inputs
            .contains(&fixture.project_dir.join("draft.md")));

        let generated_path = fixture.out.join("published_projects.rs");
        let public_html_path = fixture.out.join("project-html/sample-project/public.html");
        let generated_first = fs::read_to_string(&generated_path).expect("read generated Rust");
        let html_first = fs::read_to_string(&public_html_path).expect("read public HTML");
        assert!(generated_first.contains("id: \"public\""));
        assert!(html_first.contains("Public body."));
        assert!(!generated_first.contains(PRIVATE_SENTINEL));
        assert!(!generated_first.contains(DRAFT_SENTINEL));
        assert!(!fixture
            .out
            .join("project-html/sample-project/private.html")
            .exists());
        assert!(!fixture
            .out
            .join("project-html/sample-project/draft.html")
            .exists());

        fixture
            .compile()
            .expect("second compilation should succeed");
        assert_eq!(
            generated_first,
            fs::read_to_string(generated_path).expect("read regenerated Rust")
        );
        assert_eq!(
            html_first,
            fs::read_to_string(public_html_path).expect("read regenerated HTML")
        );
    }

    #[test]
    fn rejects_unsupported_schema_versions() {
        let fixture = Fixture::new(&valid_project_yaml("1.2", ""), valid_manifest_yaml());
        let error = fixture.compile().expect_err("unknown version must fail");
        assert!(error
            .to_string()
            .contains("unsupported schema_version \"1.2\"; supported versions: \"1.0\""));
    }

    #[test]
    fn rejects_unknown_project_fields() {
        let fixture = Fixture::new(
            &valid_project_yaml("1.0", "unexpected_field: true\n"),
            valid_manifest_yaml(),
        );
        let error = fixture.compile().expect_err("unknown fields must fail");
        assert!(error
            .to_string()
            .contains("unknown field `unexpected_field`"));
    }

    #[test]
    fn rejects_duplicate_section_orders() {
        let manifest = valid_manifest_yaml().replace("order: 20", "order: 10");
        let fixture = Fixture::new(&valid_project_yaml("1.0", ""), &manifest);
        let error = fixture.compile().expect_err("duplicate order must fail");
        assert!(error.to_string().contains("duplicate section order 10"));
    }

    #[test]
    fn rejects_section_path_traversal() {
        let manifest = valid_manifest_yaml().replace("file: public.md", "file: ../public.md");
        let fixture = Fixture::new(&valid_project_yaml("1.0", ""), &manifest);
        let error = fixture.compile().expect_err("path traversal must fail");
        assert!(error.to_string().contains("same-directory basename"));
    }

    #[test]
    fn rejects_raw_html_in_public_markdown() {
        let fixture = Fixture::new(&valid_project_yaml("1.0", ""), valid_manifest_yaml());
        fs::write(
            fixture.project_dir.join("public.md"),
            "## Public Section\n\n<script>alert('no')</script>\n",
        )
        .expect("replace public Markdown");
        let error = fixture.compile().expect_err("raw HTML must fail");
        assert!(error.to_string().contains("raw HTML is not allowed"));
    }

    #[test]
    fn rejects_unsafe_project_link_schemes() {
        let project = valid_project_yaml("1.0", "").replace(
            "links: []",
            "links:\n  - label: Unsafe\n    url: javascript:alert\n",
        );
        let fixture = Fixture::new(&project, valid_manifest_yaml());
        let error = fixture
            .compile()
            .expect_err("unsafe project link must fail");
        assert!(error
            .to_string()
            .contains("only absolute http:// and https:// URLs"));
    }

    #[test]
    fn rejects_unsafe_markdown_links() {
        let fixture = Fixture::new(&valid_project_yaml("1.0", ""), valid_manifest_yaml());
        fs::write(
            fixture.project_dir.join("public.md"),
            "## Public Section\n\n[Unsafe](javascript:alert)\n",
        )
        .expect("replace public Markdown");
        let error = fixture
            .compile()
            .expect_err("unsafe Markdown link must fail");
        assert!(error.to_string().contains("unsafe Markdown link"));
    }

    #[test]
    fn rejects_markdown_images_until_assets_are_manifested() {
        let fixture = Fixture::new(&valid_project_yaml("1.0", ""), valid_manifest_yaml());
        fs::write(
            fixture.project_dir.join("public.md"),
            "## Public Section\n\n![Diagram](https://example.com/diagram.png)\n",
        )
        .expect("replace public Markdown");
        let error = fixture.compile().expect_err("unmanifested image must fail");
        assert!(error
            .to_string()
            .contains("images are deferred until the v1.1 asset manifest"));
    }

    #[test]
    fn rejects_missing_non_public_section_files_without_reading_them() {
        let fixture = Fixture::new(&valid_project_yaml("1.0", ""), valid_manifest_yaml());
        fs::remove_file(fixture.project_dir.join("private.md"))
            .expect("remove private fixture body");
        let error = fixture
            .compile()
            .expect_err("missing private reference must fail");
        assert!(error.to_string().contains("section \"private\""));
        assert!(error
            .to_string()
            .contains("referenced content file does not exist"));
    }

    #[test]
    fn rejects_nested_unmanifested_markdown() {
        let fixture = Fixture::new(&valid_project_yaml("1.0", ""), valid_manifest_yaml());
        let notes = fixture.project_dir.join("internal");
        fs::create_dir_all(&notes).expect("create nested fixture directory");
        fs::write(notes.join("evidence.md"), "PRIVATE NESTED NOTES")
            .expect("write unmanifested nested Markdown");
        let error = fixture
            .compile()
            .expect_err("nested unmanifested Markdown must fail");
        assert!(error
            .to_string()
            .contains("unmanifested Markdown is not permitted"));
    }

    #[test]
    fn rejects_mismatched_project_identity() {
        let project =
            valid_project_yaml("1.0", "").replace("slug: sample-project", "slug: another-project");
        let fixture = Fixture::new(&project, valid_manifest_yaml());
        let error = fixture.compile().expect_err("mismatched slug must fail");
        assert!(error
            .to_string()
            .contains("directory name \"sample-project\", project id \"sample-project\", and slug \"another-project\" must agree"));
    }

    #[test]
    fn rejects_duplicate_section_ids_and_files() {
        let duplicate_id = valid_manifest_yaml().replace("id: private", "id: public");
        let fixture = Fixture::new(&valid_project_yaml("1.0", ""), &duplicate_id);
        let error = fixture.compile().expect_err("duplicate ID must fail");
        assert!(error
            .to_string()
            .contains("duplicate section id \"public\""));

        let duplicate_file = valid_manifest_yaml().replace("file: private.md", "file: public.md");
        let fixture = Fixture::new(&valid_project_yaml("1.0", ""), &duplicate_file);
        let error = fixture.compile().expect_err("duplicate file must fail");
        assert!(error
            .to_string()
            .contains("duplicate section file \"public.md\""));
    }

    #[test]
    fn rejects_unknown_nested_source_fields() {
        let project = valid_project_yaml("1.0", "").replace(
            "  display: January–February 2026",
            "  display: January–February 2026\n  timezone: UTC",
        );
        let fixture = Fixture::new(&project, valid_manifest_yaml());
        let error = fixture
            .compile()
            .expect_err("nested unknown field must fail");
        assert!(error.to_string().contains("unknown field `timezone`"));
    }

    #[test]
    fn rejects_markdown_heading_manifest_drift() {
        let fixture = Fixture::new(&valid_project_yaml("1.0", ""), valid_manifest_yaml());
        fs::write(
            fixture.project_dir.join("public.md"),
            "## Different Heading\n\nPublic body.\n",
        )
        .expect("replace public Markdown");
        let error = fixture.compile().expect_err("heading drift must fail");
        assert!(error
            .to_string()
            .contains("does not match manifest title \"Public Section\""));
    }

    #[cfg(unix)]
    #[test]
    fn rejects_symlinked_project_yaml() {
        use std::os::unix::fs::symlink;

        let fixture = Fixture::new(&valid_project_yaml("1.0", ""), valid_manifest_yaml());
        let project_yaml = fixture.project_dir.join("project.yaml");
        let external = fixture.root.join("external-project.yaml");
        fs::rename(&project_yaml, &external).expect("move project YAML outside project directory");
        symlink(&external, &project_yaml).expect("symlink project YAML");
        let error = fixture
            .compile()
            .expect_err("symlinked project YAML must fail");
        assert!(error
            .to_string()
            .contains("symlinked content files are not allowed"));
    }

    #[cfg(unix)]
    #[test]
    fn rejects_symlinked_sections_manifest() {
        use std::os::unix::fs::symlink;

        let fixture = Fixture::new(&valid_project_yaml("1.0", ""), valid_manifest_yaml());
        let manifest = fixture.project_dir.join("sections.yaml");
        let external = fixture.root.join("external-sections.yaml");
        fs::rename(&manifest, &external).expect("move manifest outside project directory");
        symlink(&external, &manifest).expect("symlink sections manifest");
        let error = fixture.compile().expect_err("symlinked manifest must fail");
        assert!(error
            .to_string()
            .contains("symlinked content files are not allowed"));
    }
}
