use std::cell::RefCell;
use std::path::Path;

use super::*;

/// Canned answers, and the environments asked about.
struct Fake {
    answers: Vec<(&'static str, Approval)>,
    asked: RefCell<Vec<String>>,
}

impl Platform for Fake {
    fn approval(&self, environment: &str) -> Result<Approval, Crash> {
        self.asked.borrow_mut().push(environment.to_string());
        Ok(self
            .answers
            .iter()
            .find(|(n, _)| *n == environment)
            .map_or(Approval::Missing, |(_, a)| a.clone()))
    }
}

fn levi() -> Approval {
    Approval::Reviewers(vec!["LeviGuilherme".to_string()])
}

fn fake(answers: &[(&'static str, Approval)]) -> Fake {
    Fake {
        answers: answers.to_vec(),
        asked: RefCell::default(),
    }
}

fn repo_root() -> String {
    format!("{}/../..", env!("CARGO_MANIFEST_DIR"))
}

/// A folder with these workflows, evaluated with the answers; `{name}` is the test's.
fn check(name: &str, files: &[(&str, &str)], platform: &Fake) -> Report {
    let dir = std::env::temp_dir().join(format!("release-env-{name}-{}", std::process::id()));
    let flows = dir.join(".github/workflows");
    std::fs::create_dir_all(&flows).expect("folder");
    for (file, text) in files {
        std::fs::write(flows.join(file), text).expect("write");
    }
    let loaded = load_workflows(&dir.to_string_lossy()).expect("load");
    std::fs::remove_dir_all(&dir).expect("remove");
    let workflows: Vec<&Workflow> = loaded.iter().filter_map(|w| w.as_ref().ok()).collect();
    evaluate(&workflows, platform).expect("evaluate")
}

fn template(name: &str) -> String {
    let path = format!("{}/devops-release/templates/{name}", repo_root());
    std::fs::read_to_string(Path::new(&path)).expect("template")
}

#[test]
fn reviewers_in_the_answer() {
    let rule = |r: &str| {
        format!(
            r#"{{"name": "release", "protection_rules": [{{"type": "wait_timer", "wait_timer": 5}}{r}]}}"#
        )
    };
    let user = r#", {"type": "required_reviewers", "reviewers": [{"type": "User", "reviewer": {"login": "LeviGuilherme"}}]}"#;
    let team = r#", {"type": "required_reviewers", "reviewers": [{"type": "Team", "reviewer": {"slug": "core", "name": "Core"}}]}"#;
    let empty = r#", {"type": "required_reviewers", "reviewers": []}"#;
    assert_eq!(read_approval(&rule(user)), levi());
    assert_eq!(
        read_approval(&rule(team)),
        Approval::Reviewers(vec!["core".to_string()])
    );
    assert_eq!(read_approval(&rule(empty)), Approval::NoReviewer);
    assert_eq!(read_approval(&rule("")), Approval::NoReviewer);
    assert_eq!(
        read_approval(r#"{"name": "release"}"#),
        Approval::NoReviewer
    );
    assert!(matches!(read_approval("<html>"), Approval::Unverified(_)));
}

#[test]
fn a_refused_call_is_not_a_missing_environment() {
    assert_eq!(refused("gh: Not Found (HTTP 404)"), Approval::Missing);
    assert_eq!(
        refused("gh: Forbidden (HTTP 403)\nmore"),
        Approval::Unverified("gh: Forbidden (HTTP 403)".to_string())
    );
    assert!(matches!(refused(""), Approval::Unverified(_)));
}

#[test]
fn this_repository_holds_promote_and_mirror() {
    let loaded = load_workflows(&repo_root()).expect("load");
    let workflows: Vec<&Workflow> = loaded.iter().filter_map(|w| w.as_ref().ok()).collect();
    let platform = fake(&[("release", levi())]);
    let report = evaluate(&workflows, &platform).expect("evaluate");
    assert_eq!(
        report.lines,
        [
            "✅ release: held for the approval of LeviGuilherme (mirror-releases.yml, promote.yml)",
            "ℹ️ engine.yml, release.yml: started by a merge, a tag or another workflow; no approver is asked for",
        ]
    );
    // Shared by two workflows, asked about once.
    assert_eq!(*platform.asked.borrow(), ["release"]);
}

#[test]
fn templates() {
    let (promote, release) = (template("promote.yml"), template("release.yml"));
    let files = [("promote.yml", promote.as_str()), ("release.yml", &release)];
    let report = check("trunk", &files, &fake(&[("release", levi())]));
    assert_eq!(report.errors, 0, "{report:?}");
    for (answer, text) in [
        (Approval::NoReviewer, "release: no required reviewer"),
        (Approval::Missing, "does not exist"),
        (
            Approval::Unverified("HTTP 403".into()),
            "could not be verified (promote.yml): HTTP 403",
        ),
    ] {
        let report = check("answers", &files, &fake(&[("release", answer)]));
        assert_eq!(report.errors, 1, "{report:?}");
        assert!(report.lines[0].contains(text), "{report:?}");
    }

    let merge = template("tag-on-merge.yml");
    let files = [
        ("tag-on-merge.yml", merge.as_str()),
        ("release.yml", &release),
    ];
    let platform = fake(&[]);
    let report = check("integration", &files, &platform);
    assert_eq!(report.errors, 0, "{report:?}");
    assert!(platform.asked.borrow().is_empty());
}

#[test]
fn every_publishing_job_is_held() {
    let promote = template("promote.yml");
    let bare = promote.replace("    environment: release\n", "");
    let release = template("release.yml");
    let report = check(
        "bare",
        &[("promote.yml", &bare), ("release.yml", &release)],
        &fake(&[]),
    );
    // The tag job, and the release it calls.
    assert_eq!(report.errors, 2, "{report:?}");
    assert!(report.lines[0].contains("promote.yml: job 'tag' publishes with no environment"));
    assert!(report.lines[1].contains("release.yml (called by promote.yml)"));

    let job = |extra: &str| {
        format!(
            "on: workflow_dispatch\njobs:\n  gate:\n    environment: {{name: prod}}\n    steps:\n      - run: echo ok\n  build:\n    needs: gate\n    steps:\n      - run: make\n  publish:\n    needs: [build]\n{extra}    steps:\n      - uses: softprops/action-gh-release@v2\n"
        )
    };
    let platform = fake(&[("prod", levi())]);
    let report = check("needs", &[("ship.yml", &job(""))], &platform);
    assert_eq!(
        report.lines,
        ["✅ prod: held for the approval of LeviGuilherme (ship.yml)"]
    );
    // A rejected approval does not stop a job that always runs.
    let report = check(
        "always",
        &[("ship.yml", &job("    if: always()\n"))],
        &platform,
    );
    assert_eq!(report.errors, 1, "{report:?}");
    // The job's own environment counts, not the one before it.
    let own = job("    environment: open\n");
    let report = check(
        "own",
        &[("ship.yml", &own)],
        &fake(&[("prod", levi()), ("open", Approval::NoReviewer)]),
    );
    assert_eq!(report.errors, 1, "{report:?}");
}

#[test]
fn one_approved_environment_is_enough() {
    let text = "on: workflow_dispatch\njobs:\n  a: {environment: staging, steps: [{run: x}]}\n  b: {environment: release, steps: [{run: x}]}\n  c: {needs: [a, b], steps: [{run: gh release create v1}]}\n";
    let platform = fake(&[("release", levi()), ("staging", Approval::NoReviewer)]);
    let report = check("one", &[("ship.yml", text)], &platform);
    assert_eq!(
        report.lines,
        ["✅ release: held for the approval of LeviGuilherme (ship.yml)"]
    );
}

#[test]
fn automatic_workflows_need_no_environment_but_theirs_is_checked() {
    let text = "on:\n  push: {branches: [main]}\n  workflow_dispatch:\njobs:\n  p: {environment: ENV, steps: [{uses: softprops/action-gh-release@v2}]}\n";
    let report = check(
        "auto",
        &[("e.yml", &text.replace("environment: ENV, ", ""))],
        &fake(&[]),
    );
    assert_eq!(report.errors, 0, "{report:?}");
    let report = check(
        "auto-env",
        &[("e.yml", text)],
        &fake(&[("ENV", Approval::NoReviewer)]),
    );
    assert_eq!(report.errors, 1, "{report:?}");
    // A name only the run knows cannot be asked about.
    let platform = fake(&[]);
    let report = check(
        "expression",
        &[("e.yml", &text.replace("ENV", "\"${{ inputs.target }}\""))],
        &platform,
    );
    assert!(
        report.lines[0].contains("its name is an expression"),
        "{report:?}"
    );
    assert!(platform.asked.borrow().is_empty());
}

#[test]
fn a_workflow_that_calls_itself_ends() {
    let text = "on: workflow_dispatch\njobs:\n  a: {uses: ./.github/workflows/loop.yml}\n";
    let report = check("loop", &[("loop.yml", text)], &fake(&[]));
    assert!(report.lines.is_empty(), "{report:?}");
}
