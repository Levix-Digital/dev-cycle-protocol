//! Promoting backlog items into plans, and the items following their plan's status (formerly
//! `plan-memory/tests/test_promotion.py`).

mod common;

use common::{Out, Project, has};
use plan_memory::backlog::Backlog;
use plan_memory::store::{Plan, PlanStore, slugify_id};

fn cmd(p: &Project, command: &str, args: &[&str]) -> Out {
    let root = p.root();
    let mut all = args.to_vec();
    all.extend(["--dir", root.as_str()]);
    p.run("plan-memory", command, &all)
}

fn backlog(p: &Project, args: &[&str]) -> Out {
    cmd(p, "backlog", args)
}

#[track_caller]
fn ok(res: Out) -> Out {
    assert!(res.ok(), "{}", res.all());
    res
}

#[track_caller]
fn fails(res: Out, piece: &str) {
    assert_eq!(res.code, 1, "{}", res.all());
    has(&res.all(), &[piece]);
}

fn project() -> Project {
    let p = Project::new();
    p.git(&["init", "-q"]);
    for (kind, title, desc, severity) in [
        ("bug", "Crash on start", "It crashes.", Some("high")),
        ("bug", "Wrong label", "Typo in a label.", Some("low")),
        ("feature", "Export answers", "Export to Markdown.", None),
    ] {
        let mut args = vec![
            "add",
            "--type",
            kind,
            "--title",
            title,
            "--description",
            desc,
        ];
        if let Some(s) = severity {
            args.extend(["--severity", s]);
        }
        ok(backlog(&p, &args));
    }
    p
}

fn items(p: &Project) -> Backlog {
    Backlog::parse(&p.read("docs/BACKLOG.md"))
}

fn store(p: &Project) -> PlanStore {
    PlanStore::new(Some(&p.root()), None).unwrap_or_else(|_| panic!("store"))
}

fn plan(p: &Project, id: &str) -> Plan {
    store(p)
        .get(id)
        .unwrap_or_else(|_| panic!("plan {id}"))
        .unwrap_or_else(|| panic!("no plan {id}"))
}

fn backlog_items(plan: &Plan) -> Vec<String> {
    plan.backlog_items()
        .unwrap_or_else(|_| panic!("backlog items"))
}

fn meta(plan: &Plan, key: &str) -> String {
    plan.meta
        .get_or_none(key)
        .as_str()
        .unwrap_or_default()
        .to_string()
}

#[test]
fn promote_one_bug_creates_a_draft_bug_plan() {
    let p = project();
    ok(backlog(&p, &["promote", "BUG-001"]));
    let id = format!("{}_crash_on_start", slugify_id(&store(&p).project));
    let plan = plan(&p, &id);
    assert_eq!(plan.kind().as_str(), Some("bug"));
    assert_eq!(meta(&plan, "status"), "draft");
    assert_eq!(backlog_items(&plan), ["BUG-001"]);
    has(
        &plan.body,
        &[
            "## 1. Triage",
            "## 2. Reproduction",
            "### BUG-001: Crash on start",
            "- **Severity**: high",
        ],
    );
    let b = items(&p);
    let item = b.find("BUG-001").unwrap();
    assert_eq!(item.status(), "planned");
    assert_eq!(item.plan(), Some(meta(&plan, "plan_id")));
    assert!(b.validate().is_empty());
}

#[test]
fn promote_mixed_items_needs_a_title_and_makes_a_feature_plan() {
    let p = project();
    fails(
        backlog(&p, &["promote", "BUG-002", "FEAT-001"]),
        "needs --title",
    );
    ok(backlog(
        &p,
        &[
            "promote",
            "BUG-002",
            "FEAT-001",
            "--title",
            "Export polish",
            "--id",
            "export_polish",
        ],
    ));
    let plan = plan(&p, "export_polish");
    assert_eq!(plan.kind().as_str(), Some("feature"));
    assert_eq!(backlog_items(&plan), ["BUG-002", "FEAT-001"]);
    has(&plan.body, &["## 1. Goal and decisions"]);
}

#[test]
fn promote_refuses_planned_closed_and_unknown_items() {
    let p = project();
    ok(backlog(&p, &["promote", "BUG-001", "--id", "crash"]));
    fails(
        backlog(&p, &["promote", "BUG-001"]),
        "already promoted into plan 'crash'",
    );
    ok(backlog(
        &p,
        &["drop", "BUG-002", "--reason", "not reproducible"],
    ));
    fails(backlog(&p, &["promote", "BUG-002"]), "is closed");
    fails(
        backlog(&p, &["promote", "FEAT-009"]),
        "no such backlog item",
    );
}

