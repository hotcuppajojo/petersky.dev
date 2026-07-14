// src/app.rs
use crate::content::{
    models::{
        ProjectMaturity, ProjectStatus, ProjectType, PublishedAttribution, PublishedLink,
        PublishedMetric, PublishedOrganization, PublishedProject, PublishedSection, PublishedTeam,
    },
    PROJECTS,
};
use leptos::prelude::*;
use leptos_router::{
    components::{Route, Router, Routes},
    hooks::use_params_map,
    path,
};

#[component]
pub fn App() -> impl IntoView {
    view! {
        <Router>
            <Routes fallback=|| view! { <NotFound /> }>
                <Route path=path!("") view=HomePage />
                <Route path=path!("/projects") view=ProjectsPage />
                <Route path=path!("/projects/:slug") view=ProjectPage />
                <Route path=path!("/experience") view=ExperiencePage />
                <Route path=path!("/notes") view=NotesPage />
            </Routes>
        </Router>
    }
}

#[component]
fn SiteChrome(children: Children) -> impl IntoView {
    view! {
        <div id="site-viewport">
            <div class="circuit-background"></div>
            <SiteHeader />
            {children()}
            <SiteFooter />
        </div>
    }
}

#[component]
fn SiteHeader() -> impl IntoView {
    view! {
        <header class="site-header">
            <div class="header-content">
                <a class="site-mark neon-text" href="/" aria-label="JoJo Petersky Dev home">
                    "JoJo Petersky"
                </a>
                <nav aria-label="Primary navigation">
                    <ul>
                        <li><a href="/#about" class="nav-link" data-text="About">"About"</a></li>
                        <li><a href="/#skills" class="nav-link" data-text="Focus">"Focus"</a></li>
                        <li><a href="/experience" class="nav-link" data-text="Experience">"Experience"</a></li>
                        <li><a href="/projects" class="nav-link" data-text="Projects">"Projects"</a></li>
                        <li><a href="/notes" class="nav-link" data-text="Notes">"Notes"</a></li>
                        <li><a href="/#contact" class="nav-link" data-text="Contact">"Contact"</a></li>
                    </ul>
                </nav>
            </div>
        </header>
    }
}

#[component]
fn SiteFooter() -> impl IntoView {
    view! {
        <footer id="contact" class="site-footer">
            <div class="footer-content">
                <h2>"Contact"</h2>
                <p>"Let’s connect about XR research software, immersive systems, simulation tooling, or developer tools."</p>
                <div class="social-links" aria-label="Social links">
                    <a href="https://github.com/hotcuppajojo">"GitHub"</a>
                    <a href="https://linkedin.com/in/jojopetersky">"LinkedIn"</a>
                </div>
                <p>"© 2026 JoJo Petersky · Built with " <a href="https://leptos.dev">"Leptos"</a></p>
            </div>
        </footer>
    }
}

#[component]
fn HomePage() -> impl IntoView {
    view! {
        <SiteChrome>
            <main id="top">
                <HeroSection />
                <div class="section-divider"></div>
                <FocusSection />
                <div class="section-divider"></div>
                <FeaturedProjectsSection />
                <div class="section-divider"></div>
                <ExperienceSummarySection />
                <div class="section-divider"></div>
                <NotesSummarySection />
            </main>
        </SiteChrome>
    }
}

