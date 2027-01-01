//! `check_release_environments`: a person approves every publication started by hand (IMP-014).
//! The workflows that publish a release or create a release tag are read from the files, and the
//! environments that hold their jobs from the platform: each one needs a required reviewer.
//! Workflows started by a merge, a tag or another workflow already have their gate (the merge or
//! the candidate), so no environment is asked of them; one they name is checked too.
//! Exit code 1 when an approver is missing or cannot be verified.

use std::collections::{BTreeMap, BTreeSet};

use kernel::out::println;
use kernel::project_config::load_project_config;
use kernel::py::argparse::Parser;
use kernel::py::json::loads;
use kernel::py::num::strip;
use kernel::py::subprocess::run_replace;
use kernel::py::{Crash, Value};
use kernel::remote::{parse_remote, quote};

use crate::check_ci_policy::{BadYaml, Job, Workflow, load_workflows};

/// Who holds a run in an environment, on the platform.
#[derive(Debug, Clone, PartialEq)]
pub enum Approval {
    Reviewers(Vec<String>),
    NoReviewer,
    /// The environment does not exist, or the account cannot see it.
    Missing,
    /// The platform could not be asked: why.
    Unverified(String),
}

/// Reads an environment on the platform.
pub trait Platform {
    fn approval(&self, environment: &str) -> Result<Approval, Crash>;
}

/// GitHub through `gh`, which keeps the authentication.
struct GitHub {
    host: String,
    path: String,
}

impl Platform for GitHub {
    fn approval(&self, environment: &str) -> Result<Approval, Crash> {
        let mut cmd = vec![
            "gh".to_string(),
            "api".to_string(),
            format!(
                "repos/{}/environments/{}",
                self.path,
                quote(environment, "")
            ),
        ];
        if self.host != "github.com" {
            cmd.extend(["--hostname".to_string(), self.host.clone()]);
        }
        match run_replace(&cmd, None) {
            Ok((0, out, _)) => Ok(read_approval(&out)),
            Ok((_, out, err)) => Ok(refused(if strip(&err).is_empty() { &out } else { &err })),
            Err(Ok(_)) => Ok(Approval::Unverified(
                "the GitHub CLI is not installed: https://cli.github.com/".to_string(),
            )),
            Err(Err(c)) => Err(c),
        }
    }
}

/// No repository to ask about.
struct Unknown(String);

impl Platform for Unknown {
    fn approval(&self, _: &str) -> Result<Approval, Crash> {
        Ok(Approval::Unverified(self.0.clone()))
    }
}

/// The answer of `GET repos/{repo}/environments/{name}`.
fn read_approval(body: &str) -> Approval {
    let Ok(Value::Dict(environment)) = loads(body) else {
        return Approval::Unverified("the platform's answer is not an environment".to_string());
    };
    let mut reviewers = Vec::new();
    let rules = environment.get_or_none("protection_rules").as_list();
    for rule in rules.into_iter().flatten().filter_map(Value::as_dict) {
        if rule.get_or_none("type").as_str() != Some("required_reviewers") {
            continue;
        }
        let listed = rule.get_or_none("reviewers").as_list();
        for entry in listed.into_iter().flatten().filter_map(Value::as_dict) {
            let who = entry.get_or_none("reviewer").as_dict();
            let name = who.and_then(|w| {
                ["login", "slug", "name"]
                    .iter()
                    .find_map(|k| w.get_or_none(k).as_str())
            });
            reviewers.push(name.unwrap_or("a reviewer").to_string());
        }
    }
    if reviewers.is_empty() {
        Approval::NoReviewer
    } else {
        Approval::Reviewers(reviewers)
    }
}

/// A call that failed: the environment is missing (HTTP 404), or the platform refused.
fn refused(message: &str) -> Approval {
    if message.contains("HTTP 404") {
        return Approval::Missing;
    }
    let first = strip(message).lines().next().unwrap_or_default();
    Approval::Unverified(if first.is_empty() {
        "gh failed with no message".to_string()
    } else {
        first.chars().take(200).collect()
    })
}

/// The workflows of the project, by file name.
type Workflows<'a> = BTreeMap<&'a str, &'a Workflow>;

/// A chain of calls between workflows is at most this long on the platform; it also ends a
/// workflow that calls itself.
const MAX_CALLS: usize = 10;

fn job_publishes(job: &Job, all: &Workflows, depth: usize) -> bool {
    job.publishes()
        || called(job, all, depth)
            .is_some_and(|w| w.jobs.iter().any(|j| job_publishes(j, all, depth + 1)))
}