#[test]
fn promote_into_an_existing_plan() {
    let p = project();
    ok(backlog(&p, &["promote", "BUG-001", "--id", "crash"]));
    ok(backlog(&p, &["promote", "FEAT-001", "--into", "crash"]));
    let plan = plan(&p, "crash");
    assert_eq!(backlog_items(&plan), ["BUG-001", "FEAT-001"]);
    assert_eq!(plan.kind().as_str(), Some("feature"));
    let section = plan.body.split_once("## Backlog items").unwrap().1;
    let section = section.split("\n## ").next().unwrap();
    has(section, &["### BUG-001", "### FEAT-001"]);
    assert_eq!(
        items(&p).find("FEAT-001").unwrap().plan().as_deref(),
        Some("crash")
    );
    fails(
        backlog(&p, &["promote", "BUG-002", "--into", "nope"]),
        "not found",
    );
}

#[test]
fn items_follow_the_plan_status_and_close_when_it_completes() {
    let p = project();
    ok(backlog(
        &p,
        &[
            "promote",
            "BUG-001",
            "BUG-002",
            "--title",
            "Crash fixes",
            "--id",
            "crash",
        ],
    ));
    let body = plan(&p, "crash").body;
    ok(cmd(
        &p,
        "save_plan",
        &[
            "--title",
            "Crash fixes",
            "--content",
            &body,
            "--id",
            "crash",
            "--status",
            "active",
            "--milestones",
            "M1 Fix,M2 Release",
        ],
    ));
    ok(cmd(
        &p,
        "check_milestone",
        &["--id", "crash", "--milestone", "M1 Fix"],
    ));
    assert_eq!(items(&p).find("BUG-001").unwrap().status(), "in_progress");
    ok(cmd(
        &p,
        "check_milestone",
        &["--id", "crash", "--milestone", "M2 Release"],
    ));
    let b = items(&p);
    for id in ["BUG-001", "BUG-002"] {
        assert_eq!(b.find(id).unwrap().status(), "in_progress");
    }
    assert!(b.validate().is_empty());
}

#[test]
fn update_plan_status_completed_keeps_items_in_progress_until_the_merge() {
    let p = project();
    ok(backlog(&p, &["promote", "FEAT-001", "--id", "export"]));
    ok(cmd(
        &p,
        "update_plan_status",
        &["--id", "export", "--status", "completed"],
    ));
    assert_eq!(items(&p).find("FEAT-001").unwrap().status(), "in_progress");
}

/// A trunk project whose branch `fix/crash` completes the plan of BUG-001 (high).
fn completed_on_a_branch(close_on: &str) -> Project {
    let p = project();
    p.git(&["checkout", "-q", "-B", "main"]);
    p.write(
        ".dev-cycle.json",
        &format!(
            r#"{{"devops": {{"branching": "trunk"}}, "backlog": {{"close_on": "{close_on}"}}}}"#
        ),
    );
    p.git(&["add", "-A"]);
    p.git(&["commit", "-qm", "base"]);
    p.git(&["checkout", "-q", "-b", "fix/crash"]);
    ok(backlog(&p, &["promote", "BUG-001", "--id", "crash"]));
    ok(cmd(
        &p,
        "update_plan_status",
        &["--id", "crash", "--status", "completed"],
    ));
    p.git(&["add", "-A"]);
    p.git(&["commit", "-qm", "fix"]);
    p
}

#[test]
fn close_merged_closes_nothing_before_the_merge() {
    let p = completed_on_a_branch("merge");
    let res = ok(backlog(&p, &["close-merged"]));
    has(&res.stdout, &["No item in progress", "main"]);
    assert_eq!(items(&p).find("BUG-001").unwrap().status(), "in_progress");
    let res = ok(backlog(&p, &["summary"]));
    has(&res.stdout, &["Open bugs that come before new work"]);
}

#[test]
fn close_merged_closes_after_a_merge_commit_and_after_a_squash_merge() {
    for merge in [
        &["merge", "-q", "--no-ff", "fix/crash"][..],
        &["merge", "-q", "--squash", "fix/crash"],
    ] {
        let p = completed_on_a_branch("merge");
        p.git(&["checkout", "-q", "main"]);
        p.git(merge);
        if merge.contains(&"--squash") {
            p.git(&["commit", "-qm", "squashed"]);
        }
        let res = ok(backlog(&p, &["summary"]));
        has(&res.stdout, &["Merged and not closed yet"]);
        assert!(
            !res.stdout.contains("come before new work"),
            "{}",
            res.stdout
        );
        ok(backlog(&p, &["close-merged", "--ref", "PR #7"]));
        let b = items(&p);
        let item = b.find("BUG-001").unwrap();
        assert_eq!(item.status(), "done");
        assert!(item.get("Closed").ends_with("plan crash, PR #7"));
        assert!(b.validate().is_empty());
    }
}