#[component]
fn HeroSection() -> impl IntoView {
    view! {
        <section id="about" class="hero">
            <div class="hero-content panel-corner">
                <p class="hero-kicker">"XR · Research Software · Simulation"</p>
                <h1>"Immersive research tools for vision, perception, and simulation."</h1>
                <p>
                    "I enjoy building software systems that connect research, engineering, and real-world users. My work spans XR research software, simulation, computer vision, experimental tooling, and developer infrastructure. Before returning to school for computer science, I spent nearly a decade solving manufacturing engineering problems in aerospace, giving me an appreciation for building reliable systems that people depend on."
                </p>
                <div class="hero-actions" aria-label="Primary links">
                    <a class="button" href="/projects">"Selected Work"</a>
                    <a class="button button-secondary" href="/experience">"Experience"</a>
                    <a class="button" href="https://github.com/hotcuppajojo">"GitHub"</a>
                </div>
                <div class="hero-proof" aria-label="Current focus areas">
                    <div class="proof-item">
                        <span class="proof-label">"Current focus"</span>
                        <span>"Immersive systems + research software"</span>
                    </div>
                    <div class="proof-item">
                        <span class="proof-label">"Building with"</span>
                        <span>"Leptos · Rust · Unreal"</span>
                    </div>
                    <div class="proof-item">
                        <span class="proof-label">"Background"</span>
                        <span>"Aerospace simulation + prototyping"</span>
                    </div>
                </div>
            </div>
        </section>
    }
}

#[component]
fn FocusSection() -> impl IntoView {
    view! {
        <section id="skills" class="skills-section">
            <h2 class="section-title">"Focus Areas"</h2>
            <div class="focus-grid">
                <article class="focus-panel panel-corner">
                    <h3>"XR / Research Systems"</h3>
                    <p>
                        "Immersive experiment tooling, headset workflows, visual stimulus presentation,
                        adaptive test logic, and eye-tracking support for perception research."
                    </p>
                </article>

                <article class="focus-panel panel-corner">
                    <h3>"Software Development"</h3>
                    <p>
                        "Rust, C++, Python, Leptos, data export pipelines, interaction logic,
                        debugging, and practical interfaces for research teams."
                    </p>
                </article>

                <article class="focus-panel panel-corner">
                    <h3>"Simulation / 3D"</h3>
                    <p>
                        "Unreal Engine workflows, CAD-informed thinking, spatial prototyping,
                        casting simulation, and 3D scanning/printing workflows for real-world systems."
                    </p>
                </article>

                <article class="focus-panel panel-corner">
                    <h3>"Engineering Background"</h3>
                    <p>
                        "Aerospace manufacturing, investment casting, process improvement,
                        root-cause analysis, tooling design, and rapid prototyping."
                    </p>
                </article>
            </div>
        </section>
    }
}

#[component]
fn FeaturedProjectsSection() -> impl IntoView {
    view! {
        <section id="projects" class="projects-section">
            <div class="section-heading-row">
                <h2 class="section-title">"Selected Projects"</h2>
                <a class="button button-secondary" href="/projects">"All Projects"</a>
            </div>
            <div class="posts-grid">
                {public_projects()
                    .filter(|project| project.featured)
                    .map(|project| view! { <ContentCard project=project /> })
                    .collect_view()}
            </div>
        </section>
    }
}

#[component]
fn ProjectsPage() -> impl IntoView {
    view! {
        <SiteChrome>
            <main id="top">
                <section class="projects-section page-section">
                    <div class="page-heading">
                        <p class="hero-kicker">"Career Knowledge Base"</p>
                        <h1 class="section-title">"Projects"</h1>
                        <p>
                            "Structured project records loaded from YAML and Markdown. Public projects render here; draft and private projects stay out of the generated public project list."
                        </p>
                    </div>
                    <div class="posts-grid">
                        {public_projects()
                            .map(|project| view! { <ContentCard project=project /> })
                            .collect_view()}
                    </div>
                </section>
            </main>
        </SiteChrome>
    }
}