fn called<'a>(job: &Job, all: &Workflows<'a>, depth: usize) -> Option<&'a Workflow> {
    let name = job.calls.as_deref().filter(|_| depth < MAX_CALLS)?;
    all.get(name).copied()
}

/// The environments that hold `job`: its own, or the ones of the jobs it waits for. A job that
/// runs even when those are rejected (`always()`, `failure()`, `cancelled()`) is not held by them.
fn held_by(workflow: &Workflow, job: &Job, seen: &mut BTreeSet<String>) -> BTreeSet<String> {
    if let Some(environment) = &job.environment {
        return BTreeSet::from([environment.clone()]);
    }
    let runs_anyway = ["always()", "failure()", "cancelled()"]
        .iter()
        .any(|f| job.condition.contains(f));
    if runs_anyway || !seen.insert(job.id.clone()) {
        return BTreeSet::new();
    }
    job.needs
        .iter()
        .filter_map(|id| workflow.jobs.iter().find(|j| &j.id == id))
        .flat_map(|j| held_by(workflow, j, seen))
        .collect()
}

/// A job that publishes: where it is, and the environments that hold it (any of them is enough).
#[derive(Debug)]
struct Publication {
    workflow: String,
    job: String,
    environments: BTreeSet<String>,
}

fn publications(workflow: &Workflow, all: &Workflows, depth: usize, out: &mut Vec<Publication>) {
    for job in &workflow.jobs {
        if !job_publishes(job, all, depth) {
            continue;
        }
        let environments = held_by(workflow, job, &mut BTreeSet::new());
        match called(job, all, depth) {
            // Not held here: the called workflow may hold its own jobs.
            Some(w) if environments.is_empty() => publications(w, all, depth + 1, out),
            _ => out.push(Publication {
                workflow: workflow.name.clone(),
                job: job.id.clone(),
                environments,
            }),
        }
    }
}

/// A person starts it: run by hand, and it creates a release tag or publishes with no push that
/// starts it too.
fn started_by_hand(workflow: &Workflow) -> Result<bool, Crash> {
    Ok(workflow.starts_on("workflow_dispatch")?
        && (workflow.jobs.iter().any(Job::creates_tag) || !workflow.starts_on("push")?))
}

#[derive(Debug, Default)]
pub struct Report {
    pub lines: Vec<String>,
    pub errors: usize,
    /// The environments with a required reviewer.
    pub approved: Vec<String>,
}

impl Report {
    fn error(&mut self, text: &str) {
        self.errors += 1;
        self.lines.push(format!("❌ {text}"));
    }
}

fn names(items: &BTreeSet<String>) -> String {
    items.iter().cloned().collect::<Vec<_>>().join(", ")
}

fn evaluate(workflows: &[&Workflow], platform: &dyn Platform) -> Result<Report, Crash> {
    let all: Workflows = workflows.iter().map(|w| (w.name.as_str(), *w)).collect();
    let mut report = Report::default();
    let mut automatic = BTreeSet::new();
    let mut held: Vec<Publication> = Vec::new();
    for workflow in workflows {
        let mut found = Vec::new();
        publications(workflow, &all, 0, &mut found);
        if found.is_empty() {
            continue;
        }
        let by_hand = started_by_hand(workflow)?;
        if !by_hand {
            automatic.insert(workflow.name.clone());
        }
        for mut p in found {
            if !p.environments.is_empty() {
                p.workflow.clone_from(&workflow.name);
                held.push(p);
            } else if by_hand {
                let via = if p.workflow == workflow.name {
                    String::new()
                } else {
                    format!(" (called by {})", workflow.name)
                };
                report.error(&format!(
                    "{}{via}: job '{}' publishes with no environment; add 'environment: release' so the run waits for the user's approval",
                    p.workflow, p.job
                ));
            }
        }
    }

    // Each environment is asked about once.
    let mut approvals: BTreeMap<&str, Approval> = BTreeMap::new();
    for name in held.iter().flat_map(|p| &p.environments) {
        if !approvals.contains_key(name.as_str()) {
            let approval = if name.contains("${{") {
                Approval::Unverified("its name is an expression".to_string())
            } else {
                platform.approval(name)?
            };
            approvals.insert(name, approval);
        }
    }
    let approved = |name: &String| matches!(approvals[name.as_str()], Approval::Reviewers(_));
    // One approved environment is enough to hold a job; the others are then not a problem.
    let mut used: BTreeMap<&str, BTreeSet<String>> = BTreeMap::new();
    for p in &held {
        let any = p.environments.iter().any(approved);
        for name in p.environments.iter().filter(|n| !any || approved(n)) {
            used.entry(name).or_default().insert(p.workflow.clone());
        }
    }
    for (name, by) in used {
        let by = names(&by);
        let fix = format!("Settings > Environments > {name} > Required reviewers");
        match &approvals[name] {
            Approval::Reviewers(who) => {
                report.approved.push(name.to_string());
                report
                    .lines
                    .push(format!("✅ {name}: held for the approval of {} ({by})", who.join(", ")));
            }
            Approval::NoReviewer => {
                report.error(&format!("{name}: no required reviewer ({by}); set it in {fix}"));
            }
            Approval::Missing => report.error(&format!(
                "{name}: the environment does not exist, or this account cannot see it ({by}); set it in {fix}"
            )),
            Approval::Unverified(why) => report.error(&format!(
                "{name}: the required reviewer could not be verified ({by}): {why}; look at {fix}"
            )),
        }
    }
    if !automatic.is_empty() {
        report.lines.push(format!(
            "ℹ️ {}: started by a merge, a tag or another workflow; no approver is asked for",
            names(&automatic)
        ));
    }
    Ok(report)
}