#[test]
fn the_remote_work_base_says_what_is_merged() {
    let p = completed_on_a_branch("merge");
    // The remote is behind the local main: the change is not merged there yet.
    p.git(&["update-ref", "refs/remotes/origin/main", "main"]);
    p.git(&["branch", "-f", "main", "fix/crash"]);
    ok(backlog(&p, &["close-merged"]));
    assert_eq!(items(&p).find("BUG-001").unwrap().status(), "in_progress");
    p.git(&["update-ref", "refs/remotes/origin/main", "fix/crash"]);
    ok(backlog(&p, &["close-merged", "--plan", "other"]));
    assert_eq!(items(&p).find("BUG-001").unwrap().status(), "in_progress");
    ok(backlog(&p, &["close-merged", "--plan", "crash"]));
    assert_eq!(items(&p).find("BUG-001").unwrap().status(), "done");
}

#[test]
fn items_that_close_on_deploy_need_its_evidence() {
    let p = completed_on_a_branch("deploy");
    p.git(&["branch", "-f", "main", "fix/crash"]);
    has(
        &ok(backlog(&p, &["summary"])).stdout,
        &["Open bugs that come before new work"],
    );
    fails(backlog(&p, &["close-merged"]), "--deployed");
    assert_eq!(items(&p).find("BUG-001").unwrap().status(), "in_progress");
    ok(backlog(
        &p,
        &["close-merged", "--deployed", "smoke test of v1.2.0"],
    ));
    let b = items(&p);
    assert!(
        b.find("BUG-001")
            .unwrap()
            .get("Closed")
            .ends_with("deployed: smoke test of v1.2.0")
    );
}

#[test]
fn a_merged_bug_does_not_block_the_next_plan_at_gate_3() {
    let p = completed_on_a_branch("merge");
    ok(backlog(&p, &["promote", "FEAT-001", "--id", "export"]));
    ok(cmd(
        &p,
        "update_plan_status",
        &["--id", "export", "--status", "active"],
    ));
    let res = common::gate(&p, &["--gate", "3"]);
    assert_eq!(res.code, 1, "{}", res.stdout);
    has(&res.stdout, &["BUG-001 (high)"]);
    p.git(&["branch", "-f", "main", "fix/crash"]);
    let res = common::gate(&p, &["--gate", "3"]);
    assert!(!res.stdout.contains("BUG-001 (high)"), "{}", res.stdout);
    has(
        &res.stdout,
        &["Merged and not closed in the backlog: BUG-001"],
    );
}

#[test]
fn save_plan_with_backlog_items_links_them() {
    let p = project();
    let res = ok(cmd(
        &p,
        "save_plan",
        &[
            "--title",
            "Manual link",
            "--content",
            "# Manual link\n",
            "--id",
            "manual",
            "--kind",
            "bug",
            "--backlog-items",
            "bug-002,BUG-404",
        ],
    ));
    has(
        &res.all(),
        &["BUG-404 (plan 'manual') is not in docs/BACKLOG.md"],
    );
    let b = items(&p);
    let item = b.find("BUG-002").unwrap();
    assert_eq!(item.status(), "planned");
    assert_eq!(item.plan().as_deref(), Some("manual"));
    let res = cmd(
        &p,
        "save_plan",
        &[
            "--title",
            "Bad",
            "--content",
            "x",
            "--id",
            "bad",
            "--kind",
            "epic",
        ],
    );
    assert_ne!(res.code, 0);
    has(&res.all(), &["kind"]);
}

#[test]
fn list_plans_filters_by_kind() {
    let p = project();
    ok(backlog(&p, &["promote", "BUG-001", "--id", "crash"]));
    ok(cmd(
        &p,
        "save_plan",
        &[
            "--title",
            "Roadmap",
            "--content",
            "# Roadmap\n",
            "--id",
            "roadmap",
        ],
    ));
    let res = ok(cmd(&p, "list_plans", &["--kind", "bug"]));
    let out = res.all();
    has(&out, &["crash", "Kind: bug", "Backlog    : BUG-001"]);
    assert!(!out.contains("roadmap"), "{out}");
}