#[component]
fn ProjectPage() -> impl IntoView {
    let params = use_params_map();
    let slug = params.read_untracked().get("slug").unwrap_or_default();

    match find_public_project(&slug) {
        Some(project) => {
            let subtitle = if project.subtitle.trim().is_empty() {
                project.summary
            } else {
                project.subtitle
            };

            view! {
                <SiteChrome>
                    <main id="top">
                        <article class="project-page" data-project-id=project.id>
                            <section class="project-hero projects-section">
                                <a class="button button-secondary" href="/projects">"All Projects"</a>
                                <p class="hero-kicker">{project_type_label(project.project_type)}</p>
                                <h1 class="section-title">{project.title}</h1>
                                <p>{subtitle}</p>
                                <div class="project-meta-strip" aria-label="Project metadata">
                                    <span>{project_status_label(project.status)}</span>
                                    <span>{project_maturity_label(project.maturity)}</span>
                                    <span>{project.timeline.display}</span>
                                    <span>{project.role}</span>
                                </div>
                            </section>

                            <section class="projects-section project-page-grid">
                                <ProjectToc sections=project.sections />

                                <div class="project-main-column">
                                    {project
                                        .sections
                                        .iter()
                                        .map(|section| view! { <CaseStudySection section=*section /> })
                                        .collect_view()}
                                </div>

                                <aside class="project-sidebar" aria-label="Project metadata and attribution">
                                    <ProjectFact title="Problem" body=project.problem />
                                    <ProjectFact title="Contribution" body=project.contribution />
                                    <DetailList title="Outcomes" items=project.outcomes />
                                    <OrganizationPanel organization=project.organization />
                                    <TeamPanel team=project.team />
                                    <AttributionPanel attribution=project.attribution />
                                    <DetailList title="Built" items=project.ownership.built />
                                    <DetailList title="Integrated" items=project.ownership.integrated />
                                    <DetailList title="Modified" items=project.ownership.modified />
                                    <DetailList title="Pre-existing" items=project.ownership.pre_existing />
                                    <TagList title="Technologies" items=project.technologies />
                                    <TagList title="Skills" items=project.skills />
                                    <TagList title="Research" items=project.research />
                                    <TagList title="Topics" items=project.tags />
                                    <MetricList metrics=project.metrics />
                                    <ProjectLinks links=project.links />
                                </aside>
                            </section>
                        </article>
                    </main>
                </SiteChrome>
            }
            .into_any()
        }
        None => view! { <NotFound /> }.into_any(),
    }
}

#[component]
fn ContentCard(project: &'static PublishedProject) -> impl IntoView {
    view! {
        <article class="post-card project-card panel-corner">
            <span class="status-label">{project_status_label(project.status)}</span>
            <h3>{project.title}</h3>
            <p>{project.summary}</p>
            <div class="project-details">
                <div class="project-detail">
                    <span class="detail-label">"Problem"</span>
                    <p>{project.problem}</p>
                </div>
                <div class="project-detail">
                    <span class="detail-label">"Role"</span>
                    <p>{project.role}</p>
                </div>
                <div class="project-detail">
                    <span class="detail-label">"Stack"</span>
                    <p>{list_preview(project.technologies, 6)}</p>
                </div>
            </div>
            <div class="card-actions">
                <a class="button button-secondary" href=project_path(project)>"Case Study"</a>
            </div>
        </article>
    }
}

#[component]
fn ProjectToc(sections: &'static [PublishedSection]) -> impl IntoView {
    if sections.is_empty() {
        ().into_any()
    } else {
        view! {
            <nav class="project-toc panel-corner" aria-label="Case study sections">
                <p class="project-toc-heading">"On this page"</p>
                <ol class="project-toc-list">
                    {sections
                        .iter()
                        .map(|section| {
                            let class = if section.featured {
                                "project-toc-link project-toc-link-featured"
                            } else {
                                "project-toc-link"
                            };

                            view! {
                                <li>
                                    <a
                                        class=class
                                        href=format!("#{}", section.id)
                                        title=section.summary
                                    >
                                        {section.title}
                                    </a>
                                </li>
                            }
                        })
                        .collect_view()}
                </ol>
            </nav>
        }
        .into_any()
    }
}

#[component]
fn CaseStudySection(section: PublishedSection) -> impl IntoView {
    view! {
        <section
            id=section.id
            class="project-section markdown-section panel-corner"
            aria-label=section.title
        >
            <div class="markdown-content" inner_html=section.html></div>
        </section>
    }
}