/// The project's platform: GitHub at the `origin` remote, or why it cannot be asked; `None` for
/// GitLab, which does not run these workflows.
fn platform_of(root: &str, review: &kernel::py::Dict) -> Result<Option<Box<dyn Platform>>, Crash> {
    let cmd = ["git", "remote", "get-url", "origin"].map(str::to_string);
    let url = match run_replace(&cmd, Some(root)) {
        Ok((0, out, _)) => out,
        Ok(_) | Err(Ok(_)) => String::new(),
        Err(Err(c)) => return Err(c),
    };
    let Some((host, path)) = parse_remote(&url) else {
        return Ok(Some(Box::new(Unknown(
            "no 'origin' remote on GitHub".to_string(),
        ))));
    };
    let text = |key: &str| review.get_or_none(key).as_str().filter(|v| !v.is_empty());
    let host = text("host").map_or(host, str::to_string);
    let gitlab = match text("provider") {
        Some(p) if p != "auto" => p == "gitlab",
        _ => host.contains("gitlab"),
    };
    Ok((!gitlab).then(|| Box::new(GitHub { host, path }) as Box<dyn Platform>))
}

pub fn run_checks(project_dir: Option<&str>) -> Result<Report, Crash> {
    let cfg = load_project_config(project_dir).map_err(|e| e.into_crash())?;
    let root = cfg.root.to_string_lossy().into_owned();
    let Some(platform) = platform_of(&root, cfg.section("review"))? else {
        return Ok(Report::default());
    };
    let loaded = load_workflows(&root)?;
    let workflows: Vec<&Workflow> = loaded.iter().filter_map(|w| w.as_ref().ok()).collect();
    let mut report = evaluate(&workflows, platform.as_ref())?;
    for item in &loaded {
        if let Err(BadYaml(e)) = item {
            report.error(&format!("workflow YAML could not be parsed: {e}"));
        }
    }
    Ok(report)
}

/// `dev-cycle devops-release check_release_environments [args]`.
pub fn main(argv: &[String]) -> u8 {
    match run(argv) {
        Ok(code) => code,
        Err(c) => c.report(),
    }
}

fn run(argv: &[String]) -> Result<u8, Crash> {
    let parser = Parser::new(
        "check_release_environments",
        "Check that a person approves every release published by hand: the environments of the publishing workflows have a required reviewer",
    )
    .option("--dir", "Project directory (default: current directory)");
    let args = match parser.parse(argv) {
        Ok(a) => a,
        Err(exit) => return Ok(exit.report()),
    };
    let report = run_checks(args.value("dir"))?;
    for l in &report.lines {
        println(l);
    }
    println(&if report.errors > 0 {
        format!("\n❌ release approval: {} error(s).", report.errors)
    } else if report.approved.is_empty() {
        "\n✅ release approval: no GitHub workflow publishes by hand.".to_string()
    } else {
        format!(
            "\n✅ release approval: a required reviewer holds {}.",
            report.approved.join(", ")
        )
    });
    Ok(u8::from(report.errors > 0))
}

#[cfg(test)]
#[path = "release_environments_tests.rs"]
mod tests;
