#[derive(Clone, Copy, Debug)]
pub struct PublishedLink {
    pub label: &'static str,
    pub url: &'static str,
}

#[derive(Clone, Copy, Debug)]
pub struct PublishedMetric {
    pub key: &'static str,
    pub label: &'static str,
    pub value: &'static str,
}

#[derive(Clone, Copy, Debug)]
pub struct PublishedSection {
    pub id: &'static str,
    pub title: &'static str,
    pub summary: &'static str,
    pub featured: bool,
    pub html: &'static str,
}

#[derive(Clone, Copy, Debug)]
pub struct PublishedTimeline {
    pub start: &'static str,
    pub end: Option<&'static str>,
    pub display: &'static str,
}

#[derive(Clone, Copy, Debug)]
pub struct PublishedOrganization {
    pub name: Option<&'static str>,
    pub department: Option<&'static str>,
    pub program: Option<&'static str>,
}

#[derive(Clone, Copy, Debug)]
pub struct PublishedTeamMember {
    pub id: &'static str,
    pub name: &'static str,
    pub role: &'static str,
    pub contribution_summary: &'static str,
}

#[derive(Clone, Copy, Debug)]
pub struct PublishedTeam {
    pub team_type: &'static str,
    pub name: &'static str,
    pub members: &'static [PublishedTeamMember],
}

#[derive(Clone, Copy, Debug)]
pub struct PublishedOwnership {
    pub built: &'static [&'static str],
    pub integrated: &'static [&'static str],
    pub modified: &'static [&'static str],
    pub pre_existing: &'static [&'static str],
}

#[derive(Clone, Copy, Debug)]
pub struct PublishedAttribution {
    pub based_on: &'static str,
    pub authors: &'static [&'static str],
    pub contribution_boundary: &'static str,
    pub license_note: &'static str,
}

#[derive(Clone, Copy, Debug)]
pub struct PublishedProject {
    pub id: &'static str,
    pub slug: &'static str,
    pub title: &'static str,
    pub subtitle: &'static str,
    pub project_type: ProjectType,
    pub status: ProjectStatus,
    pub maturity: ProjectMaturity,
    pub featured: bool,
    pub summary: &'static str,
    pub role: &'static str,
    pub timeline: PublishedTimeline,
    pub organization: Option<PublishedOrganization>,
    pub team: Option<PublishedTeam>,
    pub problem: &'static str,
    pub contribution: &'static str,
    pub outcomes: &'static [&'static str],
    pub ownership: PublishedOwnership,
    pub attribution: PublishedAttribution,
    pub technologies: &'static [&'static str],
    pub skills: &'static [&'static str],
    pub research: &'static [&'static str],
    pub tags: &'static [&'static str],
    pub metrics: &'static [PublishedMetric],
    pub links: &'static [PublishedLink],
    pub sections: &'static [PublishedSection],
}

#[derive(Clone, Copy, Debug)]
pub enum ProjectStatus {
    Active,
    Completed,
    Archived,
}

#[derive(Clone, Copy, Debug)]
pub enum ProjectMaturity {
    Concept,
    Prototype,
    ResearchPrototype,
    Production,
    Maintained,
    Archived,
}

#[derive(Clone, Copy, Debug)]
pub enum ProjectType {
    ResearchSoftware,
    EngineeringSoftware,
    MachineLearning,
    OpenSource,
    Academic,
    Personal,
}