#[component]
fn ProjectFact(title: &'static str, body: &'static str) -> impl IntoView {
    if body.trim().is_empty() {
        ().into_any()
    } else {
        view! {
            <section class="project-fact panel-corner">
                <h2>{title}</h2>
                <p>{body}</p>
            </section>
        }
        .into_any()
    }
}

#[component]
fn DetailList(title: &'static str, items: &'static [&'static str]) -> impl IntoView {
    if items.is_empty() {
        ().into_any()
    } else {
        view! {
            <section class="project-fact panel-corner">
                <h2>{title}</h2>
                <ul class="detail-list">
                    {items
                        .iter()
                        .map(|item| view! { <li>{*item}</li> })
                        .collect_view()}
                </ul>
            </section>
        }
        .into_any()
    }
}

#[component]
fn OrganizationPanel(organization: Option<PublishedOrganization>) -> impl IntoView {
    let Some(organization) = organization else {
        return ().into_any();
    };
    let has_content = organization
        .name
        .is_some_and(|value| !value.trim().is_empty())
        || organization
            .department
            .is_some_and(|value| !value.trim().is_empty())
        || organization
            .program
            .is_some_and(|value| !value.trim().is_empty());

    if !has_content {
        ().into_any()
    } else {
        view! {
            <section class="project-fact panel-corner">
                <h2>"Organization"</h2>
                {organization
                    .name
                    .filter(|value| !value.trim().is_empty())
                    .map(|name| view! { <p class="organization-name"><strong>{name}</strong></p> })}
                {organization
                    .department
                    .filter(|value| !value.trim().is_empty())
                    .map(|department| view! { <p>{department}</p> })}
                {organization
                    .program
                    .filter(|value| !value.trim().is_empty())
                    .map(|program| view! { <p class="meta">{program}</p> })}
            </section>
        }
        .into_any()
    }
}

#[component]
fn TeamPanel(team: Option<PublishedTeam>) -> impl IntoView {
    let Some(team) = team else {
        return ().into_any();
    };

    if team.name.trim().is_empty() && team.members.is_empty() {
        ().into_any()
    } else {
        view! {
            <section class="project-fact panel-corner">
                <h2>"Team"</h2>
                {(!team.name.trim().is_empty()).then(|| view! {
                    <p class="organization-name"><strong>{team.name}</strong></p>
                })}
                {(!team.team_type.trim().is_empty()).then(|| view! {
                    <p class="meta">{humanize_identifier(team.team_type)}</p>
                })}
                {(!team.members.is_empty()).then(|| view! {
                    <ul class="team-list">
                        {team
                            .members
                            .iter()
                            .map(|member| view! {
                                <li data-member-id=member.id>
                                    <strong>{member.name}</strong>
                                    {(!member.role.trim().is_empty()).then(|| view! {
                                        <span class="team-member-role">{member.role}</span>
                                    })}
                                    {(!member.contribution_summary.trim().is_empty()).then(|| view! {
                                        <span>{member.contribution_summary}</span>
                                    })}
                                </li>
                            })
                            .collect_view()}
                    </ul>
                })}
            </section>
        }
        .into_any()
    }
}

#[component]
fn AttributionPanel(attribution: PublishedAttribution) -> impl IntoView {
    let has_content = !attribution.based_on.trim().is_empty()
        || !attribution.authors.is_empty()
        || !attribution.contribution_boundary.trim().is_empty()
        || !attribution.license_note.trim().is_empty();

    if !has_content {
        ().into_any()
    } else {
        view! {
            <section class="project-fact attribution-panel panel-corner">
                <h2>"Attribution"</h2>
                {(!attribution.based_on.trim().is_empty()).then(|| view! {
                    <p><strong>"Based on: "</strong>{attribution.based_on}</p>
                })}
                {(!attribution.authors.is_empty()).then(|| view! {
                    <p><strong>"Original authors: "</strong>{attribution.authors.join(", ")}</p>
                })}
                {(!attribution.contribution_boundary.trim().is_empty()).then(|| view! {
                    <p>{attribution.contribution_boundary}</p>
                })}
                {(!attribution.license_note.trim().is_empty()).then(|| view! {
                    <p class="meta">{attribution.license_note}</p>
                })}
            </section>
        }
        .into_any()
    }
}

#[component]
fn TagList(title: &'static str, items: &'static [&'static str]) -> impl IntoView {
    if items.is_empty() {
        ().into_any()
    } else {
        view! {
            <section class="project-fact panel-corner">
                <h2>{title}</h2>
                <ul class="tag-list">
                    {items
                        .iter()
                        .map(|item| view! { <li>{*item}</li> })
                        .collect_view()}
                </ul>
            </section>
        }
        .into_any()
    }
}

#[component]
fn MetricList(metrics: &'static [PublishedMetric]) -> impl IntoView {
    if metrics.is_empty() {
        ().into_any()
    } else {
        view! {
            <section class="project-fact panel-corner">
                <h2>"Evidence"</h2>
                <dl class="metric-list">
                    {metrics
                        .iter()
                        .map(|metric| view! {
                            <div data-metric-key=metric.key>
                                <dt>{metric.label}</dt>
                                <dd>{metric.value}</dd>
                            </div>
                        })
                        .collect_view()}
                </dl>
            </section>
        }
        .into_any()
    }
}

#[component]
fn ProjectLinks(links: &'static [PublishedLink]) -> impl IntoView {
    if links.is_empty() {
        ().into_any()
    } else {
        view! {
            <section class="project-fact panel-corner">
                <h2>"Resources"</h2>
                <ul class="project-link-list">
                    {links
                        .iter()
                        .map(|link| view! {
                            <li>
                                <a class="button button-secondary" href=link.url>
                                    <span>{link.label}</span>
                                    <span class="external-link-mark" aria-hidden="true">"↗"</span>
                                </a>
                            </li>
                        })
                        .collect_view()}
                </ul>
            </section>
        }
        .into_any()
    }
}

#[component]
fn ExperiencePage() -> impl IntoView {
    view! {
        <SiteChrome>
            <main id="top">
                <ExperienceSummarySection />
            </main>
        </SiteChrome>
    }
}

#[component]
fn ExperienceSummarySection() -> impl IntoView {
    view! {
        <section id="work" class="experience-section page-section">
            <div class="section-heading-row">
                <h2 class="section-title">"Experience"</h2>
                <a class="button button-secondary" href="/projects">"Project Work"</a>
            </div>
            <div class="experience-timeline">
                <article class="experience-item panel-corner">
                    <h3>"Undergraduate Research Engineer"</h3>
                    <p class="meta">"University of Nevada, Reno · Sep 2023 – Jan 2026"</p>
                    <p>
                        "Served as the primary Unreal Engine developer for the lab’s modular XR vision-assessment
                        platform during the final year of the role. Designed application architecture, participant
                        and patient workflows, tutorials, test sequencing, calibration, CSV/JSON persistence,
                        result tooling, and standalone deployment across multiple XR headsets."
                    </p>
                </article>

                <article class="experience-item panel-corner">
                    <h3>"Modeling Engineer"</h3>
                    <p class="meta">"PCC Structurals · Aug 2014 – Apr 2020"</p>
                    <p>
                        "Worked on aerospace investment casting projects using CAD, casting simulation,
                        3D scanning/printing, statistical analysis, root-cause investigation, gating/tree design,
                        fixtures, and rapid prototype tooling workflows."
                    </p>
                </article>
            </div>
        </section>
    }
}

#[component]
fn NotesPage() -> impl IntoView {
    view! {
        <SiteChrome>
            <main id="top">
                <NotesSummarySection />
            </main>
        </SiteChrome>
    }
}

#[component]
fn NotesSummarySection() -> impl IntoView {
    view! {
        <section id="notes" class="projects-section page-section">
            <h2 class="section-title">"Notes"</h2>
            <div class="posts-grid">
                <article class="post-card panel-corner">
                    <span class="status-label">"Build log"</span>
                    <h3>"Leptos Portfolio Rebuild"</h3>
                    <p>
                        "Notes from migrating this site to Leptos 0.8, cleaning up Trunk/Sass build flow,
                        resolving WASM build issues, simplifying GitHub Actions deployment, and controlling
                        Rust tooling with rust-toolchain.toml."
                    </p>
                </article>

                <article class="post-card panel-corner">
                    <span class="status-label">"Planned writeup"</span>
                    <h3>"XR Research Architecture"</h3>
                    <p>
                        "A future writeup on headset workflows, eye tracking, adaptive test logic,
                        structured data export, and building practical interfaces for immersive perception experiments."
                    </p>
                </article>

                <article class="post-card panel-corner">
                    <span class="status-label">"Planned note"</span>
                    <h3>"From Aerospace Simulation to XR Research"</h3>
                    <p>
                        "How aerospace casting simulation, defect analysis, CAD, and rapid prototyping shaped
                        how I approach XR research software and practical engineering tools."
                    </p>
                </article>
            </div>
        </section>
    }
}

fn public_projects() -> impl Iterator<Item = &'static PublishedProject> {
    PROJECTS.iter()
}

fn find_public_project(slug: &str) -> Option<&'static PublishedProject> {
    public_projects().find(|project| project.slug == slug)
}

fn project_path(project: &PublishedProject) -> String {
    format!("/projects/{}", project.slug)
}

fn project_status_label(status: ProjectStatus) -> &'static str {
    match status {
        ProjectStatus::Active => "Active",
        ProjectStatus::Completed => "Completed",
        ProjectStatus::Archived => "Archived",
    }
}

fn project_maturity_label(maturity: ProjectMaturity) -> &'static str {
    match maturity {
        ProjectMaturity::Concept => "Concept",
        ProjectMaturity::Prototype => "Prototype",
        ProjectMaturity::ResearchPrototype => "Research Prototype",
        ProjectMaturity::Production => "Production",
        ProjectMaturity::Maintained => "Maintained",
        ProjectMaturity::Archived => "Archived",
    }
}

fn project_type_label(project_type: ProjectType) -> &'static str {
    match project_type {
        ProjectType::ResearchSoftware => "Research Software",
        ProjectType::EngineeringSoftware => "Engineering Software",
        ProjectType::MachineLearning => "Machine Learning",
        ProjectType::OpenSource => "Open Source",
        ProjectType::Academic => "Academic",
        ProjectType::Personal => "Personal",
    }
}

fn list_preview(items: &[&str], limit: usize) -> String {
    let visible = items.iter().take(limit).copied().collect::<Vec<_>>();
    let remaining = items.len().saturating_sub(visible.len());

    if remaining == 0 {
        visible.join(" · ")
    } else {
        format!("{} · +{} more", visible.join(" · "), remaining)
    }
}

fn humanize_identifier(identifier: &str) -> String {
    identifier
        .split(['_', '-'])
        .filter(|part| !part.is_empty())
        .map(|part| {
            let mut characters = part.chars();
            match characters.next() {
                Some(first) => first.to_uppercase().collect::<String>() + characters.as_str(),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

#[component]
fn NotFound() -> impl IntoView {
    #[cfg(feature = "ssr")]
    {
        let resp = expect_context::<leptos_actix::ResponseOptions>();
        resp.set_status(actix_web::http::StatusCode::NOT_FOUND);
    }

    view! {
        <SiteChrome>
            <main id="top">
                <section class="projects-section page-section">
                    <div class="page-heading">
                        <p class="hero-kicker">"404"</p>
                        <h1 class="section-title">"Not Found"</h1>
                        <p>"That page does not exist."</p>
                        <a class="button" href="/">"Home"</a>
                    </div>
                </section>
            </main>
        </SiteChrome>
    }
}
